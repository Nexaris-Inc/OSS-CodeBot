//! 16550 UART Serial Driver for CodeBot OS.
//!
//! Standard serial communication driver operating over PC-compatible COM ports.

use crate::io::{NativePortIo, PortIo};
use crate::traits::{CharInput, CharOutput, Driver, DriverError, DriverStatus, DriverType};

/// Standard COM port base I/O addresses.
pub const COM1_BASE: u16 = 0x3F8;
pub const COM2_BASE: u16 = 0x2F8;

/// Register offsets relative to COM port base address.
pub mod reg {
    pub const DATA: u16 = 0;
    pub const INTERRUPT_ENABLE: u16 = 1;
    pub const FIFO_CONTROL: u16 = 2;
    pub const LINE_CONTROL: u16 = 3;
    pub const MODEM_CONTROL: u16 = 4;
    pub const LINE_STATUS: u16 = 5;
    pub const MODEM_STATUS: u16 = 6;
    pub const SCRATCH: u16 = 7;
}

/// Bit flags for the Line Status Register (LSR).
pub mod lsr {
    /// Data Ready: indicates data has been received into receiver buffer.
    pub const DATA_READY: u8 = 0x01;
    /// Transmitter Empty: indicates transmit holding register is empty.
    pub const TRANSMITTER_EMPTY: u8 = 0x20;
}

/// 16550 UART Serial Port driver.
pub struct SerialPort<IO: PortIo = NativePortIo> {
    base_port: u16,
    io: IO,
    status: DriverStatus,
}

impl SerialPort<NativePortIo> {
    /// Create a new serial port instance on COM1 (0x3F8) with native port I/O.
    pub const fn new_com1() -> Self {
        Self {
            base_port: COM1_BASE,
            io: NativePortIo,
            status: DriverStatus::Uninitialized,
        }
    }

    /// Create a new serial port instance on COM2 (0x2F8) with native port I/O.
    pub const fn new_com2() -> Self {
        Self {
            base_port: COM2_BASE,
            io: NativePortIo,
            status: DriverStatus::Uninitialized,
        }
    }
}

impl<IO: PortIo> SerialPort<IO> {
    /// Create a serial port with a custom base address and custom PortIo implementation.
    pub const fn with_io(base_port: u16, io: IO) -> Self {
        Self {
            base_port,
            io,
            status: DriverStatus::Uninitialized,
        }
    }

    /// Read Line Status Register.
    #[inline]
    fn read_line_status(&self) -> u8 {
        unsafe { self.io.inb(self.base_port + reg::LINE_STATUS) }
    }

    /// Check if the transmitter is ready to accept a new byte.
    #[inline]
    pub fn is_transmit_empty(&self) -> bool {
        (self.read_line_status() & lsr::TRANSMITTER_EMPTY) != 0
    }

    /// Check if received data is available.
    #[inline]
    pub fn is_data_ready(&self) -> bool {
        (self.read_line_status() & lsr::DATA_READY) != 0
    }
}

impl<IO: PortIo> Driver for SerialPort<IO> {
    fn name(&self) -> &'static str {
        "16550 UART Serial Port"
    }

    fn driver_type(&self) -> DriverType {
        DriverType::Serial
    }

    fn init(&mut self) -> Result<(), DriverError> {
        unsafe {
            // Disable all interrupts
            self.io.outb(self.base_port + reg::INTERRUPT_ENABLE, 0x00);

            // Enable DLAB (Divisor Latch Access Bit) to configure baud rate
            self.io.outb(self.base_port + reg::LINE_CONTROL, 0x80);

            // Set baud rate to 115200 (divisor = 1, LSB=1, MSB=0)
            self.io.outb(self.base_port + reg::DATA, 0x01);
            self.io.outb(self.base_port + reg::INTERRUPT_ENABLE, 0x00);

            // Configure framing: 8 bits, no parity, one stop bit (8-N-1)
            // Clearing DLAB bit at the same time
            self.io.outb(self.base_port + reg::LINE_CONTROL, 0x03);

            // Enable and clear FIFO with 14-byte threshold
            self.io.outb(self.base_port + reg::FIFO_CONTROL, 0xC7);

            // Auxiliary output 2, RTS/DSR set (0x0B)
            self.io.outb(self.base_port + reg::MODEM_CONTROL, 0x0B);

            // Set scratch register to verify hardware presence
            self.io.outb(self.base_port + reg::SCRATCH, 0xAE);
            let scratch = self.io.inb(self.base_port + reg::SCRATCH);
            if scratch != 0xAE {
                self.status = DriverStatus::Error(DriverError::HardwareNotFound);
                return Err(DriverError::HardwareNotFound);
            }
        }

        self.status = DriverStatus::Ready;
        Ok(())
    }

    fn shutdown(&mut self) -> Result<(), DriverError> {
        if self.status == DriverStatus::Ready {
            unsafe {
                // Disable interrupts and clear modem control
                self.io.outb(self.base_port + reg::INTERRUPT_ENABLE, 0x00);
                self.io.outb(self.base_port + reg::MODEM_CONTROL, 0x00);
            }
            self.status = DriverStatus::Stopped;
        }
        Ok(())
    }

    fn status(&self) -> DriverStatus {
        self.status
    }
}

