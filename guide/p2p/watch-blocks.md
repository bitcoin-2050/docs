<!-- title: Watch new Bitcoin blocks arrive from a peer, in Rust -->
<!-- description: Stay connected to a Bitcoin node in Rust, answer its pings and react to each new block it announces with a headers or an inv message. -->
# Watch blocks arrive

**Not checked here:** that the block announced exists. It is what a stranger says.

After the handshake, a node announces its new blocks to you. `wait_for_blocks` waits for that, and answers meanwhile what an ordinary peer must answer:

```rust,no_run
use std::time::Duration;

use bitcoin2050_p2p::client::wait_for_blocks;
use bitcoin2050_p2p::connection::{ConnectionError, PeerConnection};
use bitcoin2050_p2p::session::SessionError;

/// Prints the hash of each block the peer announces, until it leaves. It is what the peer says.
fn watch(node: &mut PeerConnection) -> Result<(), SessionError> {
    loop {
        // The list is empty after a minute without a block: that is normal.
        match wait_for_blocks(node, Duration::from_secs(60)) {
            Ok(announced) => {
                for block_hash in announced {
                    println!("announced: {block_hash}");
                }
            }
            Err(SessionError::Connection(ConnectionError::PeerClosed)) => return Ok(()),
            Err(error) => return Err(error),
        }
    }
}
```

`fetch_block` then gives the block, checked against its hash: see [Download blocks](download-blocks.md). When many blocks come at once, the node may name the last one only: ask for [the headers](get-the-headers.md) of those in between.

## An announcement is not a block

Anybody can send a hash that belongs to nothing. Before you act on it, give the header to `HeaderChain::append`: it must follow your last one and carry its work. For a hash alone, ask for the headers first with `sync_headers`.

`complete_handshake` ends by asking for headers (`sendheaders`, BIP130), so that is how most nodes announce a block. Some still send its hash alone, in an `inv`.

A block announced while you ask for something else is not lost: the next `wait_for_blocks` gives it.

## Is it still there?

A node leaves a peer that does not answer its `ping` for 20 minutes. If you want nothing from it for a while, `stay_connected_for` answers during the time you give. The other messages are counted and not kept, those that announce a block too: ask for the headers afterwards.

The other way round, a node that is frozen, or behind a cable that was cut, does not hang up: it only stops talking. `client::ping` asks it, and gives the time that its answer took, or `SessionError::Timeout`. What the node said of itself when you called it, its software and the height of its chain, is in `PeerConnection::peer_version`: nothing proves it.

## The other messages

The sixteen messages about blocks and connections are decoded: `NetworkMessage` has a variant for each. Any other one comes as `NetworkMessage::Unknown`, with its name and its bytes. Ignore those you do not know, as nodes do: new ones appear with time. To see them all, call `PeerConnection::receive` yourself, and give each message to `answer_routine_message`: it answers `ping` and `getheaders`, and gives any other message back.

## Without a peer

If you run the node yourself, it can tell you more simply: see [`zmtp`](../zmtp/README.md) for its ZeroMQ messages, and [`ipc`](../ipc/README.md) for a block to mine at each change.
