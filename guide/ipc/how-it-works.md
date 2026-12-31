<!-- title: How the Bitcoin mining IPC works: Cap'n Proto over a socket -->
<!-- description: What travels on the Unix socket between a miner and a Bitcoin node: Cap'n Proto messages, objects, threads that wait, the limits, and who may open the socket. -->
# How it works

## Objects, not commands

The messages are those of [Cap'n Proto](https://capnproto.org). The client holds references to objects that live in the node: first the node itself, then its mining interface, then a template. Each call goes to one of them. When you drop the last reference, the node frees the object.

The transactions of a template stay in the node. You ask for what you need: a header of 80 bytes and a few hashes, not megabytes of text.

## Threads

A client asks the node for a thread, and names it in each call. The calls on one thread run one after the other, those on two threads side by side. So a call can wait for the next block in the node while another asks for the fees. `NodeConnection` makes the first thread for you.

When you play the node, a call that takes long would hold the others back in the same way. Declare its method with `execution: Execution::OnItsOwnThread`, and it runs beside them.

On your side, one thread reads the answers, and hands each one to the call that waits for it. Several threads of your program may share a connection.

## How it is tested

- Against `capnp` and `capnp-rpc`, the Rust libraries of Cap'n Proto: each reads what the other writes, and each calls the server of the other.
- With clients that never read, that leave while a call waits, or that pile up calls behind a slow one: no thread is left behind.
- With a fuzzing program that gives arbitrary bytes to the reader of messages.

## Safety

**Whoever can open the socket controls the node.** There is no password: the [RPC commands](call-rpc.md) are all there, those of the wallet too if the node has one. What protects the socket is its directory. Leave it where only the user of the node can enter.

What the other side sends is not trusted: sizes are checked before memory is taken. A message holds 64 MiB at most, and nests 64 levels at most. These are the limits of Cap'n Proto itself, on both sides. A larger message is refused where it is made, with `MessageTooLargeToWrite`, and the connection goes on: cut a long answer in pieces. A method of yours that panics is an exception for its caller, and nothing for the others, unless you build with `panic = "abort"`: the whole program ends then.

A node that lies can still make you work for nothing: this crate does not check that a template is a good one.

To report a fault, use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/ipc).
