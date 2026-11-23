//! VGA Text Mode (80x25) Display Driver for CodeBot OS.
//!
//! Controls the standard PC VGA text buffer at physical address 0xb8000.

use crate::traits::{CharOutput, Driver, DriverError, DriverStatus, DriverType};

/// Standard VGA text mode dimensions.
pub const VGA_WIDTH: usize = 80;
pub const VGA_HEIGHT: usize = 25;
pub const VGA_BUFFER_PHYSICAL_ADDR: usize = 0xb8000;

/// 16-color VGA palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Color {
    Black = 0,
    Blue = 1,
    Green = 2,
    Cyan = 3,
    Red = 4,
    Magenta = 5,
    Brown = 6,
    LightGray = 7,
    DarkGray = 8,
    LightBlue = 9,
    LightGreen = 10,
    LightCyan = 11,
    LightRed = 12,
    Pink = 13,
    Yellow = 14,
    White = 15,
}

/// Color attribute combining foreground and background.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct ColorCode(pub u8);

impl ColorCode {
    pub const fn new(foreground: Color, background: Color) -> Self {
        ColorCode((background as u8) << 4 | (foreground as u8))
    }
}

/// A single character cell on the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ScreenChar {
    pub ascii_character: u8,
    pub color_code: ColorCode,
}

/// Abstraction over the underlying screen memory buffer (real memory or simulated array).
pub trait VgaBuffer {
    /// Read a character cell at (col, row).
    fn read(&self, col: usize, row: usize) -> ScreenChar;
    /// Write a character cell at (col, row).
    fn write(&mut self, col: usize, row: usize, char: ScreenChar);
}

/// Direct hardware memory buffer accessing 0xb8000.
pub struct HardwareVgaBuffer {
    buffer_ptr: *mut ScreenChar,
}

impl HardwareVgaBuffer {
    /// Create a buffer pointing to the standard VGA text buffer.
    pub const unsafe fn new() -> Self {
        Self {
            buffer_ptr: VGA_BUFFER_PHYSICAL_ADDR as *mut ScreenChar,
        }
    }
}

impl VgaBuffer for HardwareVgaBuffer {
    fn read(&self, col: usize, row: usize) -> ScreenChar {
        if col < VGA_WIDTH && row < VGA_HEIGHT {
            unsafe { core::ptr::read_volatile(self.buffer_ptr.add(row * VGA_WIDTH + col)) }
        } else {
            ScreenChar {
                ascii_character: b' ',
                color_code: ColorCode::new(Color::White, Color::Black),
            }
        }
    }

    fn write(&mut self, col: usize, row: usize, char: ScreenChar) {
        if col < VGA_WIDTH && row < VGA_HEIGHT {
            unsafe {
                core::ptr::write_volatile(self.buffer_ptr.add(row * VGA_WIDTH + col), char);
            }
        }
    }
}

/// Simulated memory buffer for host testing.
#[derive(Clone)]
pub struct MockVgaBuffer {
    pub cells: [[ScreenChar; VGA_WIDTH]; VGA_HEIGHT],
}

impl MockVgaBuffer {
    pub fn new() -> Self {
        let blank = ScreenChar {
            ascii_character: b' ',
            color_code: ColorCode::new(Color::White, Color::Black),
        };
        Self {
            cells: [[blank; VGA_WIDTH]; VGA_HEIGHT],
        }
    }
}

impl Default for MockVgaBuffer {
    fn default() -> Self {
        Self::new()
    }
}

impl VgaBuffer for MockVgaBuffer {
    fn read(&self, col: usize, row: usize) -> ScreenChar {
        if col < VGA_WIDTH && row < VGA_HEIGHT {
            self.cells[row][col]
        } else {
            ScreenChar {
                ascii_character: b' ',
                color_code: ColorCode::new(Color::White, Color::Black),
            }
        }
    }

    fn write(&mut self, col: usize, row: usize, char: ScreenChar) {
        if col < VGA_WIDTH && row < VGA_HEIGHT {
            self.cells[row][col] = char;
        }
    }
}

/// VGA Text Buffer driver managing cursor, scrolling, and colors.
pub struct VgaTextDriver<B: VgaBuffer> {
    buffer: B,
    column_position: usize,
    row_position: usize,
    color_code: ColorCode,
    status: DriverStatus,
}

impl VgaTextDriver<HardwareVgaBuffer> {
    /// Create a new VGA text driver accessing real hardware memory.
    ///
    /// # Safety
    /// Calling this requires that physical address 0xb8000 is mapped and writable.
    pub const unsafe fn new_hardware() -> Self {
        Self {
            buffer: HardwareVgaBuffer::new(),
            column_position: 0,
            row_position: 0,
            color_code: ColorCode::new(Color::White, Color::Black),
            status: DriverStatus::Uninitialized,
        }
    }
}

