//! Central Driver Manager for CodeBot OS.
//!
//! Handles driver registration, lifecycle orchestration, and multiplexed console I/O.

use crate::traits::{CharOutput, Driver, DriverError, DriverStatus, DriverType};

/// Maximum number of statically registered drivers.
pub const MAX_DRIVERS: usize = 16;

/// Central driver registry and coordinator.
pub struct DriverManager<'a> {
    drivers: [&'a mut dyn Driver; MAX_DRIVERS],
    driver_count: usize,
}

/// Helper container holding mutable references to initialized drivers.
pub struct DriverManagerContainer {
    count: usize,
}

impl DriverManagerContainer {
    pub const fn new() -> Self {
        Self { count: 0 }
    }

    pub fn count(&self) -> usize {
        self.count
    }
}

/// A multiplexed console output that forwards characters to multiple output devices.
pub struct MultiplexedConsole<O1: CharOutput, O2: CharOutput> {
    primary: O1,
    secondary: Option<O2>,
}

impl<O1: CharOutput, O2: CharOutput> MultiplexedConsole<O1, O2> {
    /// Create a new console with primary output and optional secondary output.
    pub const fn new(primary: O1, secondary: Option<O2>) -> Self {
        Self { primary, secondary }
    }

    /// Access reference to primary output device.
    pub fn primary(&self) -> &O1 {
        &self.primary
    }

    /// Access mutable reference to primary output device.
    pub fn primary_mut(&mut self) -> &mut O1 {
        &mut self.primary
    }

    /// Access reference to secondary output device.
    pub fn secondary(&self) -> Option<&O2> {
        self.secondary.as_ref()
    }

    /// Access mutable reference to secondary output device.
    pub fn secondary_mut(&mut self) -> Option<&mut O2> {
        self.secondary.as_mut()
    }
}

impl<O1: CharOutput, O2: CharOutput> CharOutput for MultiplexedConsole<O1, O2> {
    fn write_byte(&mut self, byte: u8) -> Result<(), DriverError> {
        self.primary.write_byte(byte)?;
        if let Some(ref mut sec) = self.secondary {
            let _ = sec.write_byte(byte);
        }
        Ok(())
    }

    fn write_str(&mut self, s: &str) -> Result<(), DriverError> {
        self.primary.write_str(s)?;
        if let Some(ref mut sec) = self.secondary {
            let _ = sec.write_str(s);
        }
        Ok(())
    }

    fn flush(&mut self) -> Result<(), DriverError> {
        self.primary.flush()?;
        if let Some(ref mut sec) = self.secondary {
            let _ = sec.flush();
        }
        Ok(())
    }
}

impl<O1: CharOutput, O2: CharOutput> core::fmt::Write for MultiplexedConsole<O1, O2> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        CharOutput::write_str(self, s).map_err(|_| core::fmt::Error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io::MockPortIo;
    use crate::serial::{SerialPort, COM1_BASE};
    use crate::vga::{MockVgaBuffer, VgaTextDriver};

    #[test]
    fn test_multiplexed_console() {
        let mock_io = MockPortIo::new();
        mock_io.set_read_value(COM1_BASE + 7, 0xAE); // scratch
        mock_io.set_read_value(COM1_BASE + 5, 0x20); // LSR empty

        let mut serial = SerialPort::with_io(COM1_BASE, mock_io);
        serial.init().unwrap();

        let mock_buf = MockVgaBuffer::new();
        let mut vga = VgaTextDriver::with_buffer(mock_buf);
        vga.init().unwrap();

        let mut console = MultiplexedConsole::new(serial, Some(vga));
        assert!(console.write_str("OS Boot\n").is_ok());

        // Check VGA output received the string
        let vga_ref = console.secondary().unwrap();
        assert_eq!(vga_ref.buffer().read(0, 0).ascii_character, b'O');
        assert_eq!(vga_ref.buffer().read(1, 0).ascii_character, b'S');
    }
}
