<!-- title: zstd compression in pure Rust: bitcoin2050-zstd -->
<!-- description: bitcoin2050-zstd compresses and opens zstd data in Rust, with no C library and no dependency: every level, streams, dictionaries, limits for hostile files. -->
# zstd

`bitcoin2050-zstd` makes data smaller, and opens it again fast. It is zstd written in Rust: it reads the files of the `zstd` program, and the program reads its files.

Use it when a C compiler is in the way: to build for another machine or for WebAssembly. Or because you open files sent by strangers, and want the compiler to check the code that reads them. If you already have the C library and nothing bothers you, keep it. [Beside the other zstd crates](compare.md) gives the speed of each one, level by level.

## Install

```sh
cargo add bitcoin2050-zstd
```

You need Rust 1.89 or later. It brings nothing else with it.

## What you can do

| Page | For |
| --- | --- |
| [Compress bytes in memory](bytes.md) | one call each way |
| [Compress files](files.md) | any size, in a small memory |
| [Compress a large file faster, or smaller](large-files.md) | several threads, what repeats far apart, and what changed since the last version |
| [Read the middle of a file](seekable.md) | a part of it, without opening the rest |
| [Choose a level](levels.md) | fast, or small |
| [Open data from a stranger](strangers.md) | say how much you accept |
| [Compress small messages](dictionaries.md) | teach it what they share |
| [Compress a connection](connections.md) | each message leaves at once |
| [Read what a frame says](frames.md) | its size, before you open it |
| [Take only what you use](features.md) | open only, or no standard library |
| [Beside the other zstd crates](compare.md) | speed, size, and what each one does |

## Limits

- It opens a file on one thread, as the C library does.
- It does not read the formats from before zstd 0.8.

## The rest

- [How it works](how-it-works.md): what a frame holds, and how it is tested.
- [Hostile and damaged data](safety.md): what is refused, and what is not seen.
- [Errors](errors.md): what each one means.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-zstd).
- The code is on [GitHub](https://github.com/bitcoin-2050/zstd), under the Apache License 2.0. Its `NOTICE` holds the notice of the authors of zstd: keep it with the code. Its README compares the speeds.
