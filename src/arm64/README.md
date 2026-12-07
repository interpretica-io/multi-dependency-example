# arm64 assembly example

`hello.S` writes `Hello from arm64` to stdout and exits, using raw Linux
system calls (write = 64, exit = 93; no libc).

Needs `aarch64-linux-gnu-as` and `aarch64-linux-gnu-ld`
(`binutils-aarch64-linux-gnu`), and `qemu-aarch64` (`qemu-user`) to run.
Without them the build and run steps print a skip message and exit 0.

    make -C src/arm64                # builds build/hello_arm64
    src/arm64/run.sh                 # runs it under qemu-aarch64
    ./scripts/run.sh arm64           # same, via the project run script
