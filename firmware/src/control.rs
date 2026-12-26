//! Every 20 ms: lines and touch in, servos out. Runs in an interrupt, above everything else but USB.

use core::sync::atomic::Ordering;

use buho_core::{Buho, Ms};
use buho_params::{MOTION_CONTROL_PERIOD_MS, MOTION_FRAME_PERIOD_MS};
use buho_proto::{Eye, encode_event};
use embassy_executor::Spawner;
use embassy_time::{Duration, Instant, Ticker};
use esp_hal::gpio::{AnyPin, Output};
use esp_hal::peripherals::TIMG1;
use esp_hal::timer::timg::{MwdtStage, Wdt};

use crate::board::PwmPins;
use crate::shared::{EYE_THERE, LINES, OPENED, PICTURES, SAVE, SOUND, send_line};
use crate::touch::Wire;
use crate::{buzzer, servos};

const PICTURE_EVERY: u32 = MOTION_FRAME_PERIOD_MS / MOTION_CONTROL_PERIOD_MS;

/// Owns the mind.
#[embassy_executor::task]
pub async fn run(
    buho: &'static mut Buho,
    pwm: PwmPins,
    touch: AnyPin<'static>,
    mut led: Output<'static>,
    mut watchdog: Wdt<TIMG1<'static>>,
) {
    let mut wire = Wire::new(touch);
    let servos = match servos::init(pwm) {
        Ok((servos, buzzer)) => {
            if let Ok(token) = buzzer::run(buzzer) {
                #[allow(unsafe_code)]
                // SAFETY: called inside a task of embassy-executor, and the spawner is used at once and not kept.
                let here = unsafe { Spawner::for_current_executor() }.await;
                here.spawn(token);
            }
            Some(servos)
        }
        Err(e) => {
            log::error!("no PWM ({e}): the head stays still");
            None
        }
    };
    // The PWM goes on without the program. If the program stops, the chip restarts and the servos let go.
    watchdog.set_timeout(MwdtStage::Stage0, esp_hal::time::Duration::from_secs(3));
    watchdog.enable();
    let mut ticker = Ticker::every(Duration::from_millis(MOTION_CONTROL_PERIOD_MS.into()));
    let mut period = 0u32;
    loop {
        ticker.next().await;
        watchdog.feed();
        let now: Ms = Instant::now().as_millis();
        let [left, right] = EYE_THERE.each_ref().map(|e| e.load(Ordering::Relaxed));
        buho.set_eyes_there(left, right);
        if OPENED.try_take().is_some() {
            buho.introduce();
        }
        while let Ok(line) = LINES.try_receive() {
            buho.line(now, &line);
        }
        buho.feel(now, wire.read());
        let pose = buho.tick(now);
        if let Some(servos) = &servos {
            servos.write(pose.pulse_us);
        }
        led.set_level(pose.led.into());
        while let Some(event) = buho.next_event() {
            send_line(&encode_event(&event));
        }
        if let Some(phrase) = buho.take_sound() {
            SOUND.signal(phrase);
        }
        if let Some(trims) = buho.take_trims_to_save() {
            SAVE.signal(trims);
        }
        period = period.wrapping_add(1);
        if period.is_multiple_of(PICTURE_EVERY) {
            buho.frame(now);
            let screens = buho.screens(now);
            for (picture, eye) in PICTURES.iter().zip([Eye::Left, Eye::Right]) {
                picture.signal((buho.picture(eye), screens));
            }
        }
    }
}
