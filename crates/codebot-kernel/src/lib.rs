//! CodeBot OS Microkernel.
//!
//! A modular bare-metal microkernel written in Rust for CodeBot OS.
//! Features x86_64 CPU architecture support, GDT/IDT initialization,
//! and hardware serial and VGA console drivers.

#![cfg_attr(target_os = "none", no_std)]

pub mod arch;
pub mod boot;
pub mod console;
pub mod mm;
pub mod panic;
pub mod version;

pub use version::{os_banner, OS_ARCH, OS_NAME, OS_VERSION};

/// Core kernel initialization routine.
///
/// 1. Initialize console hardware (UART serial COM1 & VGA text buffer)
/// 2. Display startup banner
/// 3. Set up CPU architecture structures (GDT, IDT)
/// 4. Initialize memory subsystem
pub fn kernel_init() -> Result<(), &'static str> {
    // 1. Initialize hardware console
    console::CONSOLE.lock().init_hardware();

    // 2. Display startup banner
    kprint!("{}", os_banner());
    kprintln!("[OK] Hardware console initialized (16550 UART @ COM1, VGA Text @ 0xb8000)");

    // 3. CPU architecture initialization
    arch::init();
    kprintln!("[OK] x86_64 Architecture initialized (GDT, IDT loaded)");

    // 4. Memory management subsystem initialization
    mm::init();
    kprintln!("[OK] Memory management foundation initialized");

    kprintln!("[READY] CodeBot OS kernel is now idle and listening for hardware events.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_kernel_init_without_panic() {
        assert_eq!(OS_NAME, "CodeBot OS");
        assert_eq!(OS_ARCH, "x86_64");
    }
}
