<!-- title: Download the Bitcoin header chain from a node in Rust -->
<!-- description: Connect to a Bitcoin node in Rust over an encrypted connection (BIP324), do the version handshake and sync every block header with its proof of work. -->
# Get the headers

**Not checked here:** the difficulty, the time of a header against your clock, and whether this chain is the one with the most work. One peer is not enough to know: see [Peers you do not know](safety.md).

Say hello, then ask for the header of every block. Each header is checked: it must follow the one before, be later than the median of the eleven before it, and carry its proof of work.

```rust,no_run
use std::time::Duration;

use bitcoin2050_p2p::connection::{ConnectionSettings, PeerConnection};
use bitcoin2050_p2p::header_chain::HeaderChain;
use bitcoin2050_p2p::message::UserAgent;
use bitcoin2050_p2p::network::Network;
use bitcoin2050_p2p::session::{LocalNode, complete_handshake, sync_headers};
use bitcoin2050_p2p::transport::TransportKind;
use bitcoin2050_p2p::v2_transport::Role;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let patience = Duration::from_secs(30);
    let settings = ConnectionSettings::new(Network::Mainnet, patience);
    let address = "127.0.0.1:8333".parse()?;
    let mut node = PeerConnection::connect(address, &settings, TransportKind::V2Encrypted)?;

    let me = LocalNode::client(UserAgent::new(b"/my-wallet:0.1/".to_vec())?);
    let hello = complete_handshake(&mut node, &me, Role::Initiator, patience)?;
    println!("{}", hello.their_version.user_agent.to_display_text());

    let mut chain = HeaderChain::new(Network::Mainnet);
    let report = sync_headers(&mut node, &mut chain, patience)?;
    println!("{} headers in {} messages", report.appended_count, report.batch_count);
    println!("height {}, block {}", chain.tip_height(), chain.tip_hash());
    Ok(())
}
```

A node sends 2,000 headers at a time. `sync_headers` asks again until a message is not full. Call it later on the same chain, and it only asks for what is new.

When the network has left the branch you hold, the headers of the peer are kept apart until the last one. Its branch takes the place of yours if it has more work, and `reorganized_above` in the report gives the height of the last block that both share: undo what you did with the blocks above it. A branch with as much work, or less, is forgotten.

## The parts

- **The transport.** `V2Encrypted` is BIP324, which nodes speak since 2024. An older node does not, and closes the connection: try again with `V1Plaintext`, or take `client::call_node`, which does both and says hello.
- **Your name.** The user agent is what nodes show for you, written `/name:version/` (BIP14).
- **The role.** You called, so you are the initiator. To answer a call, see [Play the other side](play-a-peer.md).
- **The patience.** For `connect` and `complete_handshake` it is a limit for all they do, whatever the peer does with its bytes. For `sync_headers` it is the limit of **each message**, and a chain takes hundreds of them: a peer that drags can use it up every time, and hold you for hours. Give a short one, or a smaller budget (see below).

## What you have

`HeaderChain` answers the usual questions: `header_at` and `hash_at` a height, `height_of` a hash, `locator` for your own `getheaders`. The headers are in chunks that copies share, so a copy for another thread costs almost nothing.

It stores at most a budget of headers, `HeaderBudget::DEFAULT` unless you choose another with `HeaderChain::with_budget`. A peer that sends headers for ever stops there.
