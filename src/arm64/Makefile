CROSS ?= aarch64-linux-gnu-
AS    := $(CROSS)as
LD    := $(CROSS)ld
OUT   := build/hello_arm64

# Both tools must be present; otherwise say so and succeed without building.
HAVE_TOOLS := $(shell command -v $(AS) >/dev/null 2>&1 && command -v $(LD) >/dev/null 2>&1 && echo yes)

ifeq ($(HAVE_TOOLS),yes)
all: $(OUT)
else
all:
	@echo "arm64 example skipped: $(AS) and/or $(LD) not found (install binutils-aarch64-linux-gnu)"
endif

build:
	mkdir -p build

build/hello.o: hello.S | build
	$(AS) -o $@ $<

$(OUT): build/hello.o
	$(LD) -static -o $@ $<

run: all
	./run.sh

clean:
	rm -rf build

.PHONY: all run clean
