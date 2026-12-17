
# Day 4 — GBA Font System

CARGO  	= cargo
OBJCOPY  ?= arm-none-eabi-objcopy
SDK      ?= ../target/release/cartridge
FONT_SRC := assets/fonts/spleen-6x12.bdf
FONT_BIN := assets/fonts/spleen-6x12.bin

.PHONY: all FORCE
all: test.gba

$(FONT_BIN): $(FONT_SRC)
	$(SDK) conv $< -o $@ --first 32 --last 126 --fallback 31

# Assemble and link the ARM bootstrap.
target/armv4t-none-eabi/release/gba-test: $(FONT_BIN) FORCE
	$(CARGO) +nightly -Z build-std=core build --target armv4t-none-eabi --release

# Extract the raw executable.
test.bin: target/armv4t-none-eabi/release/gba-test
	$(OBJCOPY) -O binary $< $@

# Generate the GBA cartridge.
test.gba: test.bin
	$(SDK) hdr gen --binary $< --output $@ --name REDSCREEN




FORCE: