<!-- title: Protect a P-521 secret key in a Rust program: moves and wipes -->
<!-- description: What the Rust crate bitcoin2050-p521-schnorr wipes by itself, the copies that a move leaves behind, how to read a key in place, and what is known of its timing. -->
# Keep the secret key safe

## What the crate does

- The nonce comes from the key, the message and your 32 random bytes together. A weak generator does not give the key away.
- Each signature is verified before you get it.
- A `SecretKey` cannot be cloned, compared or printed. It is on the heap: moving it copies a pointer, and never the secret. It is wiped when it is dropped, and the stack and the registers that signing used are wiped too. A test searches them for the secret, at six levels of optimisation.
- There is no `unsafe` code, and no dependency that could hold some.

## What is left to you

- **The random bytes.** Take them from the system.
- **Moves, without the feature `alloc`.** There is then no heap: a key that moves leaves its bytes in the place that it leaves. `SecretKey::read_into` reads it where it will stay, and the modules have the same way for the secrets that they make, in the functions whose name ends with `_into`:

```rust
use bitcoin2050_p521_schnorr::{SecretKey, SecretKeyError};

fn read_in_place(bytes: &[u8]) -> Result<Box<Option<SecretKey>>, SecretKeyError> {
    let mut place = Box::new(None);
    SecretKey::read_into(&mut place, bytes)?;
    Ok(place)
}

fn main() -> Result<(), SecretKeyError> {
    // A key that anyone can guess: only for an example.
    let place = read_in_place(&[1; 66])?;
    assert!(place.is_some());
    Ok(())
}
```

- **Your own bytes**: the 66 that you read or drew. Overwrite them, with `wipe`.
- **What no library reaches**: the memory that the system writes to swap, a crash dump.
- **The key on the disk.** Encrypt it.

A wipe in Rust without `unsafe` code is the best effort of the compiler, not a guarantee of the language. The tests look at the memory to see that it happens.

## Time

Making a key and signing are written so that their time does not depend on the secret. This is a rule of the code. It is not proved. It was measured, 100,000 times for each operation, on 64-bit ARM and on x86-64, and no difference was found. The compiler and the processor have the last word: from the repository, `cargo test --release --test constant_time -- --ignored --nocapture` measures it on your machine. Verifying works on public data, and its time depends on it.

## Report a fault

A bad signature that is accepted, a secret that can be read from the time, the memory or the output: do not open an issue. Use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/p521-schnorr-rs).
