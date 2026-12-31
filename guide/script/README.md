<!-- title: Verify Bitcoin scripts in Rust: bitcoin2050-script -->
<!-- description: bitcoin2050-script judges whether a Bitcoin input may spend a coin, in Rust: P2PK, P2PKH, P2SH, segwit, taproot and tapscript, as the network does. -->
# script

May this input spend that coin? `bitcoin2050-script` answers as the network does, for every Bitcoin script: P2PK, P2PKH, P2SH, segwit, taproot, tapscript.

Use it when you verify transactions yourself: a node, a wallet that checks what it signed, an exchange that does not want to trust its node, a tool that studies scripts.

## Install

```sh
cargo add bitcoin2050-script bitcoin2050-primitives bitcoin2050-consensus
```

`bitcoin2050-primitives` decodes the transactions, and `bitcoin2050-consensus` has the networks and the heights. You need Rust 1.89 or later, and a C compiler: the curve is that of libsecp256k1, the library most nodes use.

## What you can do

| Page | For |
| --- | --- |
| [Verify a transaction](verify-a-transaction.md) | the usual case: a transaction, and the coins it spends |
| [Know why an input is refused](why-refused.md) | the exact rule that was broken |
| [Verify an old block](old-blocks.md) | the rules changed over the years |
| [Apply the rules of relay](relay-rules.md) | what a node asks before it passes a transaction on |
| [Run a script on its own](run-a-script.md) | try a script without a transaction |
| [Know what to sign](what-to-sign.md) | a wallet, a signing device |
| [Verify many inputs](many-inputs.md) | several threads, large transactions |
| [Count the signatures](count-signatures.md) | the limit of a block |
| [Check a taproot output](taproot.md) | what an output key commits to |

## Limits

It judges the scripts of an input, nothing else. Whether the coin exists, whether it was already spent, whether the amounts add up: you check that yourself, or you take [`validation`](../validation/README.md), which does it for whole blocks.

It signs nothing and holds no secret: it tells a wallet which hash to sign, and the wallet signs it.

## The rest

- [How it works](how-it-works.md): the two ways an input is judged, and how the crate is checked.
- [Scripts from strangers](safety.md): what a hostile script cannot do.
- [Errors](errors.md): every name, and what to do about it.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-script).
- The code is on [GitHub](https://github.com/bitcoin-2050/script), under the AGPL-3.0 or later.