impl<B: VgaBuffer> VgaTextDriver<B> {
    /// Create a VGA driver with custom buffer implementation (useful for tests).
    pub fn with_buffer(buffer: B) -> Self {
        Self {
            buffer,
            column_position: 0,
            row_position: 0,
            color_code: ColorCode::new(Color::White, Color::Black),
            status: DriverStatus::Uninitialized,
        }
    }

    /// Set current drawing color.
    pub fn set_color(&mut self, foreground: Color, background: Color) {
        self.color_code = ColorCode::new(foreground, background);
    }

    /// Get a reference to the underlying buffer.
    pub fn buffer(&self) -> &B {
        &self.buffer
    }

    /// Clear the entire screen with the current background color.
    pub fn clear_screen(&mut self) {
        let blank = ScreenChar {
            ascii_character: b' ',
            color_code: self.color_code,
        };
        for row in 0..VGA_HEIGHT {
            for col in 0..VGA_WIDTH {
                self.buffer.write(col, row, blank);
            }
        }
        self.column_position = 0;
        self.row_position = 0;
    }

    /// Advance to the next line, scrolling screen content up if at bottom.
    pub fn new_line(&mut self) {
        if self.row_position < VGA_HEIGHT - 1 {
            self.row_position += 1;
        } else {
            // Scroll existing lines up by 1
            for row in 1..VGA_HEIGHT {
                for col in 0..VGA_WIDTH {
                    let cell = self.buffer.read(col, row);
                    self.buffer.write(col, row - 1, cell);
                }
            }
            // Clear the bottom line
            let blank = ScreenChar {
                ascii_character: b' ',
                color_code: self.color_code,
            };
            for col in 0..VGA_WIDTH {
                self.buffer.write(col, VGA_HEIGHT - 1, blank);
            }
        }
        self.column_position = 0;
    }
}

impl<B: VgaBuffer> Driver for VgaTextDriver<B> {
    fn name(&self) -> &'static str {
        "VGA 80x25 Text Display"
    }

    fn driver_type(&self) -> DriverType {
        DriverType::Display
    }

    fn init(&mut self) -> Result<(), DriverError> {
        self.clear_screen();
        self.status = DriverStatus::Ready;
        Ok(())
    }

    fn shutdown(&mut self) -> Result<(), DriverError> {
        if self.status == DriverStatus::Ready {
            self.clear_screen();
            self.status = DriverStatus::Stopped;
        }
        Ok(())
    }

    fn status(&self) -> DriverStatus {
        self.status
    }
}

impl<B: VgaBuffer> CharOutput for VgaTextDriver<B> {
    fn write_byte(&mut self, byte: u8) -> Result<(), DriverError> {
        if self.status != DriverStatus::Ready {
            return Err(DriverError::InvalidState);
        }

        match byte {
            b'\n' => self.new_line(),
            b'\r' => self.column_position = 0,
            byte => {
                if self.column_position >= VGA_WIDTH {
                    self.new_line();
                }
                let cell = ScreenChar {
                    ascii_character: byte,
                    color_code: self.color_code,
                };
                self.buffer.write(self.column_position, self.row_position, cell);
                self.column_position += 1;
            }
        }
        Ok(())
    }
}

impl<B: VgaBuffer> core::fmt::Write for VgaTextDriver<B> {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        CharOutput::write_str(self, s).map_err(|_| core::fmt::Error)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vga_init_and_print() {
        let mock_buf = MockVgaBuffer::new();
        let mut vga = VgaTextDriver::with_buffer(mock_buf);

        assert!(vga.init().is_ok());
        assert_eq!(vga.status(), DriverStatus::Ready);

        assert!(vga.write_str("CodeBot OS\nLine 2").is_ok());

        // Check line 0
        let expected = b"CodeBot OS";
        for (i, &b) in expected.iter().enumerate() {
            assert_eq!(vga.buffer().read(i, 0).ascii_character, b);
        }

        // Check line 1
        let expected2 = b"Line 2";
        for (i, &b) in expected2.iter().enumerate() {
            assert_eq!(vga.buffer().read(i, 1).ascii_character, b);
        }
    }

    #[test]
    fn test_vga_scrolling() {
        let mock_buf = MockVgaBuffer::new();
        let mut vga = VgaTextDriver::with_buffer(mock_buf);
        vga.init().unwrap();

        // Write 30 lines (exceeds 25 rows)
        for i in 0..30 {
            let ch = b'A' + (i % 26) as u8;
            vga.write_byte(ch).unwrap();
            vga.write_byte(b'\n').unwrap();
        }

        // The screen should have scrolled, so the bottom-most printed character
        // row 24 is line 29: b'A' + 3 = 'D'
        let last_char = vga.buffer().read(0, 23).ascii_character;
        assert_eq!(last_char, b'A' + (28 % 26) as u8);
    }
}
