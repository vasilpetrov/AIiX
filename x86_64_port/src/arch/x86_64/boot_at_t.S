/* x86_64 boot assembly for AIiX kernel - AT&T syntax */
/* Multiboot2 compliant bootloader */

.section .multiboot_header
.align 8

header_start:
    /* Multiboot2 header */
    .long 0xe85250d6                /* magic number (multiboot2) */
    .long 0                         /* architecture 0 (protected mode i386) */
    .long header_end - header_start /* header length */
    
    /* checksum */
    .long 0x100000000 - (0xe85250d6 + 0 + (header_end - header_start))
    
    /* required end tag */
    .word 0    /* type */
    .word 0    /* flags */
    .long 8    /* size */
header_end:

.section .text
.global start
.extern kernel_main
.extern _init
.extern _fini

/* Entry point */
start:
    /* Save multiboot info */
    movl %ebx, multiboot_info
    movl %eax, multiboot_magic
    
    /* Set up stack */
    movl $stack_top, %esp
    
    /* Clear direction flag */
    cld
    
    /* Call global constructors */
    call _init
    
    /* Call kernel main */
    call kernel_main
    
    /* Call global destructors */
    call _fini
    
    /* Hang if kernel returns */
    cli
.hang:
    hlt
    jmp .hang

.section .bss
.align 16
stack_bottom:
    .skip 16384 /* 16KB stack */
stack_top:

/* Multiboot info storage */
multiboot_info:
    .long 0
multiboot_magic:
    .long 0