ENTRY(_start)

SECTIONS
{
    . = 0xFFFF800000000000;
    
    kernel_virtual_start = .;
    kernel_physical_start = . - 0xFFFF800000000000;
    
    .text ALIGN(4K) : AT(ADDR(.text) - 0xFFFF800000000000)
    {
        *(.text.boot)
        *(.text .text.*)
    }
    
    .rodata ALIGN(4K) : AT(ADDR(.rodata) - 0xFFFF800000000000)
    {
        *(.rodata .rodata.*)
    }
    
    .data ALIGN(4K) : AT(ADDR(.data) - 0xFFFF800000000000)
    {
        *(.data .data.*)
    }
    
    .bss ALIGN(4K) : AT(ADDR(.bss) - 0xFFFF800000000000)
    {
        *(COMMON)
        *(.bss .bss.*)
    }
    
    kernel_virtual_end = .;
    kernel_physical_end = . - 0xFFFF800000000000;
    
    /DISCARD/ :
    {
        *(.comment)
        *(.note.*)
    }
}