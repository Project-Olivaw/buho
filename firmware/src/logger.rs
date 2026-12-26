//! The log goes to the computer on lines that start with `# `, so that programs can skip it, and to the serial pins of the chip.

use core::fmt::Write as _;

use heapless::String;

use crate::shared::send_line;

struct Logger;

static LOGGER: Logger = Logger;

impl log::Log for Logger {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record<'_>) {
        if self.enabled(record.metadata()) {
            esp_println::println!("{:<5} {}", record.level(), record.args());
            let mut line = String::<200>::new();
            let _ = write!(line, "# {} {}", record.level(), record.args()); // longer ones are cut
            send_line(line.as_bytes());
        }
    }

    fn flush(&self) {}
}

/// Call once, first of all.
pub fn init() {
    #[allow(unsafe_code)]
    // SAFETY: called once from `main` before any other task or interrupt that logs exists. The S2 has no compare-and-swap, so the versions
    // without `racy` do not exist for it.
    unsafe {
        let _ = log::set_logger_racy(&LOGGER);
        log::set_max_level_racy(log::LevelFilter::Info);
    }
}
