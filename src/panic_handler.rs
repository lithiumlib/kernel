use core::panic::PanicInfo;

use crate::println;

#[panic_handler]
pub fn panic(info: &PanicInfo) -> ! {
    println!("lithiumos kernel panic: {info}");

    let _ = sbi::system_reset::system_reset(
        sbi::system_reset::ResetType::Shutdown,
        sbi::system_reset::ResetReason::SystemFailure,
    );
    println!("System reset failed, halting");
    loop {}
}

