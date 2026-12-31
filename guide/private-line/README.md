<!-- title: Encrypted calls between two Rust programs: private-line -->
<!-- description: bitcoin2050-private-line joins two Rust programs with an encrypted call: a key file at each end, no certificate, made to resist quantum computers. -->
# private-line

`bitcoin2050-private-line` is an encrypted call between two programs of yours, over any network. Nobody else reads it, nobody changes it without being seen, and each end knows who is at the other. It is made to resist quantum computers.

Each end has a secret key in a file, and the public key of the other. There is no certificate to renew, no name to buy and no authority to ask. To keep somebody out, you remove their file.

Use it between the till of a shop and its warehouse, between a station and the server that collects its measures, between a machine and the program that gives it orders.

## When to take HTTPS or TLS

Both ends of a call have this crate, and the public key of each other. It does not talk with TLS.

| You have | Take |
| --- | --- |
| a site or a service that anybody visits, or a browser at one end | HTTPS |
| a program at the other end that is not yours, a database for example | what it speaks, TLS most often |
| a program in `async`, or thousands of calls that stay open | TLS: here, each call takes a thread |
| a contract that asks for TLS by its name | TLS |
| two programs of yours, on two computers | this crate |

[Beside TLS](speed.md) has the speeds of both.

## Install

```sh
cargo add bitcoin2050-private-line --features fast-signatures
```

You need Rust 1.89 or later, on Linux, macOS and Windows, and no C compiler.

A program signs once or twice a day. The feature `fast-signatures` makes that five to seven times as fast, with the instructions of the processor for SHA-256, or AVX2 on an x86-64 one that has none. It calls these instructions through `unsafe` code of [the crate of SHRINCS](../shrincs-rs/README.md), so you choose: without the feature, the same calls work, and each signature takes longer. This crate itself has no `unsafe` code.

## What you can do

| Page | For |
| --- | --- |
| [Make a first call](first-call.md) | a program with its two ends, that runs as it is |
| [Make the keys and keep them](keys.md) | the files, the check by telephone, a key that is lost |
| [Ask and answer](ask-and-answer.md) | a question, an order that must not be obeyed twice |
| [Choose how long to wait](how-long-to-wait.md) | a customer in front of a door, a long work, a slow line |
| [Choose who may call](who-may-call.md) | a folder, your database, and how many at once |
| [Call over a stream of your own](your-own-stream.md) | a Unix socket, a serial line, a tunnel |
| [When the line is cut or changed](cut-or-changed.md) | what each end learns |

## Limits

- A message has one mebibyte at most, and the word in front of it 255 bytes. Cut what is larger in pieces.
- Each call takes a thread. There is no version for `async`.
- The clocks of the two computers must agree within ten hours: keys last for a day.
- Whoever watches the line sees that there is a call, and how much is said. [The list is here](safety.md#seen-by-whoever-listens).

## The rest

- [Quantum computers](quantum-computers.md): what the secret of a call and the signatures rest on.
- [Beside TLS](speed.md): the speeds, and the command that measures them.
- [How it works](how-it-works.md): the three messages that open a call, and the sealed ones after them.
- [Keys, thieves and listeners](safety.md): who gets what.
- [Errors](errors.md): what each one means, and whether to call again.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-private-line).
- The code is on [GitHub](https://github.com/bitcoin-2050/private-line), under the Apache License 2.0.
