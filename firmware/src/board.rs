//! Which pin is what. The only place that knows the wiring, checked against `hardware/params.toml` when it is compiled.

use buho_params as p;
use esp_hal::Async;
use esp_hal::gpio::{AnyPin, Level, Output, OutputConfig};
use esp_hal::i2c::master::{Config, I2c, SoftwareTimeout};
use esp_hal::peripherals::{
    FLASH, FROM_CPU_INTR0, FROM_CPU_INTR1, GPIO19, GPIO20, LEDC, Peripherals, TIMG0, TIMG1, USB_FS,
};
use esp_hal::time::{Duration, Rate};
use esp_hal::timer::timg::{TimerGroup, Wdt};

const _: () = assert!(p::PINS_SERVO_YAW_GPIO == 16 && p::PINS_SERVO_PITCH_GPIO == 18);
const _: () = assert!(p::PINS_EYE_LEFT_SDA_GPIO == 33 && p::PINS_EYE_LEFT_SCL_GPIO == 35);
const _: () = assert!(p::PINS_EYE_RIGHT_SDA_GPIO == 37 && p::PINS_EYE_RIGHT_SCL_GPIO == 39);
const _: () = assert!(p::PINS_TOUCH_GPIO == 4 && p::PINS_BUZZER_GPIO == 17 && p::PINS_LED_GPIO == 15);

/// One display's own bus.
pub type Bus = I2c<'static, Async>;

/// The USB block and its two fixed pins.
pub struct UsbPins {
    pub usb: USB_FS<'static>,
    pub dp: GPIO20<'static>,
    pub dm: GPIO19<'static>,
}

/// The PWM block and what hangs on it: yaw and pitch, the buzzer.
pub struct PwmPins {
    pub ledc: LEDC<'static>,
    pub servos: [AnyPin<'static>; 2],
    pub buzzer: AnyPin<'static>,
}

/// The parts of the board, each for the task that owns it.
pub struct Board {
    pub pwm: PwmPins,
    /// Left, right. `None` when the bus could not be set up.
    pub eyes: [Option<Bus>; 2],
    pub touch: AnyPin<'static>,
    pub led: Output<'static>,
    pub usb: UsbPins,
    pub flash: FLASH<'static>,
    pub timer: TIMG0<'static>,
    pub watchdog: Wdt<TIMG1<'static>>,
    pub interrupt0: FROM_CPU_INTR0<'static>,
    pub interrupt1: FROM_CPU_INTR1<'static>,
}

impl Board {
    /// Splits the chip. No pin of a servo is driven here: it stays without a signal until the core wants to move.
    pub fn new(p: Peripherals) -> Self {
        let config = Config::default()
            .with_frequency(Rate::from_khz(400))
            // A display with a loose wire must not hold its task for ever.
            .with_software_timeout(SoftwareTimeout::Transaction(Duration::from_millis(100)));
        let left = I2c::new(p.I2C0, config).map(|i| i.with_sda(p.GPIO33).with_scl(p.GPIO35).into_async());
        let right = I2c::new(p.I2C1, config).map(|i| i.with_sda(p.GPIO37).with_scl(p.GPIO39).into_async());
        Self {
            pwm: PwmPins { ledc: p.LEDC, servos: [p.GPIO16.into(), p.GPIO18.into()], buzzer: p.GPIO17.into() },
            eyes: [left.ok(), right.ok()],
            touch: p.GPIO4.into(),
            led: Output::new(p.GPIO15, Level::Low, OutputConfig::default()),
            usb: UsbPins { usb: p.USB_FS, dp: p.GPIO20, dm: p.GPIO19 },
            flash: p.FLASH,
            timer: p.TIMG0,
            watchdog: TimerGroup::new(p.TIMG1).wdt,
            interrupt0: p.FROM_CPU_INTR0,
            interrupt1: p.FROM_CPU_INTR1,
        }
    }
}
