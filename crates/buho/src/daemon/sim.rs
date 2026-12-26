//! The simulated robot: the same behaviour core as in the firmware, with the clock of the computer and a web page instead of servos.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::sleep;
use std::time::{Duration, Instant};

use buho_core::{Buho, Identity, Trims};
use buho_proto::{Event, Eye};
use serde_json::json;
use tokio::sync::{broadcast, mpsc};
use voice_buzzer::{Player, Profile};

use super::hub::{Hub, Line};

/// What the page draws. A picture as bytes, or a sound as JSON.
#[derive(Clone, Debug)]
pub enum Show {
    /// See `sim/README.md` for the layout.
    Frame(Arc<[u8]>),
    /// Steps for the loudspeaker of the computer.
    Sound(Line),
}

/// The page's side of the simulated robot.
pub struct Sim {
    show: broadcast::Sender<Show>,
    /// A hand is on the head.
    hand: AtomicBool,
}

impl Sim {
    pub fn new() -> Self {
        Self { show: broadcast::Sender::new(16), hand: AtomicBool::new(false) }
    }

    pub fn watch(&self) -> broadcast::Receiver<Show> {
        self.show.subscribe()
    }

    pub fn set_hand(&self, down: bool) {
        self.hand.store(down, Ordering::Relaxed);
    }

    /// Runs for ever, in a thread of its own.
    pub fn run(&self, hub: &Arc<Hub>) {
        let id = Identity {
            fw: env!("CARGO_PKG_VERSION"),
            serial: heapless::String::try_from("sim").unwrap_or_default(),
            sim: true,
            reset: "power",
        };
        let seed = std::process::id();
        let mut buho = Buho::new(id, Trims::default(), seed);
        let (tx, mut rx) = mpsc::channel::<Line>(64);
        let mut tx = Some(tx);
        buho.introduce();
        let start = Instant::now();
        let mut period: u64 = 0;
        loop {
            let now = period * u64::from(buho_params::MOTION_CONTROL_PERIOD_MS);
            while let Ok(line) = rx.try_recv() {
                buho.line(now, line.as_bytes());
            }
            buho.touch(now, self.hand.load(Ordering::Relaxed));
            let pose = buho.tick(now);
            while let Some(event) = buho.next_event() {
                match (event, &mut tx) {
                    (Event::Info(info), tx @ Some(_)) => {
                        if let Some(tx) = tx.take() {
                            hub.connected(info, tx);
                        }
                    }
                    (event, _) => hub.heard(&event),
                }
            }
            if let Some(phrase) = buho.take_sound() {
                let mut player = Player::new(Profile::DEFAULT);
                player.play(&phrase);
                let steps: Vec<_> =
                    std::iter::from_fn(|| player.next_step()).map(|s| (s.hz, s.dur_us, s.duty_permille)).collect();
                let _ = self.show.send(Show::Sound(json!({ "sound": steps }).to_string().into()));
            }
            if now % u64::from(buho_params::MOTION_FRAME_PERIOD_MS) == 0 {
                buho.frame(now);
                if self.show.receiver_count() > 0 {
                    let _ = self.show.send(Show::Frame(frame(&buho, now, pose.at, pose.pulse_us, pose.led)));
                }
            }
            period += 1;
            let next = Duration::from_millis(period * u64::from(buho_params::MOTION_CONTROL_PERIOD_MS));
            if let Some(wait) = next.checked_sub(start.elapsed()) {
                sleep(wait);
            } else if start.elapsed().saturating_sub(next) > Duration::from_secs(2) {
                // The computer slept. The robot does not catch up on hours of moves; its clock just stood still.
                period = (start.elapsed().as_millis() / u128::from(buho_params::MOTION_CONTROL_PERIOD_MS)) as u64;
            }
        }
    }
}

fn frame(buho: &Buho, now: u64, at: [f32; 2], pulse_us: [Option<u32>; 2], led: bool) -> Arc<[u8]> {
    let screens = buho.screens(now);
    let on = [pulse_us[0].is_some(), pulse_us[1].is_some(), buho.is_asleep(), led, screens.on];
    let flags = on.iter().enumerate().fold(0u8, |f, (i, b)| f | u8::from(*b) << i);
    let mut out = Vec::with_capacity(12 + 2048);
    out.extend([1, flags, screens.contrast, 0]);
    out.extend(at.iter().flat_map(|a| a.to_le_bytes()));
    for eye in [Eye::Left, Eye::Right] {
        let picture = buho.picture(eye);
        let mut page = [0u8; 128];
        for i in 0..8 {
            if screens.on {
                picture.draw_page(i, &mut page);
            }
            out.extend(page);
        }
    }
    out.into()
}
