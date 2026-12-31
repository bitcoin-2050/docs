<!-- title: Check a Bitcoin block proposal before mining it, in Rust -->
<!-- description: Judge in Rust a block that a miner or a pool built, before any work is spent on it: every rule but the proof of work, and the reason nodes would give. -->
# Check a block before it is mined

Miners may build their own blocks. Before they spend work on one, a pool or a node can tell whether it would be accepted. This is a proposal ([BIP23](https://github.com/bitcoin/bips/blob/master/bip-0023.mediawiki)):

**Not checked here:** the proof of work, as there is none yet, nor the signature that a signet asks for. For a block already mined, see [Check a block just received](../validation/a-received-block.md).

```rust
use bitcoin2050_block_template::{TemplateBuilder, TemplateChain};
use bitcoin2050_consensus::UnixTimeSeconds;
use bitcoin2050_primitives::Block;

/// Nothing if the block can be mined on this chain. Otherwise the word that nodes use to refuse it, or
/// a sentence when they have none.
fn judge(
    builder: &TemplateBuilder<'_, impl TemplateChain>,
    block_bytes: &[u8],
    now: UnixTimeSeconds,
) -> Result<(), String> {
    let block = Block::decode_exact(block_bytes).map_err(|error| error.to_string())?;

    match builder.check_block(&block, now) {
        Ok(_) => Ok(()),
        Err(refusal) => Err(refusal.reject_reason().unwrap_or_else(|| refusal.to_string())),
    }
}
```

`check_unfinished_block` does the same for a block whose Merkle root is not made yet.

The block is judged on the last block of your chain: one that follows another is refused, `inconclusive-not-best-prevblk`. The answer is only good until the next block arrives.

A proposal costs you work: its scripts run, but for those of the transactions that your mempool verified. Limit how many you take from each client.

## A template that you changed

`TemplateBuilder::check` does the same for a `BlockTemplate`. Call it after any change of yours, to the coinbase for instance: see [Mine it](mine-it.md). It also refuses a template that says something false of itself, a fee or a weight, even around a valid block: mining software reads what it says.
