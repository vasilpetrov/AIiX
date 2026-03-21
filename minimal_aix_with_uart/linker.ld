ENTRY(_start)

SECTIONS
{
    . = 0x40080000;
    
    .text : {
        *(.text.boot)
        *(.text .text.*)
    }
    
    .rodata : {
        *(.rodata .rodata.*)
    }
    
    .data : {
        *(.data .data.*)
    }
    
    .bss : {
        __bss_start = .;
        *(COMMON)
        *(.bss .bss.*)
        __bss_end = .;
    }
    
    /DISCARD/ : {
        *(.comment)
        *(.note.*)
    }
}