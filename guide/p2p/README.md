<!-- title: Talk to Bitcoin nodes in Rust: bitcoin2050-p2p -->
<!-- description: bitcoin2050-p2p speaks the Bitcoin network protocol in Rust: handshake, headers, block download and encrypted connections (BIP324), without a node. -->
# p2p

Bitcoin nodes talk to each other directly: they say hello, announce blocks, ask for the ones they miss. `bitcoin2050-p2p` speaks that language, encrypted or not, so that your program can talk with them.

Use it when you want blocks without running a node: a wallet, a crawler that maps the network, a monitor that watches blocks arrive, a test that plays a misbehaving peer. You give it an address, or only the bytes if you handle connections yourself.

## Install

```sh
cargo add bitcoin2050-p2p bitcoin2050-primitives
```

You need Rust 1.89 or later, and a C compiler for libsecp256k1, which the encryption uses.

## What you can do

| Page | For |
| --- | --- |
| [Get the headers](get-the-headers.md) | say hello, then follow the chain |
| [Download blocks](download-blocks.md) | each compared with its header |
| [Watch blocks arrive](watch-blocks.md) | stay connected, and hear of each new one |
| [Find other nodes](find-nodes.md) | a map of the network, or a node to start from |
| [Handle the connections yourself](your-own-sockets.md) | `async`, or thousands of peers |
| [Play the other side](play-a-peer.md) | tests, and programs that accept connections |

## Limits

- It finds no peers for you. [`consensus`](../consensus/README.md) has the names to ask for each network.
- It relays no transactions, and does not decode the messages about them: you get their bytes.
- It checks the work of the headers, not the difficulty the network expects: do not take the chain of a single stranger for the truth. For the rest of the rules, take [`consensus`](../consensus/README.md), and [`validation`](../validation/README.md) for the blocks.

## The rest

- [How it works](how-it-works.md): the two transports, and the limits.
- [Peers you do not know](safety.md): what they can try, and what the encryption is worth.
- [Errors](errors.md): what each means, and whether to hang up.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-p2p).
- The code is on [GitHub](https://github.com/bitcoin-2050/p2p), under the Apache License 2.0. Its README has the speed, measured against other crates.
