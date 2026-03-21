; x86_64 boot assembly for AIiX kernel
; Multiboot2 compliant bootloader

bits 32
section .multiboot_header
align 8

header_start:
    ; Multiboot2 header
    dd 0xe85250d6                ; magic number (multiboot2)
    dd 0                         ; architecture 0 (protected mode i386)
    dd header_end - header_start ; header length
    
    ; checksum
    dd 0x100000000 - (0xe85250d6 + 0 + (header_end - header_start))
    
    ; required end tag
    dw 0    ; type
    dw 0    ; flags
    dd 8    ; size
header_end:

section .text
global start
extern kernel_main
extern _init
extern _fini

; Entry point
start:
    ; Save multiboot info
    mov [multiboot_info], ebx
    mov [multiboot_magic], eax
    
    ; Set up stack
    mov esp, stack_top
    
    ; Clear direction flag
    cld
    
    ; Call global constructors
    call _init
    
    ; Call kernel main
    call kernel_main
    
    ; Call global destructors
    call _fini
    
    ; Hang if kernel returns
    cli
.hang:
    hlt
    jmp .hang

section .bss
align 16
stack_bottom:
    resb 16384 ; 16KB stack
stack_top:

; Multiboot info storage
multiboot_info:
    dd 0
multiboot_magic:
    dd 0