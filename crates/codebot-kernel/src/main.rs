//! Main entry point for CodeBot OS kernel binary.

#![cfg_attr(target_os = "none", no_std)]
#![cfg_attr(target_os = "none", no_main)]

#[cfg(target_os = "none")]
use codebot_kernel::arch::x86_64::cpu::halt_loop;
#[cfg(target_os = "none")]
use codebot_kernel::kernel_init;

/// Kernel entry point called by the bootloader / QEMU on bare-metal target.
#[cfg(target_os = "none")]
#[no_mangle]
pub extern "C" fn _start() -> ! {
    let _ = kernel_init();
    halt_loop()
}

/// Host stub to allow building and testing inside the workspace on host OS (Windows, Linux, macOS).
#[cfg(not(target_os = "none"))]
fn main() {
    println!("CodeBot OS Kernel Binary (Host Stub)");
    println!("To build for bare-metal x86_64 target:");
    println!("  cargo build -p codebot-kernel --target x86_64-unknown-none");
}
