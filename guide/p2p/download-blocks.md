<!-- title: Download Bitcoin blocks from a peer in Rust, without a node -->
<!-- description: Ask a Bitcoin peer for blocks in Rust and check each against its header: the hash, the Merkle root and the witness commitment, before you use it. -->
# Download blocks

**Not checked here:** that the blocks are valid. You get the block of each header, nothing more. For the rules, take [`validation`](../validation/README.md).

## One block, by its hash

No header is needed. `call_node` says hello for you, encrypted when the node knows how, and `fetch_block` checks that what comes is the block of that hash:

```rust,no_run
use std::time::Duration;

use bitcoin2050_p2p::client::{call_node, fetch_block};
use bitcoin2050_p2p::message::UserAgent;
use bitcoin2050_p2p::network::Network;
use bitcoin2050_p2p::session::LocalNode;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let patience = Duration::from_secs(30);
    let me = LocalNode::client(UserAgent::new(b"/my-explorer:0.1/".to_vec())?);
    let mut node = call_node("127.0.0.1:8333".parse()?, Network::Mainnet, &me, patience)?;

    let wanted = "00000000839a8e6886ab5951d76f411475428afc90947ee320161bbf18eb6048".parse()?;
    let block = fetch_block(&mut node, wanted, patience)?;
    println!("{} transactions", block.transactions.len());
    Ok(())
}
```

This is block 1. A node that deletes its old blocks no longer has it, and most say nothing then: ask one that keeps them all.

A hash does not say whether the block is in the chain: for that you need the headers. After a timeout, the connection is still good: ask for another block, or for the same one again. The one that comes too late is not taken for it.

## Many blocks, by their headers

Ask for blocks by their hash, with the [chain of headers](get-the-headers.md) that you have. Each one is compared with its header, so a peer cannot hand you another one:

```rust,no_run
use std::time::Duration;

use bitcoin2050_p2p::connection::PeerConnection;
use bitcoin2050_p2p::header_chain::HeaderChain;
use bitcoin2050_p2p::session::{SessionError, download_blocks};
use bitcoin2050_primitives::Block;

/// The blocks from `first_height` to the tip of the chain.
fn blocks_from(
    node: &mut PeerConnection,
    chain: &HeaderChain,
    first_height: u32,
) -> Result<Vec<Block>, SessionError> {
    let hashes: Vec<_> = (first_height..=chain.tip_height())
        .filter_map(|height| chain.hash_at(height))
        .collect();
    download_blocks(node, chain, &hashes, Duration::from_secs(60))
}
```

They come back in the order you asked. All of them are in memory at once: ask for a few at a time, and write them somewhere before you ask for more. The time you give is for each block, not for all of them: another reason to ask for a few.

The hashes must be in the chain of headers you give. That is how a block is known to be the right one, and how the rules of its height are known.

## What is checked

- the hash of its header is the one you asked for;
- its first transaction is a coinbase, and the transactions are those of the header;
- since segwit, the witnesses are those that the coinbase commits to.

Without the last one, a peer could change a signature and leave the hash of the block intact. `check_block_matches_its_header` does the same for a block you got elsewhere.

## A node that deleted it

Many nodes keep only the last blocks. Some answer `notfound`, and you get `SessionError::BlockNotFound`; most say nothing, and you get a timeout. The services of the peer tell you before you ask: `ServiceFlags::NETWORK` keeps everything, `NETWORK_LIMITED` the last 288 blocks.
