; x86_64 UEFI boot assembly for AIiX kernel
; 64-bit entry point for UEFI boot

bits 64

section .text
global uefi_start
extern kernel_main

; UEFI entry point
; Called by UEFI bootloader with:
;   rcx = ImageHandle
;   rdx = SystemTable
uefi_start:
    ; Save UEFI parameters
    mov [uefi_image_handle], rcx
    mov [uefi_system_table], rdx
    
    ; Set up stack
    mov rsp, stack_top
    
    ; Clear direction flag
    cld
    
    ; Call kernel main (pass UEFI parameters)
    mov rdi, [uefi_image_handle]   ; First arg: ImageHandle
    mov rsi, [uefi_system_table]   ; Second arg: SystemTable
    call kernel_main
    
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

; UEFI parameter storage
align 8
uefi_image_handle:
    dq 0
uefi_system_table:
    dq 0