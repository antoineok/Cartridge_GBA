
/* Game Boy Advance linker script */

OUTPUT_FORMAT("elf32-littlearm", "elf32-bigarm", "elf32-littlearm")
OUTPUT_ARCH(arm)
ENTRY(_bootstrap)

MEMORY {
    rom   (rx)  : ORIGIN = 0x080000C0, LENGTH = 32M - 0xC0
    ewram (rw)  : ORIGIN = 0x02000000, LENGTH = 256K
    iwram (rw)  : ORIGIN = 0x03000000, LENGTH = 32K
}

SECTIONS {
    /* Bootstrap must always be first */
    .bootstrap : {
        KEEP(*(.text.bootstrap))
    } > rom

    /* Executable instructions */
    .text : {
        *(.text)
        *(.text.*)
    } > rom

    /* Read-only data */
    .rodata : {
        *(.rodata)
        *(.rodata.*)
    } > rom

    /* ARM exception index */
    .ARM.exidx : {
        *(.ARM.exidx*)
    } > rom

    /* Initialized global variables */
    .data : {
        . = ALIGN(4);
        __data_start = .;
        *(.data)
        *(.data.*)
        . = ALIGN(4);
        __data_end = .;
    } > ewram AT> rom

    __data_load_start = LOADADDR(.data);

    /* Zero-initialized global variables */
    .bss (NOLOAD) : {
        . = ALIGN(4);
        __bss_start = .;
        *(.bss)
        *(.bss.*)
        *(COMMON)
        . = ALIGN(4);
        __bss_end = .;
    } > ewram

    /* Stack top, reserved for the bootstrap */
    __stack_top = 0x03007F00;
}

ASSERT(SIZEOF(.bootstrap) > 0, "Missing GBA bootstrap")
