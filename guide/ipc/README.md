<!-- title: Bitcoin mining IPC in Rust, for a pool or Stratum V2 -->
<!-- description: bitcoin2050-ipc asks a Bitcoin node for blocks to mine over its Unix socket, in Rust: templates, better blocks at once, solutions, and any RPC command. -->
# ipc

`bitcoin2050-ipc` talks to a Bitcoin node through its Unix socket. You get a block to mine without JSON, you are told at once when a better one exists, and you send back the one you found.

Use it when you write a pool, a solo miner, a Stratum V2 template provider, or any tool that must know at once that the chain moved. It can also play the node's side.

## Install

```sh
cargo add bitcoin2050-ipc
```

You need Rust 1.89 or later, on Linux or macOS: nodes do not offer this socket on Windows. It brings nothing else with it: no C++ library and no code generator.

The node must serve its mining interface on a local socket. The one of Bitcoin 2050 does with `bitcoin2050d -ipcbind=unix`: [here is where the socket is then](get-a-block.md#where-the-socket-is). Any other node with this interface will do; one built without it refuses the option.

## What you can do

| Page | For |
| --- | --- |
| [Get a block to mine](get-a-block.md) | connect, and see what the next block is worth |
| [Mine it and send it](mine-and-send.md) | your coinbase, the Merkle root, the solution |
| [Follow the chain](follow-the-chain.md) | be told when a better block exists |
| [Call an RPC command](call-rpc.md) | everything else a node can do |
| [Play the node's side](play-the-node.md) | serve the same interface, for a test for instance |

## Limits

- It connects to a socket of the same machine, not over the network.
- It knows the mining interface as nodes serve it at the end of 2026. An older or newer node may differ.
- It does not read Cap'n Proto schemas. To speak an interface of your own, you write its numbers by hand.
- It builds no block. To make templates without a node, take [`block-template`](../block-template/README.md).

## The rest

- [How it works](how-it-works.md): the messages, the threads, and who may open the socket.
- [Errors](errors.md): what each one means.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-ipc).
- The code is on [GitHub](https://github.com/bitcoin-2050/ipc), under the Apache License 2.0. Its README has the speeds.
