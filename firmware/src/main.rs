//! # buho-fw: firmware of the desk robot (Lolin S2 Mini, ESP32-S2)
//!
//! A thin shell. Every decision is made in `buho-core`, which is tested on the computer; here are only wires.
//!
//! | Task | Runs | Does |
//! | --- | --- | --- |
//! | `control` | in an interrupt, every 20 ms | lines and touch into the core, servo pulses out |
//! | `eye` (2) | when nothing else runs | draws its picture and sends what changed to its display |
//! | `usb` | | lines in, lines out, the 1200 baud touch |
//! | `buzzer` | in the same interrupt | plays a phrase step by step |
//! | `store` | when trims are saved | writes them to the flash |
//!
//! The ESP32-S2 calculates with floats in software, so drawing an eye takes long. That is why `control` runs in an interrupt: a slow picture never
//! makes the head jerk. If the drawing is slower than 25 pictures a second, the displays skip some; nothing waits for them.

#![no_std]
#![no_main]

mod board;
mod buzzer;
mod control;
mod eye;
mod logger;
mod servos;
mod shared;
mod store;
mod system;
mod touch;
mod usb;

use core::fmt::Write as _;

use buho_core::{Buho, Identity};
use embassy_executor::{SpawnError, SpawnToken, Spawner};
use embassy_time::{Duration, Timer};
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::interrupt::Priority;
use esp_hal::rng::Rng;
use esp_hal::timer::timg::TimerGroup;
use esp_rtos::embassy::InterruptExecutor;
use static_cell::StaticCell;

use board::Board;

esp_bootloader_esp_idf::esp_app_desc!();

static CONTROL: StaticCell<InterruptExecutor<1>> = StaticCell::new();
static BUHO: StaticCell<Buho> = StaticCell::new();

#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    logger::init();
    let reset = system::reset_reason();
    let peripherals = esp_hal::init(esp_hal::Config::default().with_cpu_clock(CpuClock::max()));
    system::clear_rom_download_request();
    let board = Board::new(peripherals);
    esp_rtos::start(TimerGroup::new(board.timer).timer0, board.interrupt0);

    let mut serial = heapless::String::<16>::new();
    if let [.., a, b, c] = esp_hal::efuse::base_mac_address().as_bytes() {
        let _ = write!(serial, "{a:02x}{b:02x}{c:02x}");
    }
    log::info!("buho-fw {} on {}, serial {serial}, reset: {reset}", env!("CARGO_PKG_VERSION"), buho_params::PINS_BOARD);
    if reset == "brownout" {
        log::warn!("the 5 V dipped: too much current for this port or cable, see docs/software/wiring.md");
    }

    let mut store = store::Store::new(board.flash).map_err(|e| log::warn!("trims cannot be kept: {e}")).ok();
    let trims = match &mut store {
        Some(s) => s.load().await,
        None => buho_core::Trims::default(),
    };
    let id = Identity { fw: env!("CARGO_PKG_VERSION"), serial: serial.clone(), sim: false, reset };
    let buho = BUHO.init(Buho::new(id, trims, Rng::new().random()));

    let urgent = CONTROL.init(InterruptExecutor::new(board.interrupt1)).start(Priority::Priority2);
    match control::run(buho, board.pwm, board.touch, board.led, board.watchdog) {
        Ok(token) => urgent.spawn(token),
        Err(e) => log::error!("control does not start: {e:?}"),
    }
    let [left, right] = board.eyes;
    // A body with one display has it on the left bus, and the mind is told that the right one is not there.
    let right = if buho_core::ONE_DISPLAY { None } else { right };
    spawn(spawner, "left eye", eye::run(0, left));
    spawn(spawner, "right eye", eye::run(1, right));
    spawn(spawner, "usb", usb::run(board.usb, serial));
    if let Some(store) = store {
        spawn(spawner, "store", store::run(store));
    }
    loop {
        Timer::after(Duration::from_secs(300)).await;
        let [left, right] = shared::frames_drawn();
        log::info!("pictures in 5 minutes: left {left}, right {right}");
    }
}

fn spawn<S>(spawner: Spawner, name: &str, token: Result<SpawnToken<S>, SpawnError>) {
    match token {
        Ok(token) => spawner.spawn(token),
        Err(e) => log::error!("{name} does not start: {e:?}"),
    }
}
