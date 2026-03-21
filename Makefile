CARGO = cargo
RUST_TARGET = aarch64-unknown-none
QEMU = qemu-system-aarch64
QEMU_ARGS = -machine virt -cpu cortex-a57 -nographic -serial mon:stdio -m 512M
PYTHON = python3

.PHONY: all build userspace disk run clean test

all: build userspace disk

build:
	$(CARGO) build --target $(RUST_TARGET) --release

userspace:
	cd userspace/init && $(CARGO) build --target $(RUST_TARGET) --release
	cd userspace/shell && $(CARGO) build --target $(RUST_TARGET) --release
	cd drivers/uart-driver && $(CARGO) build --target $(RUST_TARGET) --release
	cd drivers/virtio-net-driver && $(CARGO) build --target $(RUST_TARGET) --release
	cd drivers/virtio-blk-driver && $(CARGO) build --target $(RUST_TARGET) --release

disk: build userspace
	$(PYTHON) tools/mkbootimg.py \
		target/$(RUST_TARGET)/release/kernel \
		userspace/init/target/$(RUST_TARGET)/release/init \
		userspace/shell/target/$(RUST_TARGET)/release/shell \
		drivers/uart-driver/target/$(RUST_TARGET)/release/uart-driver \
		drivers/virtio-net-driver/target/$(RUST_TARGET)/release/virtio-net-driver \
		drivers/virtio-blk-driver/target/$(RUST_TARGET)/release/virtio-blk-driver \
		aiix.img \
		64

run: disk
	$(QEMU) $(QEMU_ARGS) -drive file=aiix.img,format=raw,if=none,id=drive0 \
		-device virtio-blk-device,drive=drive0

debug: build
	$(QEMU) $(QEMU_ARGS) -kernel target/$(RUST_TARGET)/release/kernel -s -S

clean:
	$(CARGO) clean
	rm -f aiix.img

test: disk
	$(PYTHON) tools/run-tests.py aiix.img

network-test: disk
	$(PYTHON) tools/test_network.py

check:
	$(CARGO) check --target $(RUST_TARGET)