//! Hardware drivers and abstraction framework for CodeBot OS.
//!
//! Provides core drivers including 16550 UART Serial and VGA 80x25 Text Display,
//! structured with modular traits for low-level OS operations.

#![cfg_attr(target_os = "none", no_std)]

pub mod io;
pub mod manager;
pub mod serial;
pub mod traits;
pub mod vga;

pub use io::{NativePortIo, PortIo};
pub use manager::{MultiplexedConsole, MAX_DRIVERS};
pub use serial::{SerialPort, COM1_BASE, COM2_BASE};
pub use traits::{CharInput, CharOutput, Driver, DriverError, DriverStatus, DriverType};
pub use vga::{Color, ColorCode, HardwareVgaBuffer, ScreenChar, VgaBuffer, VgaTextDriver, VGA_HEIGHT, VGA_WIDTH};
