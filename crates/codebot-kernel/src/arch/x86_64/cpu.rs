//! Low-level x86_64 CPU instructions.

/// Halt the CPU until the next external interrupt arrives.
#[inline]
pub fn halt() {
    #[cfg(all(target_arch = "x86_64", not(test)))]
    unsafe {
        core::arch::asm!("hlt", options(nomem, nostack, preserves_flags));
    }
}

/// Disable maskable interrupts.
#[inline]
pub fn disable_interrupts() {
    #[cfg(all(target_arch = "x86_64", not(test)))]
    unsafe {
        core::arch::asm!("cli", options(nomem, nostack, preserves_flags));
    }
}

/// Enable maskable interrupts.
#[inline]
pub fn enable_interrupts() {
    #[cfg(all(target_arch = "x86_64", not(test)))]
    unsafe {
        core::arch::asm!("sti", options(nomem, nostack, preserves_flags));
    }
}

/// Infinite halt loop used during kernel panics or idle state.
pub fn halt_loop() -> ! {
    loop {
        halt();
    }
}
