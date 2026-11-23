//! Common driver traits and abstractions for CodeBot OS.

use core::fmt;

/// Represents the functional category of a hardware driver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverType {
    /// Serial communication (UART, COM ports).
    Serial,
    /// Video and text display.
    Display,
    /// Persistent storage (SATA, NVMe, ATA).
    Storage,
    /// Network interfaces (Ethernet, Wi-Fi).
    Network,
    /// System timers and RTC.
    Timer,
    /// User input devices (PS/2 keyboard, mouse).
    Input,
    /// Generic or unclassified hardware.
    Other,
}

/// Operational status of a hardware device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverStatus {
    /// Driver registered but not yet initialized.
    Uninitialized,
    /// Driver initialized and operational.
    Ready,
    /// Device encountered an error.
    Error(DriverError),
    /// Driver safely suspended or stopped.
    Stopped,
}

/// Errors that can occur during driver lifecycle and operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DriverError {
    /// Target hardware was not detected or probing failed.
    HardwareNotFound,
    /// Device failed initialization handshake or self-test.
    InitializationFailed,
    /// Low-level I/O communication error.
    IoError,
    /// Device timed out waiting for ready state.
    Timeout,
    /// Device buffer or queue is full.
    BufferFull,
    /// Requested operation is not supported by this driver.
    NotSupported,
    /// Driver is in an invalid state for the requested operation.
    InvalidState,
}

impl fmt::Display for DriverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::HardwareNotFound => write!(f, "Hardware not detected"),
            Self::InitializationFailed => write!(f, "Device initialization failed"),
            Self::IoError => write!(f, "I/O bus error"),
            Self::Timeout => write!(f, "Operation timed out"),
            Self::BufferFull => write!(f, "Device buffer full"),
            Self::NotSupported => write!(f, "Operation not supported"),
            Self::InvalidState => write!(f, "Invalid driver state"),
        }
    }
}

/// Fundamental lifecycle interface for all CodeBot OS drivers.
pub trait Driver {
    /// Human-readable identifier for the driver.
    fn name(&self) -> &'static str;

    /// Functional category of the hardware.
    fn driver_type(&self) -> DriverType;

    /// Initialize the underlying hardware device.
    fn init(&mut self) -> Result<(), DriverError>;

    /// Gracefully stop the device and release resources.
    fn shutdown(&mut self) -> Result<(), DriverError>;

    /// Current operational status of the driver.
    fn status(&self) -> DriverStatus;
}

/// Interface for character-based sequential output devices (serial consoles, text displays).
pub trait CharOutput {
    /// Write a single raw byte to the device.
    fn write_byte(&mut self, byte: u8) -> Result<(), DriverError>;

    /// Write an entire UTF-8 string slice to the device.
    fn write_str(&mut self, s: &str) -> Result<(), DriverError> {
        for byte in s.bytes() {
            self.write_byte(byte)?;
        }
        Ok(())
    }

    /// Flush any internal device write buffers.
    fn flush(&mut self) -> Result<(), DriverError> {
        Ok(())
    }
}

/// Interface for character-based sequential input devices (keyboards, serial receivers).
pub trait CharInput {
    /// Read a single byte if available without blocking.
    fn read_byte(&mut self) -> Result<Option<u8>, DriverError>;
}
