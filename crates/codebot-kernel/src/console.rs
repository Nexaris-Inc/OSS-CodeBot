//! Kernel Console and Logging infrastructure.

use core::fmt;
use codebot_drivers::{CharOutput, Color, ColorCode, HardwareVgaBuffer, NativePortIo, SerialPort, VgaTextDriver, COM1_BASE};

/// Minimal spinlock for single-core bare-metal synchronization without external crates.
pub struct SpinMutex<T> {
    lock: core::sync::atomic::AtomicBool,
    data: core::cell::UnsafeCell<T>,
}

unsafe impl<T: Send> Sync for SpinMutex<T> {}
unsafe impl<T: Send> Send for SpinMutex<T> {}

impl<T> SpinMutex<T> {
    pub const fn new(data: T) -> Self {
        Self {
            lock: core::sync::atomic::AtomicBool::new(false),
            data: core::cell::UnsafeCell::new(data),
        }
    }

    pub fn lock(&self) -> SpinMutexGuard<'_, T> {
        while self.lock.swap(true, core::sync::atomic::Ordering::Acquire) {
            core::hint::spin_loop();
        }
        SpinMutexGuard { mutex: self }
    }
}

pub struct SpinMutexGuard<'a, T> {
    mutex: &'a SpinMutex<T>,
}

impl<'a, T> core::ops::Deref for SpinMutexGuard<'a, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        unsafe { &*self.mutex.data.get() }
    }
}

impl<'a, T> core::ops::DerefMut for SpinMutexGuard<'a, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.mutex.data.get() }
    }
}

impl<'a, T> Drop for SpinMutexGuard<'a, T> {
    fn drop(&mut self) {
        self.mutex.lock.store(false, core::sync::atomic::Ordering::Release);
    }
}

/// Global kernel console combining Serial and VGA text output.
pub struct KernelConsole {
    serial: Option<SerialPort<NativePortIo>>,
    vga: Option<VgaTextDriver<HardwareVgaBuffer>>,
}

impl KernelConsole {
    pub const fn uninit() -> Self {
        Self {
            serial: None,
            vga: None,
        }
    }

    /// Initialize hardware serial and VGA output devices.
    pub fn init_hardware(&mut self) {
        let mut serial = SerialPort::new_com1();
        if serial.init().is_ok() {
            self.serial = Some(serial);
        }

        unsafe {
            let mut vga = VgaTextDriver::new_hardware();
            vga.set_color(Color::LightCyan, Color::Black);
            if vga.init().is_ok() {
                self.vga = Some(vga);
            }
        }
    }

    /// Write raw formatted string to active output sinks.
    pub fn write_str(&mut self, s: &str) {
        if let Some(ref mut serial) = self.serial {
            let _ = serial.write_str(s);
        }
        if let Some(ref mut vga) = self.vga {
            let _ = vga.write_str(s);
        }
    }
}

impl fmt::Write for KernelConsole {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        self.write_str(s);
        Ok(())
    }
}

pub static CONSOLE: SpinMutex<KernelConsole> = SpinMutex::new(KernelConsole::uninit());

/// Print string to the kernel console (serial + VGA).
#[macro_export]
macro_rules! kprint {
    ($($arg:tt)*) => {
        $crate::console::_print(format_args!($($arg)*))
    };
}

/// Print string with trailing newline to the kernel console (serial + VGA).
#[macro_export]
macro_rules! kprintln {
    () => ($crate::kprint!("\n"));
    ($($arg:tt)*) => ($crate::kprint!("{}\n", format_args!($($arg)*)));
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    let mut console = CONSOLE.lock();
    let _ = console.write_fmt(args);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_spin_mutex() {
        let mutex = SpinMutex::new(42);
        {
            let mut guard = mutex.lock();
            *guard += 1;
        }
        assert_eq!(*mutex.lock(), 43);
    }
}
