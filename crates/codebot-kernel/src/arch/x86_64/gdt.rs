//! Global Descriptor Table (GDT) setup for x86_64 Long Mode.

#[repr(C, packed)]
pub struct GdtDescriptor {
    pub limit: u16,
    pub base: u64,
}

#[repr(C, align(8))]
pub struct Gdt {
    pub entries: [u64; 3],
}

impl Gdt {
    /// Standard 64-bit Flat Model GDT:
    /// - Entry 0: Null Descriptor
    /// - Entry 1: 64-bit Kernel Code Segment (0x0020980000000000)
    /// - Entry 2: 64-bit Kernel Data Segment (0x0000920000000000)
    pub const fn new_kernel_gdt() -> Self {
        Self {
            entries: [
                0x0000000000000000, // Null
                0x0020980000000000, // Code (Executable, Read/Write, 64-bit)
                0x0000920000000000, // Data (Read/Write)
            ],
        }
    }

    pub fn descriptor(&'static self) -> GdtDescriptor {
        GdtDescriptor {
            limit: (core::mem::size_of::<Self>() - 1) as u16,
            base: self as *const _ as u64,
        }
    }

    /// Load this GDT into the CPU using lgdt.
    ///
    /// # Safety
    /// Modifying GDT registers alters hardware segment selectors.
    pub unsafe fn load(&'static self) {
        let desc = self.descriptor();
        #[cfg(all(target_arch = "x86_64", not(test)))]
        {
            core::arch::asm!("lgdt [{}]", in(reg) &desc, options(readonly, nostack, preserves_flags));
        }
        #[cfg(any(not(target_arch = "x86_64"), test))]
        {
            let _ = desc;
        }
    }
}

pub static KERNEL_GDT: Gdt = Gdt::new_kernel_gdt();

pub fn init() {
    unsafe {
        KERNEL_GDT.load();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gdt_layout() {
        let gdt = Gdt::new_kernel_gdt();
        assert_eq!(gdt.entries[0], 0);
        assert_ne!(gdt.entries[1], 0);
        assert_ne!(gdt.entries[2], 0);
    }
}
