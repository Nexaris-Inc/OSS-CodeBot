ENTRY(_start)

SECTIONS {
    . = 1M;

    .boot :
    {
        /* Ensure multiboot header is at the very beginning of the binary */
        KEEP(*(.multiboot_header))
    }

    .text :
    {
        *(.text .text.*)
    }

    .rodata :
    {
        *(.rodata .rodata.*)
    }

    .data :
    {
        *(.data .data.*)
    }

    .bss :
    {
        *(.bss .bss.*)
    }
}
