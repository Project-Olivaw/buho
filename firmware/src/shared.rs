//! What the tasks give each other. Every lock is a short critical section; nobody waits while holding one.

use core::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use buho_core::{Phrase, Picture, Screens, Trims};
use buho_proto::LINE_MAX;
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex as Raw;
use embassy_sync::channel::Channel;
use embassy_sync::pipe::Pipe;
use embassy_sync::signal::Signal;

/// A line from the computer. One byte more than allowed, so that a line that is too long is still recognised as such.
pub type LineIn = heapless::Vec<u8, { LINE_MAX + 1 }>;

/// Lines from the computer, for `control`.
pub static LINES: Channel<Raw, LineIn, 6> = Channel::new();
/// The port was opened: introduce yourself.
pub static OPENED: Signal<Raw, ()> = Signal::new();
/// Bytes for the computer: events, and the log on lines that start with `# `.
pub static OUT: Pipe<Raw, 4096> = Pipe::new();
/// The newest picture for each display: left, right. An old one that was not drawn yet is replaced.
pub static PICTURES: [Signal<Raw, (Picture, Screens)>; 2] = [Signal::new(), Signal::new()];
/// The next sound.
pub static SOUND: Signal<Raw, Phrase> = Signal::new();
/// Trims for the flash.
pub static SAVE: Signal<Raw, Trims> = Signal::new();

/// Which display answers. The S2 has no compare-and-swap, plain loads and stores are fine.
pub static EYE_THERE: [AtomicBool; 2] = [AtomicBool::new(false), AtomicBool::new(false)];
/// Pictures drawn since the last look.
pub static DRAWN: [AtomicU32; 2] = [AtomicU32::new(0), AtomicU32::new(0)];

/// Counts one picture. Only the task of that display writes the counter, so this is no race worth a lock.
pub fn count_frame(side: usize) {
    DRAWN[side].store(DRAWN[side].load(Ordering::Relaxed).wrapping_add(1), Ordering::Relaxed);
}

/// Pictures since the last call.
pub fn frames_drawn() -> [u32; 2] {
    DRAWN.each_ref().map(|d| {
        let n = d.load(Ordering::Relaxed);
        d.store(0, Ordering::Relaxed);
        n
    })
}

/// Queues a whole line, or nothing: lines never mix, and a computer that does not read never stops the robot.
pub fn send_line(line: &[u8]) {
    critical_section::with(|_| {
        if OUT.free_capacity() > line.len() {
            let _ = OUT.try_write(line);
            let _ = OUT.try_write(b"\n");
        }
    });
}
