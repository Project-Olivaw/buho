//! PWM for two servos and the buzzer. The chip makes the pulses by itself: a late task never disturbs one.

use buho_params::SERVO_PERIOD_US;
use esp_hal::gpio::DriveMode;
use esp_hal::ledc::channel::{self, Channel, ChannelHW as _, ChannelIFace as _};
use esp_hal::ledc::timer::{self, LSClockSource, Timer, TimerIFace as _, config::Duty};
use esp_hal::ledc::{LSGlobalClkSource, Ledc, LowSpeed};
use esp_hal::time::Rate;
use static_cell::StaticCell;

use crate::board::PwmPins;
use crate::buzzer::Buzzer;

const DUTY_MAX: u32 = 1 << 14;
const _: () = assert!(SERVO_PERIOD_US == 20_000);

type Pwm = Channel<'static, LowSpeed>;

/// The two servo outputs: yaw, pitch.
pub struct Servos([Pwm; 2]);

static BLOCK: StaticCell<Ledc<'static>> = StaticCell::new();
static SERVO_TIMER: StaticCell<Timer<'static, LowSpeed>> = StaticCell::new();
static BUZZER_TIMER: StaticCell<Timer<'static, LowSpeed>> = StaticCell::new();

/// Timer 0 with channels 0 and 1 for the servos, timer 1 with channel 2 for the buzzer. All of them silent.
pub fn init(p: PwmPins) -> Result<(Servos, Buzzer), &'static str> {
    let ledc = BLOCK.init(Ledc::new(p.ledc));
    ledc.set_global_slow_clock(LSGlobalClkSource::APBClk);
    let ledc: &'static Ledc<'static> = ledc;

    let clock = SERVO_TIMER.init(ledc.timer::<LowSpeed>(timer::Number::Timer0));
    let config = timer::config::Config {
        duty: Duty::Duty14Bit,
        clock_source: LSClockSource::APBClk,
        frequency: Rate::from_hz(1_000_000 / SERVO_PERIOD_US),
    };
    clock.configure(config).map_err(|_| "servo timer")?;
    let clock: &'static Timer<'static, LowSpeed> = clock;
    let [yaw, pitch] = p.servos;
    let mut channels = [
        ledc.channel::<LowSpeed>(channel::Number::Channel0, yaw),
        ledc.channel::<LowSpeed>(channel::Number::Channel1, pitch),
    ];
    for c in &mut channels {
        c.configure(channel::config::Config { timer: clock, duty_pct: 0, drive_mode: DriveMode::PushPull })
            .map_err(|_| "servo channel")?;
    }
    let tone = BUZZER_TIMER.init(ledc.timer::<LowSpeed>(timer::Number::Timer1));
    Ok((Servos(channels), Buzzer::new(ledc, tone, p.buzzer)?))
}

impl Servos {
    /// Length of the pulses in microseconds, `None` for no signal: the servo lets go.
    pub fn write(&self, pulse_us: [Option<u32>; 2]) {
        for (channel, us) in self.0.iter().zip(pulse_us) {
            channel.set_duty_hw(us.map_or(0, |us| (us * DUTY_MAX + SERVO_PERIOD_US / 2) / SERVO_PERIOD_US));
        }
    }
}
