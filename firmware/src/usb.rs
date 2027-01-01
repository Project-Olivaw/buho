//! The USB serial port of the chip itself: lines in, lines out.
//!
//! *1200 baud touch:* when the computer sets 1200 baud and closes the port, the chip restarts into its ROM loader. That is how
//! `scripts/flash.sh` installs a new firmware without anybody pressing a button.

use core::fmt::Write as _;

use embassy_futures::join::join3;
use embassy_futures::select::{Either, select};
use embassy_time::{Duration, Timer};
use embassy_usb::class::cdc_acm::{CdcAcmClass, ControlChanged, Receiver, Sender, State};
use embassy_usb::{Builder, Config};
use esp_hal::usb::otg::Usb;
use esp_hal::usb::otg::embassy_usb_device::{Config as DriverConfig, Driver};
use heapless::String;
use static_cell::StaticCell;

use crate::board::UsbPins;
use crate::shared::{LINES, LineIn, OPENED, OUT};
use crate::system;

const PACKET: usize = 64;
/// Espressif's vendor number with the number of its serial example. Other robots of this project use the same pair, so programs must look at the
/// serial number, which starts with the robot's name (`buho-`, or the name of the body the firmware was built for). Before anybody sells one: ask for an own number at github.com/espressif/usb-pids.
const VID_PID: (u16, u16) = (0x303A, 0x3001);
const TOUCH_BAUD: u32 = 1200;

type Bus = Driver<'static>;

static BUFFER: StaticCell<[u8; 1024]> = StaticCell::new();
static CONFIG: StaticCell<[u8; 256]> = StaticCell::new();
static BOS: StaticCell<[u8; 256]> = StaticCell::new();
static CONTROL: StaticCell<[u8; 64]> = StaticCell::new();
static STATE: StaticCell<State<'static>> = StaticCell::new();
static SERIAL: StaticCell<String<24>> = StaticCell::new();

/// The device, the reader and the writer.
#[embassy_executor::task]
pub async fn run(pins: UsbPins, chip: String<16>) {
    let serial = SERIAL.init(String::new());
    let _ = write!(serial, "{}-{chip}", buho_params::ROBOT_NAME);
    let mut config = Config::new(VID_PID.0, VID_PID.1);
    config.manufacturer = Some("Project Olivaw");
    config.product = Some("desk robot");
    config.serial_number = Some(serial.as_str());
    config.max_power = 500; // the servos are fed from the same plug
    config.max_packet_size_0 = 64;
    let driver = Driver::new(Usb::new_fs(pins.usb, pins.dp, pins.dm), BUFFER.init([0; 1024]), DriverConfig::default());
    let mut builder =
        Builder::new(driver, config, CONFIG.init([0; 256]), BOS.init([0; 256]), &mut [], CONTROL.init([0; 64]));
    let class = CdcAcmClass::new(&mut builder, STATE.init(State::new()), PACKET as u16);
    let mut usb = builder.build();
    let (mut tx, mut rx, control) = class.split_with_control();
    join3(usb.run(), reader(&mut rx, &control), writer(&mut tx)).await;
}

async fn reader(rx: &mut Receiver<'static, Bus>, control: &ControlChanged<'static>) {
    let mut packet = [0u8; PACKET];
    loop {
        rx.wait_connection().await;
        OPENED.signal(());
        let mut line = LineIn::new();
        loop {
            match select(rx.read_packet(&mut packet), control.control_changed()).await {
                Either::First(Ok(n)) => {
                    for &b in &packet[..n] {
                        if b == b'\n' || b == b'\r' {
                            // A full queue makes the computer wait: USB has its own brake.
                            LINES.send(core::mem::take(&mut line)).await;
                        } else {
                            // What does not fit is lost, and the line is one byte too long, which the core refuses.
                            let _ = line.push(b);
                        }
                    }
                }
                Either::First(Err(_)) => break,
                Either::Second(()) => {
                    if rx.line_coding().data_rate() == TOUCH_BAUD && !control.dtr() {
                        Timer::after(Duration::from_millis(50)).await;
                        system::restart_into_loader();
                    }
                    if control.dtr() {
                        OPENED.signal(());
                    }
                }
            }
        }
    }
}

async fn writer(tx: &mut Sender<'static, Bus>) {
    let mut packet = [0u8; PACKET];
    loop {
        tx.wait_connection().await;
        loop {
            let n = OUT.read(&mut packet).await;
            if tx.write_packet(&packet[..n]).await.is_err() {
                break;
            }
            // A full packet at the end needs an empty one, or the computer waits for more.
            if n == PACKET && OUT.is_empty() && tx.write_packet(&[]).await.is_err() {
                break;
            }
        }
    }
}
