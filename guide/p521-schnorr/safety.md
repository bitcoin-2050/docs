<!-- title: Keep a P-521 secret key safe in C: random, wipe, timing -->
<!-- description: What bitcoin2050-p521-schnorr does for the secret key, wiping and signature checks, and what is left to a C program: randomness, copies, swap, time. -->
# Keep the secret key safe

## What the library does

- The nonce comes from the key, the message and your 32 random bytes together. A weak generator does not give the key away.
- Each signature is verified before you get it.
- What it copied of the secret is overwritten before each function returns, and so is the stack it used. With GCC and Clang, on x86-64 and on 64-bit ARM, the registers of the processor are zeroed too. With the compiler of Microsoft and on other processors they are not: the last values stay there until the program puts others in their place. Each of these wipes was taken out in turn, and a test failed each time.
- It allocates nothing, writes no file, and keeps nothing of yours in a global variable.

## What is left to you

- **The random bytes.** Take them from the system, never from `rand()` nor from a clock.
- **Your copies.** The 66 bytes that you read or drew are yours to overwrite, with `p521_schnorr_wipe`. `p521_schnorr_secret_key_clear` clears a key once it was read.
- **What no library reaches**: the memory that the system writes to swap, a crash dump.
- **The key on the disk.** Encrypt it.
- **What you sign.** Show it to its owner first.

## Time

Making a key and signing are written so that their time does not depend on the secret. This is a rule of the code. It is not proved. It was measured, 100,000 times for each operation, on 64-bit ARM and on x86-64, and no difference was found. The compiler and the processor have the last word: `benchmarks/constant_time` measures it on your machine. Verifying works on public data, and its time depends on it.

## Threads

Calls on different buffers can run at the same time in different threads. Nothing is shared.

Making a key and signing take 42 KB of stack. Give 64 KB to a thread that signs, and 128 KB on Windows or on Linux for 64-bit ARM: with too little, the system stops the program without a word.

## Report a fault

A bad signature that is accepted, a secret that can be read from the time, the memory or the output, a read outside of a buffer: do not open an issue. Use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/p521-schnorr).
