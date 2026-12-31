<!-- title: An encrypted call beside TLS 1.3 in Rust: speeds measured -->
<!-- description: How fast a call of private-line opens, asks and carries a gigabyte beside TLS 1.3 of OpenSSL and rustls, on ARM and x86-64, with the command that measures it. -->
# Beside TLS

On the ARM processor below, a call opens, asks and hears its answer 3.4× faster than TLS 1.3 with OpenSSL, and 1.3× faster than with rustls, when they sign with keys that resist quantum computers too. On the x86-64 one, it takes 1.6 ms, OpenSSL 4.7 ms and rustls 1.8 ms. A session of TLS that comes back opens faster than a call, and so does rustls with ordinary certificates, which do not resist.

## On a 64-bit ARM processor

| | **This crate** | OpenSSL | rustls | rustls, the session comes back |
| --- | ---: | ---: | ---: | ---: |
| Open a call, ask, hear the answer | 0.33 ms | 1.13 ms | 0.44 ms | **0.21 ms** |
| The same, from a program that has just started | **4.0 ms** | 6.3 ms | 25 ms | |
| 1 GiB in messages of 64 KiB | 3,570 MB/s | 2,790 MB/s | **4,010 MB/s** | 3,920 MB/s |
| 1 GiB in messages of 1 MiB | 4,180 MB/s | 2,980 MB/s | **4,360 MB/s** | 4,090 MB/s |
| 200 bytes there and back | 13.2 µs | 14.2 µs | **11.3 µs** | **11.3 µs** |

## On an x86-64 processor of 2013

It has instructions for AES, and none for SHA-256.

| | **This crate** | OpenSSL | rustls | rustls, the session comes back |
| --- | ---: | ---: | ---: | ---: |
| Open a call, ask, hear the answer | 1.6 ms | 4.7 ms | 1.8 ms | **0.82 ms** |
| The same, from a program that has just started | **6.9 ms** | 12.9 ms | 50 ms | |
| 1 GiB in messages of 64 KiB | 1,380 MB/s | 1,300 MB/s | **1,620 MB/s** | 1,530 MB/s |
| 1 GiB in messages of 1 MiB | 1,440 MB/s | 1,030 MB/s | 1,440 MB/s | **1,530 MB/s** |
| 200 bytes there and back | 28 µs | 31 µs | 28 µs | **26 µs** |

## What was measured

Each end proves who it is, then they talk, over TCP on one computer. TLS 1.3 has X25519MLKEM768, certificates of ML-DSA-65 on both sides and AES-256-GCM. The versions are OpenSSL 3.6.4 on the ARM processor and 3.5.5 on the x86-64 one, and rustls 0.23.48 over AWS-LC.

## Measure it again

You need OpenSSL 3.5 or later:

```sh,no_run
git clone https://github.com/bitcoin-2050/private-line
cd private-line/comparison
cargo run --release
```

Your program gets these times with two settings in its `Cargo.toml`:

```toml
[profile.release]
lto = "fat"
codegen-units = 1
```

## Where the time goes

- **The signatures are not in the first line.** Each end of a call makes one once or twice a day: a tenth of a second with the feature `fast-signatures`, that uses the instructions of the processor, and five to seven times as long without it. In TLS, each end signs at each connection, and that is in its time.
- **The first call of the day between two programs** also checks these two signatures: a tenth of a millisecond, or nearly one on a processor without instructions for SHA-256. Each end remembers what it has checked. TLS checks them at each connection.

## Where TLS is ahead

- **A session that comes back.** TLS makes one exchange of keys then, and no signature: whoever holds its ticket is believed. A call makes three exchanges, because each end proves again that it has the keys that its owner signed for the day.
- **Ordinary certificates**, with X25519 alone and Ed25519, which a quantum computer would forge: rustls opens, asks and hears its answer in 0.20 ms on the ARM processor, a little more than half the time of a call.
- **Long messages with rustls.** AWS-LC has its ciphers in assembly, and this crate has them in Rust.
- **200 bytes there and back.** The same, and each message changes the mode of the line, so that somebody who takes nothing never holds the one who speaks.
- **A processor without instructions for AES** takes ChaCha20-Poly1305. There, OpenSSL carries 1.5× as many bytes a second as this crate, and rustls 1.7×: their ChaCha20 is in assembly too.

## Far away

What counts then is how many times the line is crossed. `call` waits until the other end has said that we are let in, then the question leaves: one trip there and back more than TLS. `call_and_say` sends the question with the call, and the answer comes as soon as with TLS. [Ask and answer](ask-and-answer.md) says what to look at when such a call fails.
