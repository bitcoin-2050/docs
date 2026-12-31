<!-- title: Connect to Bitcoin peers you do not trust, safely -->
<!-- description: What a hostile Bitcoin peer can try against bitcoin2050-p2p, how time and memory are bounded, and what BIP324 encryption does and does not give. -->
# Peers you do not know

Anyone can connect to anyone. Nothing a peer sends is trusted.

```rust
use bitcoin2050_p2p::network::Network;
use bitcoin2050_p2p::transport::Transport;

fn main() {
    let mut transport = Transport::new_v1(Network::Mainnet);
    let outcome = transport.receive_bytes(b"GET / HTTP/1.1\r\nHost: example\r\n");

    assert!(outcome.events.is_empty());
    if let Some(failure) = outcome.failure {
        println!("hang up: {failure}");
    }
}
```

## What a peer can try

- **Announce a huge message.** Above 4,000,000 bytes it is refused. Below, memory grows with the bytes that really come, 256 KiB ahead at most.
- **Be slow.** One byte now and then does not extend the time you gave. But look at what the time is for: the whole of `complete_handshake`, each message of 2,000 headers in `sync_headers`, each request and each block in `download_blocks`. The two last ones can last as many times that long. To bound them, ask for a few blocks at a time and count the time yourself, and give the chain a budget that fits what you expect.
- **Send headers for ever.** Each one needs some work, which may be the least that the network allows, and the chain has a budget.
- **Send another block, or one with changed witnesses.** It is compared with the header you hold.
- **Flood you with messages to forget.** They are counted, and only the last sixteen are kept.

## What you must watch

- **One peer can lie by omission.** It can hide the newest blocks, or give you a chain that nobody else follows. Ask several, chosen by you.
- **The difficulty is not checked.** On a chain of little work, each header is valid here. Add the rules of [`consensus`](../consensus/README.md), and compare the total work.
- **You tell the peer your address**, and what you ask for. Asking for one block says that you care about it.

## What the encryption is worth

Whoever only listens on the way reads nothing, and a byte that is changed ends the connection. It does not say who the other side is: a stranger is still a stranger, and somebody may stand between the two and talk with each. `session_id` is the same at both ends only if nobody does.

The ciphers and the curve are those of RustCrypto and libsecp256k1. The secrets of a connection are drawn from the operating system, and erased when they have served.

The feature `insecure-fixed-secrets` lets a program choose these secrets. It is for tests: with secrets that are known, nothing is hidden.

## Report a fault

A peer that can make the crate panic, hang, or take more memory than this is a vulnerability. Do not open an issue: use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/p2p).
