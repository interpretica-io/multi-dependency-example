CROSS ?= riscv64-linux-gnu-
AS    := $(CROSS)as
LD    := $(CROSS)ld
OUT   := build/hello_riscv64

all: $(OUT)

build:
	mkdir -p build

build/hello.o: hello.S | build
	$(AS) -o $@ $<

$(OUT): build/hello.o
	$(LD) -static -o $@ $<

run: $(OUT)
	qemu-riscv64 $(OUT)

clean:
	rm -rf build

.PHONY: all run clean
