<!-- title: Validate a Bitcoin block in memory with Rust -->
<!-- description: Validate Bitcoin blocks held in memory in Rust, on one thread or many, and read the exact reason a block changed by one satoshi is refused. -->
# Validate a few blocks

This says whether blocks that you hold in memory are valid, and why one is not.

**Not checked here:** the place of the blocks in the chain, that is the difficulty, the times, the heights and the lock times. A chain is not valid without them: see [Apply the rules left to you](what-is-left.md).

Give the blocks in order, the height of the first one, and the set of coins before it. This is the first block mined after the genesis block. Changed by one satoshi, it is refused:

```rust
use bitcoin2050_consensus::Network;
use bitcoin2050_validation::prepared_set::PreparedSet;
use bitcoin2050_validation::{
    ChainSegment, ExecutionError, ScriptVerifier, UndoRetention, validate_sequentially,
};

/// Connects `blocks` to `coins`, the first at `first_height`. Gives the reason of the first invalid
/// one, if any: the blocks before it stay connected.
fn connect(
    coins: &mut PreparedSet,
    blocks: &[Vec<u8>],
    first_height: u32,
) -> Result<Option<String>, ExecutionError> {
    let segment = ChainSegment::new(Network::Mainnet, first_height, blocks);
    let verifier = ScriptVerifier::new();
    let report = validate_sequentially(coins, &segment, &verifier, UndoRetention::Discard)?;
    Ok(report.outcome.first_failure.map(|failure| {
        // Bytes that are no block have no name among the reasons of nodes.
        let reason = failure.error.reject_reason().unwrap_or("not a block");
        format!("block {}: {reason}", failure.height)
    }))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let block = std::fs::read("block-1.raw")?;
    let mut coins = PreparedSet::new();
    assert_eq!(connect(&mut coins, &[block.clone()], 1)?, None);
    assert_eq!(coins.coin_count(), 1);

    // The amount of the only output, 50 bitcoins, starts at byte 135.
    let mut richer = block;
    if let Some(byte) = richer.get_mut(135) {
        *byte += 1;
    }
    let refusal = connect(&mut PreparedSet::new(), &[richer], 1)?;
    assert_eq!(refusal.as_deref(), Some("block 1: bad-txnmrklroot"));
    Ok(())
}
```

An invalid block is not an `Err`: it is a verdict, in `first_failure`. The set then holds the blocks before it, and nothing of the others. An `Err` means that no verdict was reached: see [Errors](errors.md).

## On many threads

`validate_in_pipeline` takes the same arguments and a `PipelineOptions`, and gives the same answer. From a few dozen blocks on, or for full blocks, it is the one to take:

```rust
use std::num::NonZeroUsize;

use bitcoin2050_validation::prepared_set::PreparedSet;
use bitcoin2050_validation::{
    ChainSegment, ExecutionError, ExecutionReport, PipelineOptions, ScriptVerifier, UndoRetention,
    validate_in_pipeline,
};

fn validate(
    coins: &mut PreparedSet,
    segment: &ChainSegment<'_>,
    verifier: &ScriptVerifier,
) -> Result<ExecutionReport, ExecutionError> {
    let threads = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
    let options = PipelineOptions::with_threads(threads);
    validate_in_pipeline(coins, segment, verifier, options, UndoRetention::Discard)
}
```

## When the blocks do not start at the beginning

- **The coins** must be those left by the block before the first one.
- **The times** of the earlier blocks are needed by some locks (BIP68), which count from the moment a coin was made. Give them with `with_earlier_block_times`. Without them, a block that needs one stops the execution with `BlockTimeUnknown`: it is said neither valid nor invalid.
- **The headers**, if you checked their work before, need not be checked twice: `with_validated_headers`.
