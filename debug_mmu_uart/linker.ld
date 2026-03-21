ENTRY(_start)

SECTIONS
{
    . = 0x40080000;
    
    .text : {
        *(.text .text.*)
    }
    
    .exception_vectors : {
        *(.exception_vectors)
    }
    
    .rodata : {
        *(.rodata .rodata.*)
    }
    
    .data : {
        *(.data .data.*)
    }
    
    .bss : {
        *(COMMON)
        *(.bss .bss.*)
    }
    
    /DISCARD/ : {
        *(.comment)
        *(.note.*)
    }
}