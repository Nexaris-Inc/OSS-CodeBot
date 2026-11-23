//! Interrupt Descriptor Table (IDT) for x86_64 CPU exception handling.

#[repr(C, packed)]
pub struct IdtDescriptor {
    pub limit: u16,
    pub base: u64,
}

#[derive(Clone, Copy, Default)]
#[repr(C, packed)]
pub struct IdtEntry {
    pub offset_low: u16,
    pub selector: u16,
    pub ist: u8,
    pub type_attr: u8,
    pub offset_mid: u16,
    pub offset_high: u32,
    pub zero: u32,
}

impl IdtEntry {
    pub const fn empty() -> Self {
        Self {
            offset_low: 0,
            selector: 0,
            ist: 0,
            type_attr: 0,
            offset_mid: 0,
            offset_high: 0,
            zero: 0,
        }
    }

    pub fn set_handler(&mut self, handler: usize, cs: u16) {
        self.offset_low = handler as u16;
        self.selector = cs;
        self.ist = 0;
        self.type_attr = 0x8E; // Present, Ring 0, 64-bit Interrupt Gate
        self.offset_mid = (handler >> 16) as u16;
        self.offset_high = (handler >> 32) as u32;
        self.zero = 0;
    }
}

pub const IDT_ENTRIES: usize = 256;

#[repr(C, align(16))]
pub struct Idt {
    pub entries: [IdtEntry; IDT_ENTRIES],
}

impl Idt {
    pub const fn new() -> Self {
        Self {
            entries: [IdtEntry::empty(); IDT_ENTRIES],
        }
    }

    pub fn descriptor(&'static self) -> IdtDescriptor {
        IdtDescriptor {
            limit: (core::mem::size_of::<Self>() - 1) as u16,
            base: self as *const _ as u64,
        }
    }

    pub unsafe fn load(&'static self) {
        let desc = self.descriptor();
        #[cfg(all(target_arch = "x86_64", not(test)))]
        {
            core::arch::asm!("lidt [{}]", in(reg) &desc, options(readonly, nostack, preserves_flags));
        }
        #[cfg(any(not(target_arch = "x86_64"), test))]
        {
            let _ = desc;
        }
    }
}

pub static mut KERNEL_IDT: Idt = Idt::new();

pub fn init() {
    unsafe {
        KERNEL_IDT.load();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_idt_creation() {
        let idt = Idt::new();
        assert_eq!(idt.entries.len(), 256);
    }
}
