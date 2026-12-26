//! A hand near a piece of copper tape, with nothing but one pin.
//!
//! The pin is pulled to ground and let go; the chip's own weak pull-up (about 45 kOhm) charges the wire, and the time until it reads high
//! grows with the capacity of the wire. A hand adds some picofarads. A button to ground never charges and gives the highest reading.
//!
//! The ESP32-S2 has a touch unit for this, but the pinned `esp-hal` has no driver for it.

use esp_hal::gpio::{AnyPin, Flex, InputConfig, Pull};

/// Measurements that are added up, so that single disturbances count less.
const ROUNDS: u32 = 8;
/// Gives up here: about 0.1 ms `[measure]`, the time a button costs.
const FULL: u32 = 1500;

/// The wire on the touch pin.
pub struct Wire(Flex<'static>);

impl Wire {
    /// Sets the pin up.
    pub fn new(pin: AnyPin<'static>) -> Self {
        let mut pin = Flex::new(pin);
        pin.apply_input_config(&InputConfig::default().with_pull(Pull::Up));
        pin.set_input_enable(true);
        pin.set_low();
        pin.set_output_enable(true);
        Self(pin)
    }

    /// One reading, without a unit: bigger is more hand.
    pub fn read(&mut self) -> u32 {
        (0..ROUNDS).map(|_| critical_section::with(|_| self.charge())).sum()
    }

    /// Lets go, counts until the pin is high, and empties the wire again for the next round.
    #[esp_hal::ram]
    fn charge(&mut self) -> u32 {
        self.0.set_output_enable(false);
        let mut n = 0;
        while n < FULL && !self.0.is_high() {
            n += 1;
        }
        self.0.set_output_enable(true);
        n
    }
}
