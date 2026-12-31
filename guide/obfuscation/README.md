<!-- title: Read Bitcoin xor.dat in Rust: bitcoin2050-obfuscation -->
<!-- description: bitcoin2050-obfuscation removes the mask (xor.dat) that Bitcoin nodes put on their files since version 28.0, in Rust, and masks your own files in the same way. -->
# obfuscation

Bitcoin nodes installed since version 28.0 mask the files they write with a random key, unless told not to: a block may hold the signature of a virus, and an antivirus may then remove the file. `bitcoin2050-obfuscation` does the same masking, and removes it.

Anyone can put the signature of a virus in a Bitcoin transaction. It ends up in the block files of every node. Masked, the signature is not there to be found, and a stranger who does not know your key cannot put it there on purpose. Use this crate when you read the files of a Bitcoin node yourself, or when your own program writes to disk bytes that strangers chose.

## Install

```sh
cargo add bitcoin2050-obfuscation
```

You need Rust 1.89 or later, on Linux, macOS and Windows.

## What you can do

| Page | For |
| --- | --- |
| [Read a masked file](read-a-masked-file.md) | the files of a node, whole or in part |
| [Mask your own files](mask-your-files.md) | a key drawn once, and kept |

To go through the blocks of a node, take [`block-files`](../block-files/README.md): it finds them, puts them in order, and removes the mask.

## Limits

It hides nothing: the key is beside the files, and whoever reads the disk reads both. To keep something secret, encrypt it.

## The rest

- [How it works](how-it-works.md): the mask, its limits, and the errors.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-obfuscation).
- The code is on [GitHub](https://github.com/bitcoin-2050/obfuscation), under the Apache License 2.0. Its README has the speed.
