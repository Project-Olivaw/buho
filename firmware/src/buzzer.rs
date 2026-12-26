//! The optional passive buzzer: a square wave whose pitch changes every few milliseconds. Follows `voice-esp` of olivaw-voice.

use embassy_time::{Duration, Instant, Timer as Sleep};
use esp_hal::gpio::{AnyPin, DriveMode};
use esp_hal::ledc::channel::{self, Channel, ChannelHW as _, ChannelIFace as _};
use esp_hal::ledc::timer::{self, LSClockSource, Timer, TimerIFace as _, config::Duty};
use esp_hal::ledc::{Ledc, LowSpeed};
use esp_hal::time::Rate;
use voice_buzzer::{Player, Profile, Step};

use crate::shared::SOUND;

const DUTY_MAX: u32 = 1 << 10;

/// Timer 1 and channel 2 of the PWM block.
pub struct Buzzer {
    ledc: &'static Ledc<'static>,
    channel: Channel<'static, LowSpeed>,
}

fn config(hz: u32) -> timer::config::Config<LSClockSource> {
    timer::config::Config {
        duty: Duty::Duty10Bit,
        clock_source: LSClockSource::APBClk,
        frequency: Rate::from_hz(hz.max(80)),
    }
}

impl Buzzer {
    /// Silent.
    pub fn new(
        ledc: &'static Ledc<'static>,
        tone: &'static mut Timer<'static, LowSpeed>,
        pin: AnyPin<'static>,
    ) -> Result<Self, &'static str> {
        tone.configure(config(1000)).map_err(|_| "buzzer timer")?;
        let mut channel = ledc.channel::<LowSpeed>(channel::Number::Channel2, pin);
        channel
            .configure(channel::config::Config { timer: tone, duty_pct: 0, drive_mode: DriveMode::PushPull })
            .map_err(|_| "buzzer channel")?;
        Ok(Self { ledc, channel })
    }

    fn apply(&self, step: Step) {
        if step.hz == 0 {
            return self.silence();
        }
        // A second handle for the same timer: it only changes the pitch.
        let _ = self.ledc.timer::<LowSpeed>(timer::Number::Timer1).configure(config(step.hz.into()));
        self.channel.set_duty_hw(u32::from(step.duty_permille.min(500)) * DUTY_MAX / 1000);
    }

    /// No current through the coil.
    fn silence(&self) {
        self.channel.set_duty_hw(0);
    }
}

/// Plays one phrase after the other. A new one replaces the old one.
#[embassy_executor::task]
pub async fn run(buzzer: Buzzer) {
    let mut player = Player::new(Profile::DEFAULT);
    loop {
        buzzer.silence();
        player.play(&SOUND.wait().await);
        while let Some(step) = player.next_step() {
            let end = Instant::now() + Duration::from_micros(step.dur_us.into());
            buzzer.apply(step);
            Sleep::at(end).await;
            if let Some(next) = SOUND.try_take() {
                player.play(&next);
            }
        }
    }
}
