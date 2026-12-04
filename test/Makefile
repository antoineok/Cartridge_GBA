
# Day 3 — GBA red-screen bootstrap

CARGO  	= cargo
OBJCOPY  ?= arm-none-eabi-objcopy
SDK      ?= ../target/debug/cartridge

.PHONY: all FORCE
all: test.gba

# Assemble and link the ARM bootstrap.
target/armv4t-none-eabi/release/gba-test: FORCE
	$(CARGO) +nightly -Z build-std=core build --target armv4t-none-eabi --release

# Extract the raw executable.
test.bin: target/armv4t-none-eabi/release/gba-test
	$(OBJCOPY) -O binary $< $@

# Generate the GBA cartridge.
test.gba: test.bin
	$(SDK) hdr gen --binary $< --output $@ --name REDSCREEN




FORCE: