<!-- title: Validate the whole Bitcoin chain from blk files in Rust -->
<!-- description: Validate the whole Bitcoin chain of a node from its block files in Rust, every signature and every rule, and get the coins nobody has spent. -->
# Validate the chain of a node

From the block files of a node to the coins nobody has spent: every signature, and every rule of consensus, the difficulty, the times and the lock times included. The files are only read, and the node can be running.

The files may hold several chains: the one with the most work is validated, as a node does, or the one that ends at a block you name.

**Not checked here:** that the files are all there. Without some of them the chain is shorter, and valid: compare its tip with that of your node.

```rust
use std::num::NonZeroUsize;
use std::path::Path;

use bitcoin2050_block_files::{BlockDirectory, NetworkMagic};
use bitcoin2050_consensus::ChainParameters;
use bitcoin2050_validation::chain::BatchLimits;
use bitcoin2050_validation::from_files::{
    ChainEnd, FilesToValidate, ValidatedFiles, validate_block_files,
};
use bitcoin2050_validation::{PipelineOptions, ScriptVerifier};

/// Validates the chain in the files of `blocks`, from the genesis block to `end`.
fn validate(blocks: &Path, end: ChainEnd) -> Result<ValidatedFiles, Box<dyn std::error::Error>> {
    let files = FilesToValidate {
        directory: &BlockDirectory::open(blocks, NetworkMagic::MAINNET)?,
        parameters: &ChainParameters::MAINNET,
        end,
        batch_limits: BatchLimits { target_bytes: 32 << 20, max_blocks: 1_000 },
    };
    let threads = std::thread::available_parallelism().unwrap_or(NonZeroUsize::MIN);
    let options = PipelineOptions::with_threads(threads);
    Ok(validate_block_files(&files, &ScriptVerifier::new(), options)?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Yours is in the directory of your node: /home/me/.bitcoin/blocks.
    let validated = validate(Path::new("blocks"), ChainEnd::MostWork)?;
    println!("valid up to block {}, {}", validated.tip.height, validated.tip.block_hash);
    println!("{} blocks, all valid", validated.chain_block_count);
    println!("{} coins unspent", validated.chain.set.coin_count());
    Ok(())
}
```

The first invalid block stops it, with its height, its hash and the rule it breaks.

## The parts

- **The end**: `ChainEnd::MostWork`, or `ChainEnd::Named` for a block that you name, by its height and its hash. The links between the headers then fix every block below it, whatever else the files hold.
- **The batches** say how much is read ahead: blocks are added until one of the two limits is reached.
- **The threads** include the one that calls. The answer does not depend on their number.

## How long, and how much memory

The coins stay in memory. For the first years of mainnet, or for a test network, that is fine. For the whole of mainnet, keep them on disk: see [Keep the coins on disk](coins-on-disk.md). `validated.times` says where the time went.

## With another store

`validate_block_files` is made of parts that you can use alone: `plan_chain` orders the blocks of the files, and `BatchReader` brings them, batch after batch, to a `ChainValidator`. See [Follow a chain](follow-a-chain.md).

## The clock

The one of the machine is used, for a block may not be more than two hours ahead of it.
