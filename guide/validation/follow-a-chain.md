<!-- title: Validate Bitcoin blocks as they arrive, in Rust -->
<!-- description: Validate a Bitcoin chain as its blocks arrive, in Rust: bring batches with BatchSource, keep each one once valid, and resume where you stopped. -->
# Follow a chain

This validates blocks batch after batch, as they come, from the genesis block on.

**Not checked here:** which chain has the most work. You choose it from the headers: see [Headers from strangers](../consensus/safety.md).

A `ChainValidator` goes from the genesis block on, and takes batches of blocks from whoever has them. You write a `BatchSource`, which brings the next batch. It runs on a thread of its own, one batch ahead of the validation.

Put it in a `PlacedBatches`: it checks what depends on the headers before, that each block follows the last one, its difficulty, its time and its version, the height its coinbase writes, its lock times, and on a signet its signature. **A chain is not valid without them**, and a `ChainValidator` alone cannot check them: it keeps no header.

```rust
use std::num::NonZeroUsize;

use bitcoin2050_consensus::ChainParameters;
use bitcoin2050_primitives::{BlockView, DecodeError};
use bitcoin2050_validation::chain::{
    BatchSource, BlockBatch, ChainValidator, PlacedBatches, ReceivedBatch,
};
use bitcoin2050_validation::prepared_set::PreparedSet;
use bitcoin2050_validation::{PipelineOptions, ScriptVerifier};

/// Blocks already in memory, given ten by ten. Yours may come from peers.
struct Waiting {
    blocks: Vec<Vec<u8>>,
    next_height: u32,
}

impl BatchSource for Waiting {
    type Error = DecodeError;

    fn next_batch(&mut self) -> Option<Result<ReceivedBatch, DecodeError>> {
        if self.blocks.is_empty() {
            return None;
        }
        let count = self.blocks.len().min(10);
        let mut batch = BlockBatch::starting_at(self.next_height);
        for bytes in self.blocks.drain(..count) {
            // Bytes too few for a header are no block: `push` refuses them.
            if let Err(error) = batch.push(bytes) {
                return Some(Err(error));
            }
        }
        self.next_height += count as u32;
        Some(Ok(ReceivedBatch { batch, decoded_blocks: None }))
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let genesis = std::fs::read("block-0.raw")?;
    let blocks = vec![std::fs::read("block-1.raw")?, std::fs::read("block-2.raw")?];

    let verifier = ScriptVerifier::new();
    let options = PipelineOptions::with_threads(NonZeroUsize::MIN);
    let mut validator = ChainValidator::starting_at_genesis(
        PreparedSet::new(),
        &genesis,
        &ChainParameters::MAINNET,
        &verifier,
        options,
    )?;
    let first_header = BlockView::decode_exact(&genesis)?.header;
    let waiting = Waiting { blocks, next_height: 1 };
    let placed = PlacedBatches::after(&first_header, &[], waiting, &ChainParameters::MAINNET);
    validator.validate_every_batch_of(placed)?;

    let chain = validator.finish()?;
    println!("{} coins after {} batches", chain.set.coin_count(), chain.batch_count);

    // Bytes that are no block are the fault of who gave them, and of no other block.
    let mut not_a_block = Waiting { blocks: vec![vec![0; 12]], next_height: 3 };
    assert!(matches!(not_a_block.next_batch(), Some(Err(_))));
    Ok(())
}
```

The genesis block is checked but adds no coin: its output can never be spent, and no node keeps it among its coins.

## When it stops

The error says who stopped it:

| `FeedError` | It means |
| --- | --- |
| `Source` | your source gave an error (`PlacedError::Source`), or a block is refused for its place (`PlacedError::OutOfPlace`) |
| `Validation` | a block is invalid (`ChainError::InvalidBlock`), or an internal fault |
| `Store` | what keeps the validated batches failed |
| `SourceStopped` | the thread of the source ended without its batches |

## Keep each batch once it is valid

`validate_every_batch_into` gives each validated batch to a `ValidatedBatchStore` of yours, with what undoing its blocks needs: write them to disk there. `after_batch_stored` then lets you save the coins.

## Stop, and start again

Keep the coins, and the header of every block from the genesis block on. `ChainValidator::resuming` starts from the coins and the times of the blocks, at the next block, and `PlacedBatches::after` from the headers:

```rust
use bitcoin2050_consensus::Network;
use bitcoin2050_validation::block_times::BlockTimes;
use bitcoin2050_validation::chain::ChainValidator;
use bitcoin2050_validation::{OrderedSet, PipelineOptions, ScriptVerifier};

/// `times[height]` is the time in the header of the block at that height.
fn go_on<Set: OrderedSet>(
    coins: Set,
    times: Vec<u32>,
    verifier: &ScriptVerifier,
    options: PipelineOptions,
) -> ChainValidator<'_, Set> {
    ChainValidator::resuming(coins, BlockTimes::new(0, times), Network::Mainnet, verifier, options)
}
```
