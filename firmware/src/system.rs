//! Restarts.

use esp_hal::peripherals::LPWR;
use esp_hal::rtc_cntl::SocResetReason;

/// Restarts into the loader in the chip's ROM, which takes a new firmware over USB.
pub fn restart_into_loader() -> ! {
    LPWR::regs().options1().modify(|_, w| w.force_download_boot().set_bit());
    esp_hal::system::software_reset()
}

/// The request stays set over a restart. Clear it early, or the next restart ends in the loader again.
pub fn clear_rom_download_request() {
    LPWR::regs().options1().modify(|_, w| w.force_download_boot().clear_bit());
}

/// Why the chip started, in the words of the protocol.
pub fn reset_reason() -> &'static str {
    use SocResetReason as R;
    match esp_hal::system::reset_reason() {
        Some(R::ChipPowerOn) => "power",
        Some(R::SysBrownOut) => "brownout",
        Some(R::CoreSw | R::Cpu0Sw) => "software",
        Some(
            R::CoreMwdt0
            | R::CoreMwdt1
            | R::CoreRtcWdt
            | R::Cpu0Mwdt0
            | R::Cpu0Mwdt1
            | R::Cpu0RtcWdt
            | R::SysRtcWdt
            | R::SysSuperWdt,
        ) => "watchdog",
        _ => "other",
    }
}