impl<IO: PortIo> CharOutput for SerialPort<IO> {
    fn write_byte(&mut self, byte: u8) -> Result<(), DriverError> {
        if self.status != DriverStatus::Ready {
            return Err(DriverError::InvalidState);
        }

        // Wait with bounded loop for transmitter buffer to be empty
        let mut timeout = 100_000;
        while !self.is_transmit_empty() {
            timeout -= 1;
            if timeout == 0 {
                return Err(DriverError::Timeout);
            }
        }

        unsafe {
            self.io.outb(self.base_port + reg::DATA, byte);
        }
        Ok(())
    }

    fn write_str(&mut self, s: &str) -> Result<(), DriverError> {
        for byte in s.bytes() {
            if byte == b'\n' {
                // Prepend carriage return for proper terminal formatting
                self.write_byte(b'\r')?;
            }
            self.write_byte(byte)?;
        }
        Ok(())
    }
}

impl<IO: PortIo> CharInput for SerialPort<IO> {
    fn read_byte(&mut self) -> Result<Option<u8>, DriverError> {
        if self.status != DriverStatus::Ready {
            return Err(DriverError::InvalidState);
        }

        if self.is_data_ready() {
            let byte = unsafe { self.io.inb(self.base_port + reg::DATA) };
            Ok(Some(byte))
        } else {
            Ok(None)
        }
    }
}

impl<IO: PortIo> core::fmt::Write for SerialPort<IO> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        CharOutput::write_str(self, s).map_err(|_| core::fmt::Error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io::MockPortIo;

    #[test]
    fn test_serial_init_and_write() {
        let mock_io = MockPortIo::new();
        let mut serial = SerialPort::with_io(COM1_BASE, mock_io);

        // Hardware scratch register loopback simulation
        serial.io.set_read_value(COM1_BASE + reg::SCRATCH, 0xAE);
        // Transmitter ready flag
        serial.io.set_read_value(COM1_BASE + reg::LINE_STATUS, lsr::TRANSMITTER_EMPTY);

        assert_eq!(serial.status(), DriverStatus::Uninitialized);
        assert!(serial.init().is_ok());
        assert_eq!(serial.status(), DriverStatus::Ready);

        assert!(serial.write_str("Hi\n").is_ok());

        let writes = serial.io.get_writes();
        // Check that 'H', 'i', '\r', '\n' were sent
        let data_writes: std::vec::Vec<u8> = writes
            .into_iter()
            .filter(|&(port, _)| port == COM1_BASE + reg::DATA)
            .map(|(_, val)| val)
            .collect();

        // Note: the first write to DATA was 0x01 (baud divisor low) during init
        assert_eq!(&data_writes[1..], &[b'H', b'i', b'\r', b'\n']);
    }

    #[test]
    fn test_serial_hardware_not_found() {
        let mock_io = MockPortIo::new();
        let mut serial = SerialPort::with_io(COM1_BASE, mock_io);

        // Scratch register does NOT return 0xAE
        serial.io.set_read_value(COM1_BASE + reg::SCRATCH, 0x00);

        let res = serial.init();
        assert_eq!(res, Err(DriverError::HardwareNotFound));
        assert_eq!(serial.status(), DriverStatus::Error(DriverError::HardwareNotFound));
    }
}
