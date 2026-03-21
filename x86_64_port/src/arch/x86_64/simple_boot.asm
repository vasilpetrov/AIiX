; Simple x86_64 boot assembly for testing
; BIOS boot with minimal setup

bits 16
org 0x7C00

start:
    ; Set up segment registers
    cli
    xor ax, ax
    mov ds, ax
    mov es, ax
    mov ss, ax
    mov sp, 0x7C00
    sti
    
    ; Print message
    mov si, msg
    call print_string
    
    ; Hang
    cli
.hang:
    hlt
    jmp .hang

print_string:
    lodsb
    or al, al
    jz .done
    mov ah, 0x0E
    mov bh, 0
    int 0x10
    jmp print_string
.done:
    ret

msg: db "Bootloader test", 0

; Boot signature
times 510-($-$$) db 0
dw 0xAA55