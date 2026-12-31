<!-- title: Check a Bitcoin block from a peer before relaying it -->
<!-- description: Check a Bitcoin block a peer just sent, in Rust: was this copy tampered with, and does it respect the rules that need no coin, before relaying it. -->
# Check a block just received

A peer sends you a block. Before you find the coins it spends, you can already know two things: whether this copy is the block its header names, and whether it breaks a rule that the block shows by itself.

**Not checked here:** the difficulty, the time, the version, the height in the coinbase and the lock times, which depend on the headers before. Without them the block must not be relayed: [Apply the rules left to you](what-is-left.md) checks them. Neither are the coins and the scripts.

```rust
use bitcoin2050_consensus::Network;
use bitcoin2050_primitives::Block;
use bitcoin2050_validation::check::{
    BlockPlace, CheckedRules, ReceiptChecks, check_block_mutation, check_decoded_block,
};

enum Received {
    /// It is the block of its header, and nothing is wrong in the block alone. Its place in the
    /// chain is not checked here.
    SoundAlone(CheckedRules),
    /// This copy was tampered with. Ask somebody else for the block.
    BadCopy,
    /// The block itself is invalid.
    BadBlock(&'static str),
}

fn judge(bytes: &[u8], height: u32) -> Received {
    let Ok(identified) = Block::decode_exact_with_identifiers(bytes) else {
        return Received::BadCopy;
    };
    if check_block_mutation(&identified, Network::Mainnet, height).is_err() {
        return Received::BadCopy;
    }
    let place = BlockPlace::new(Network::Mainnet, height);
    // The two hashes computed above are not computed again.
    let known = ReceiptChecks::MerkleRootAndWitnessCommitment;
    match check_decoded_block(place, known, &identified, bytes.len()) {
        Ok(rules) => Received::SoundAlone(rules),
        Err(error) => Received::BadBlock(error.reject_reason().unwrap_or("not a block")),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut bytes = std::fs::read("block.raw")?;
    assert!(matches!(judge(&bytes, 170), Received::SoundAlone(_)));
    // A block of 2009 could not come today, and nothing here says so: its place was not checked.
    assert!(matches!(judge(&bytes, 900_000), Received::SoundAlone(_)));
    // One bit changed in the last transaction: the header names another block.
    if let Some(last) = bytes.last_mut() {
        *last ^= 1;
    }
    assert!(matches!(judge(&bytes, 170), Received::BadCopy));
    Ok(())
}
```

## Why the two are kept apart

Anyone can take a good header and put other transactions behind it. If you remembered the hash of that block as invalid, you would refuse the real one when it comes, and be cut from the network. So a bad copy says something of the peer, and nothing of the block.

## Do not do the work twice

When the turn of the block comes, hand over what you already have:

- its decoding, with `DecodedBlocks::new`;
- its decoding and the rules it passed, with `DecodedBlocks::with_checked_rules`;
- that its Merkle root was checked, with `ChainSegment::with_receipt_checks`.

A segment takes them with `with_decoded_blocks`, and a batch in `ReceivedBatch::decoded_blocks`. What was handed over is compared with the block: rules that belong to another block, or to another height, are not taken, and run again.
