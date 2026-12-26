//! One display on its own bus. Draws the newest picture page by page and sends only the columns that changed.

use core::sync::atomic::Ordering;

use buho_core::{Picture, Screens};
use embassy_futures::yield_now;
use embassy_time::{Duration, Timer, with_timeout};
use eyes_core::raster::dirty_span;
use eyes_ssd1306::{ADDR_DEFAULT, Config, contrast, init, packet, power, window};

use crate::board::Bus;
use crate::shared::{EYE_THERE, PICTURES, count_frame};

const DISPLAY: Config = Config::OLED_096;
const _: () = assert!(ADDR_DEFAULT as u32 == buho_params::DISPLAYS_ADDRESS);
const TIMEOUT: Duration = Duration::from_millis(20);
const NAMES: [&str; 2] = ["left", "right"];

struct Lost;

async fn write(bus: &mut Bus, bytes: &[u8]) -> Result<(), Lost> {
    match with_timeout(TIMEOUT, bus.write_async(ADDR_DEFAULT, bytes)).await {
        Ok(Ok(())) => Ok(()),
        _ => Err(Lost),
    }
}

/// Side 0 is the left eye, 1 the right one.
#[embassy_executor::task(pool_size = 2)]
pub async fn run(side: usize, bus: Option<Bus>) {
    let Some(mut bus) = bus else {
        log::error!("{} eye: the I2C bus cannot be set up", NAMES[side]);
        return;
    };
    let mut told = false;
    loop {
        // A display that is missing, or that came loose, is looked for again and again: it can be plugged in while the robot runs.
        let there = start(&mut bus).await.is_ok();
        EYE_THERE[side].store(there, Ordering::Relaxed);
        if there {
            log::info!("{} eye: display found", NAMES[side]);
            told = false;
            let Err(Lost) = show(side, &mut bus).await;
            EYE_THERE[side].store(false, Ordering::Relaxed);
        }
        if !told {
            log::warn!("{} eye: no display answers at 0x3C; check its four wires", NAMES[side]);
            told = true;
        }
        Timer::after(Duration::from_secs(3)).await;
    }
}

async fn start(bus: &mut Bus) -> Result<(), Lost> {
    let (bytes, n) = init(&DISPLAY);
    write(bus, &bytes[..n]).await
}

async fn show(side: usize, bus: &mut Bus) -> Result<core::convert::Infallible, Lost> {
    // What the display holds. After power on that is noise, so the first picture is sent completely.
    let mut held: [Option<[u8; 128]>; 8] = [None; 8];
    let mut light: Option<Screens> = None;
    let mut out = [0u8; 129];
    loop {
        let (picture, screens): (Picture, Screens) = PICTURES[side].wait().await;
        if light.map(|l| l.contrast) != Some(screens.contrast) {
            write(bus, &contrast(screens.contrast)).await?;
        }
        if screens.on {
            for (page, held) in (0u8..).zip(&mut held) {
                let mut new = [0u8; 128];
                picture.draw_page(page, &mut new);
                let span = match held {
                    Some(old) => dirty_span(old, &new),
                    None => Some((0, 127)),
                };
                if let Some((first, last)) = span {
                    write(bus, &window(&DISPLAY, page, first)).await?;
                    write(bus, packet(&mut out, &new[usize::from(first)..=usize::from(last)])).await?;
                    *held = Some(new);
                }
                yield_now().await;
            }
            count_frame(side);
        }
        if light.map(|l| l.on) != Some(screens.on) {
            write(bus, &power(screens.on)).await?;
        }
        light = Some(screens);
    }
}
