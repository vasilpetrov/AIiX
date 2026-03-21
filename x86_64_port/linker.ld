/* Linker script for x86_64 AIiX kernel */
OUTPUT_FORMAT(elf64-x86-64)
OUTPUT_ARCH(i386:x86-64)
ENTRY(uefi_start)

/* Memory layout */
KERNEL_VIRT_BASE = 0xFFFFFFFF80000000; /* Higher half kernel */
KERNEL_PHYS_BASE = 0x100000;           /* 1MB physical load address */

SECTIONS
{
    /* Start at 1MB physical address */
    . = KERNEL_PHYS_BASE;

    .multiboot_header : {
        *(.multiboot_header)
    }

    .text : ALIGN(4K) {
        *(.text .text.*)
    }

    .rodata : ALIGN(4K) {
        *(.rodata .rodata.*)
    }

    .data : ALIGN(4K) {
        *(.data .data.*)
    }

    .bss : ALIGN(4K) {
        *(COMMON)
        *(.bss .bss.*)
    }

    /* Discard unnecessary sections */
    /DISCARD/ : {
        *(.comment)
        *(.note.*)
        *(.eh_frame)
        *(.debug*)
    }
}