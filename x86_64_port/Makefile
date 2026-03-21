# Makefile for AIiX x86_64 kernel

# Tools
NASM = nasm
CARGO = cargo +nightly
LD = ld
GRUB_MKRESCUE = grub-mkrescue
QEMU = qemu-system-x86_64

# Flags
NASMFLAGS = -f elf64
CARGOFLAGS = --target x86_64-unknown-none --release
LDFLAGS = -n -T linker.ld -o
QEMUFLAGS = -cdrom aix-x86_64.iso -serial stdio -vga std

# Files
ASM_SRC = src/arch/x86_64/multiboot2_boot.asm
ASM_OBJ = target/x86_64-unknown-none/release/multiboot2_boot.o
KERNEL_LIB = target/x86_64-unknown-none/release/libkernel.a
KERNEL_BIN = target/x86_64-unknown-none/release/kernel.bin
ISO = aix-x86_64.iso

# Build everything
all: $(ISO)

# Build kernel library
$(KERNEL_LIB):
	$(CARGO) build $(CARGOFLAGS)

# Assemble boot code
$(ASM_OBJ): $(ASM_SRC)
	$(NASM) $(NASMFLAGS) $< -o $@

# Link kernel binary
$(KERNEL_BIN): $(KERNEL_LIB) $(ASM_OBJ) linker.ld
	cd target/x86_64-unknown-none/release && cp ../../../linker.ld . && ar x libkernel.a
	cd target/x86_64-unknown-none/release && $(LD) $(LDFLAGS) kernel.bin multiboot2_boot.o kernel-*.o compiler_builtins-*.o

# Create ISO image
$(ISO): $(KERNEL_BIN)
	mkdir -p iso/boot/grub
	cp $(KERNEL_BIN) iso/boot/
	echo 'menuentry "AIiX x86_64 Kernel" {' > iso/boot/grub/grub.cfg
	echo '    multiboot2 /boot/kernel.bin' >> iso/boot/grub/grub.cfg
	echo '    boot' >> iso/boot/grub/grub.cfg
	echo '}' >> iso/boot/grub/grub.cfg
	$(GRUB_MKRESCUE) -o $(ISO) iso/

# Run in QEMU
run: $(ISO)
	$(QEMU) $(QEMUFLAGS)

# Clean build artifacts
clean:
	$(CARGO) clean
	rm -rf iso $(ISO) target/x86_64-unknown-none/release/*.o
	rm -f target/x86_64-unknown-none/release/kernel.bin

.PHONY: all run clean