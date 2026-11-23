//! Port-mapped I/O abstraction.
//!
//! Provides a testable interface for reading and writing to CPU I/O ports.

/// Low-level port I/O access trait.
pub trait PortIo {
    /// Read an 8-bit byte from the specified I/O port.
    ///
    /// # Safety
    /// Accessing arbitrary hardware ports can cause hardware damage or kernel faults.
    unsafe fn inb(&self, port: u16) -> u8;

    /// Write an 8-bit byte to the specified I/O port.
    ///
    /// # Safety
    /// Accessing arbitrary hardware ports can cause hardware damage or kernel faults.
    unsafe fn outb(&self, port: u16, value: u8);
}

/// Real x86_64 CPU hardware port I/O implementation using inline assembly.
#[derive(Debug, Default, Clone, Copy)]
pub struct NativePortIo;

impl PortIo for NativePortIo {
    #[inline]
    unsafe fn inb(&self, port: u16) -> u8 {
        #[cfg(all(target_arch = "x86_64", not(test)))]
        {
            let value: u8;
            core::arch::asm!(
                "in al, dx",
                out("al") value,
                in("dx") port,
                options(nomem, nostack, preserves_flags)
            );
            value
        }
        #[cfg(any(not(target_arch = "x86_64"), test))]
        {
            let _ = port;
            0
        }
    }

    #[inline]
    unsafe fn outb(&self, port: u16, value: u8) {
        #[cfg(all(target_arch = "x86_64", not(test)))]
        {
            core::arch::asm!(
                "out dx, al",
                in("dx") port,
                in("al") value,
                options(nomem, nostack, preserves_flags)
            );
        }
        #[cfg(any(not(target_arch = "x86_64"), test))]
        {
            let _ = (port, value);
        }
    }
}

/// In-memory mock port I/O for unit testing drivers without hardware.
#[cfg(test)]
pub struct MockPortIo {
    /// Storage for port values.
    ports: core::cell::RefCell<[u8; 65536]>,
    /// Log of all write operations: (port, value).
    writes: core::cell::RefCell<std::vec::Vec<(u16, u8)>>,
}

#[cfg(test)]
impl MockPortIo {
    /// Create a new mock port I/O instance initialized with zeroes.
    pub fn new() -> Self {
        Self {
            ports: core::cell::RefCell::new([0u8; 65536]),
            writes: core::cell::RefCell::new(std::vec::Vec::new()),
        }
    }

    /// Set the value that will be returned when reading from a specific port.
    pub fn set_read_value(&self, port: u16, value: u8) {
        self.ports.borrow_mut()[port as usize] = value;
    }

    /// Retrieve the recorded history of writes.
    pub fn get_writes(&self) -> std::vec::Vec<(u16, u8)> {
        self.writes.borrow().clone()
    }
}

#[cfg(test)]
impl PortIo for MockPortIo {
    unsafe fn inb(&self, port: u16) -> u8 {
        self.ports.borrow()[port as usize]
    }

    unsafe fn outb(&self, port: u16, value: u8) {
        self.ports.borrow_mut()[port as usize] = value;
        self.writes.borrow_mut().push((port, value));
    }
}
