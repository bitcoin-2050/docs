<!-- title: ZeroMQ in Rust without libzmq: bitcoin2050-zmtp -->
<!-- description: bitcoin2050-zmtp speaks the protocol of ZeroMQ in plain Rust: hear about each new Bitcoin block from your node, or publish messages of your own. -->
# zmtp

ZeroMQ is how many programs tell others that something just happened, and a Bitcoin node can use it to announce each new block. `bitcoin2050-zmtp` speaks its protocol, ZMTP 3.1, in plain Rust.

Use it to react to new blocks without asking the node every second, or when your own program has something to announce to ZeroMQ clients. You bring the connection, a `TcpStream` for instance, and it does the talking.

## Install

```sh
cargo add bitcoin2050-zmtp
```

You need Rust 1.89 or later. It brings nothing else with it: no libzmq, no C compiler, no runtime.

## What you can do

| Page | For |
| --- | --- |
| [Hear about each new block](hear-about-blocks.md) | from a node, and know when a message was lost |
| [Publish your own messages](publish.md) | to any ZeroMQ subscriber |

## Limits

- It opens no socket and starts no thread. It does not connect again after a cut, and keeps no queue of messages: libzmq does.
- It does not encrypt, and asks for no password: only the NULL mechanism of ZeroMQ is there, not PLAIN nor CURVE. Keep it on your own machine or network.
- It is made for publishing and subscribing. It can open a connection for the other kinds of sockets, but not follow their rules for you.

To mine, prefer [`ipc`](../ipc/README.md): it gives the new work, and not only the news.

## The rest

- [How it works](how-it-works.md): the frames, the versions, safety and the errors.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-zmtp).
- The code is on [GitHub](https://github.com/bitcoin-2050/zmtp), under the Apache License 2.0. Its README compares it with another library.
