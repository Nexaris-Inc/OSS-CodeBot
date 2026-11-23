//! Panic handler for CodeBot OS.
//!
//! Outputs diagnostic panic info to Serial COM1 and VGA before halting the CPU.

#[cfg(target_os = "none")]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo) -> ! {
    use crate::console::CONSOLE;
    use crate::arch::x86_64::cpu::halt_loop;

    {
        let mut console = CONSOLE.lock();
        console.write_str("\n\n!!!!!!!!!!!!!!!! KERNEL PANIC !!!!!!!!!!!!!!!!\n");
        if let Some(location) = info.location() {
            let _ = core::fmt::write(
                &mut *console,
                format_args!("Location: {}:{}\n", location.file(), location.line()),
            );
        }
        let _ = core::fmt::write(
            &mut *console,
            format_args!("Details: {}\n", info.message()),
        );
        console.write_str("System halted. Please reboot.\n");
    }

    halt_loop()
}
