<!-- title: Is it safe to decompress zstd data from strangers in Rust? -->
<!-- description: What bitcoin2050-zstd does with damaged and hostile data: no panic, every access to memory checked, limits to set, changes unseen without a checksum. -->
# Hostile and damaged data

## What always holds

- Damaged data gives an error, or a wrong content if it has no checksum: not a panic, which the fuzzing programs look for. Nothing is read outside of the memory of the crate: the compiler checks every access. One line is `unsafe`, and the compiler is told to refuse any other. On x86-64, it asks for the functions made for processors with AVX2 and BMI2, after making sure that yours has them. Those functions are safe code too: no pointer, and no access that is not checked.
- A cut frame is an error, `Truncated`. So is a structure that the format forbids.
- What this crate compressed ends with a checksum, unless you left it out. Damage then gives an error, but for one chance in four billion: the checksum has 32 bits.
- No size is believed. What a frame announces is compared with your limits before any memory is taken for it.

## What you must ask for

| Without it | What happens |
| --- | --- |
| a limit on the output | a few bytes fill the memory or the disk |
| a limit on the window | each stream may hold 128 MiB |

One call, `decompress`, always takes a limit on the output. The readers and writers of `stream` have none until you [set it](strangers.md).

## What the checksum does not say

**Other programs may leave it out.** Then a damaged frame can open with no error, and give a wrong content. `FrameHeader::has_checksum` tells you: see [Read what a frame says](frames.md).

**A checksum is not a signature.** It sees accidents. Whoever changes the data on purpose writes the checksum that goes with it. If this matters, check a signature or a hash of the compressed bytes before you open them.

## A stream gives its bytes before the end

`stream::read::Decoder` gives what it has opened, then says that the rest is wrong. The checksum comes last of all. Until the reader has reached the end, what you have is unproven: keep it aside, as the example of [Compress files](files.md) does.

## The size tells something

If a secret and a text chosen by a stranger are compressed together, the size says how much they look alike:

```rust
use bitcoin2050_zstd::{EncoderOptions, compress};

/// What somebody who listens sees of a page: only its size.
fn size_seen(secret: &str, chosen_by_a_stranger: &str) -> usize {
    let page = format!("{secret}\nyou searched: {chosen_by_a_stranger}");
    compress(page.as_bytes(), &EncoderOptions::default()).len()
}

fn main() {
    let secret = "token=5f3a9c81e4";
    let right_guess = size_seen(secret, "token=5f3a9c81e4");
    let wrong_guess = size_seen(secret, "token=a81c2b70d9");
    assert!(right_guess < wrong_guess);
}
```

Encryption hides the content, not the size. So compress secrets apart, or not at all.

## Report a fault

A crash, a hang, or more memory than your limits allow is a vulnerability. Do not open an issue: use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/zstd).
