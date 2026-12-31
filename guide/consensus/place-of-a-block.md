<!-- title: Bitcoin lock times and coinbase height (BIP34) in Rust -->
<!-- description: Check in Rust the rules of a Bitcoin block that depend on its height: lock times (BIP113), the height in the coinbase (BIP34) and BIP30. -->
# Check the place of a block

`check_contextual_block` says whether a block may stand at a given height: its lock times, and the height that its coinbase writes.

**Not checked here:** the header, the scripts, the coins, and that the transactions are those of the header. If the block came from a stranger, check that last point first, with `check_block_mutation` of [`validation`](../validation/a-received-block.md): otherwise a refusal says something of the copy you were given, and nothing of the block.

This crate checks two rules of a whole block that depend on where it is in the chain. They need no coin and no script:

- every transaction is final: its lock time has passed;
- the coinbase starts with the height of the block (BIP34).

```rust
use bitcoin2050_consensus::{
    BlockCheckError, BlockContext, BlockHeight, NetworkParameters, UnixTimeSeconds,
    check_contextual_block,
};
use bitcoin2050_primitives::BlockView;

/// `parent_median_time_past` is the median of the times of the eleven blocks before this one.
fn check_its_place(
    block: &BlockView<'_>,
    height: u32,
    parent_median_time_past: i64,
) -> Result<(), BlockCheckError> {
    let context = BlockContext {
        network: &NetworkParameters::MAINNET,
        height: BlockHeight::new(height),
        block_time: UnixTimeSeconds::new(i64::from(block.header.time)),
        parent_median_time_past: Some(UnixTimeSeconds::new(parent_median_time_past)),
    };
    check_contextual_block(block, &context)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = std::fs::read("block.raw")?;
    let block = BlockView::decode_exact(&bytes)?;
    // Block 170 is from before BIP34, and nothing in it is locked.
    check_its_place(&block, 170, 1_231_724_000)?;
    // The same block could not come today: its coinbase does not say its height.
    let refusal = check_its_place(&block, 900_000, 1_800_000_000).err();
    assert_eq!(refusal.and_then(|error| error.reject_reason()), Some("bad-cb-height"));
    Ok(())
}
```

`median_time_past` computes that median from your headers. The first block of a chain has no parent: give `None`. For any other, give the median: from the height of BIP113 on, the answer without it is `BlockCheckError::Context`, which says nothing of the block.

## A transaction alone

`is_final_lock_time` answers for a transaction that is not in a block yet:

```rust
use bitcoin2050_consensus::{BlockHeight, UnixTimeSeconds, is_final_lock_time};

fn main() {
    let median_time_past = UnixTimeSeconds::new(1_800_000_000);
    let could_be_mined_at = |height| {
        let not_final = 0xffff_fffd;
        is_final_lock_time(900_000, [not_final], BlockHeight::new(height), median_time_past)
    };
    // Locked until block 900,000: the first block that can hold it is the next one.
    assert!(!could_be_mined_at(900_000));
    assert!(could_be_mined_at(900_001));
}
```

A lock time below 500,000,000 is a height. From there on it is a time, in seconds since 1970. It counts for nothing when every input has the sequence `0xffffffff`.

## Build a coinbase

`height_push` gives the bytes that its script must start with.

## Two transactions with the same name

No transaction may have the txid of an earlier one whose coins are not all spent (BIP30). Checking it means looking for every new coin in your set. BIP34 makes it useless for most blocks, and `bip30_check` says for which ones: `Spared`, or `Checked`. Two old blocks of mainnet broke the rule before it was one: `is_bip30_repeat` knows them.
