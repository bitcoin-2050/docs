<!-- title: Bitcoin rules that need the headers before a block -->
<!-- description: The Bitcoin rules a caller of bitcoin2050-validation must apply: header difficulty, time and version, coinbase height and lock times, with an example. -->
# Apply the rules left to you

`validate_block_files` applies every rule itself, and `PlacedBatches` does it for the blocks that you give to a `ChainValidator`: see [Follow a chain](follow-a-chain.md). If you call `validate_sequentially` or `validate_in_pipeline`, or check one block as it comes, the rules that depend on the headers before are yours, because only you have those headers. **A chain is not valid without them.**

**Not checked here:** the coins, the amounts and the scripts, which the validation does, and whether another chain has more work.

They are in [`consensus`](../consensus/README.md), and take two calls for each block. On a signet there is a third: `check_signet_block_solution`, in the module `signet` of this crate, checks the signature that its blocks carry. Between the two, make sure that the transactions are those of the header: otherwise a stranger who changes a copy of a good block makes you refuse the good one.

```rust
use bitcoin2050_consensus::{
    AncestorHeader, BlockContext, BlockHeight, HeaderContext, Network, NetworkParameters,
    UnixTimeSeconds, check_contextual_block, check_header, median_time_past,
};
use bitcoin2050_primitives::{BlockHash, BlockHeader, BlockView};
use bitcoin2050_validation::check::check_block_mutation;

/// The headers of the blocks accepted so far, from the genesis block on.
struct Headers {
    ancestors: Vec<AncestorHeader>,
    tip_hash: BlockHash,
}

impl Headers {
    fn starting_at(genesis: &[u8]) -> Result<Headers, Box<dyn std::error::Error>> {
        let header = BlockView::decode_exact(genesis)?.header;
        Ok(Headers {
            ancestors: vec![AncestorHeader::from_header(&header)],
            tip_hash: header.block_hash(),
        })
    }

    /// Checks the place of a block, right after the last one accepted, and accepts it.
    fn accept(&mut self, bytes: &[u8], now: i64) -> Result<(), Box<dyn std::error::Error>> {
        let block = BlockView::decode_exact(bytes)?;
        if block.header.previous_block_hash != self.tip_hash {
            return Err("the block does not follow the last one".into());
        }
        let network = &NetworkParameters::MAINNET;
        let height = u32::try_from(self.ancestors.len())?;
        let context = HeaderContext {
            network,
            parent_height: BlockHeight::new(height - 1),
            ancestry: self.ancestors.as_slice(),
            current_time: UnixTimeSeconds::new(now),
        };
        // The work, the difficulty, the time and the version.
        check_header(&block.header, &context)?;

        // Is this copy the block of that header? If not, the copy is bad, not the block.
        check_block_mutation(&block.to_identified_block(), Network::Mainnet, height)?;

        let median_time = i64::from(median_time_past(&context)?);
        let place = BlockContext {
            network,
            height: BlockHeight::new(height),
            block_time: UnixTimeSeconds::new(i64::from(block.header.time)),
            parent_median_time_past: Some(UnixTimeSeconds::new(median_time)),
        };
        // The height in the coinbase, and the lock times.
        check_contextual_block(&block, &place)?;
        self.ancestors.push(AncestorHeader::from_header(&block.header));
        self.tip_hash = block.block_hash();
        Ok(())
    }

    /// Takes the last block back, when its coins or its scripts are found invalid later.
    fn take_back(&mut self, last: &BlockHeader) {
        if last.block_hash() == self.tip_hash && self.ancestors.len() > 1 {
            self.ancestors.pop();
            self.tip_hash = last.previous_block_hash;
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let now = 1_800_000_000;
    let mut headers = Headers::starting_at(&std::fs::read("block-0.raw")?)?;

    // A copy with one bit changed is refused, and the chain does not move.
    let block = std::fs::read("block-1.raw")?;
    let mut bad_copy = block.clone();
    if let Some(last) = bad_copy.last_mut() {
        *last ^= 1;
    }
    if let Err(refusal) = headers.accept(&bad_copy, now) {
        println!("{refusal}");
    }

    // So the real block still has its place.
    headers.accept(&block, now)?;
    let next = std::fs::read("block-2.raw")?;
    headers.accept(&next, now)?;

    // Say that the validation then refuses block 2: it leaves the chain.
    headers.take_back(&BlockView::decode_exact(&next)?.header);
    assert_eq!(headers.ancestors.len(), 2);
    Ok(())
}
```

Do it before the validation: it costs little, and refuses at once a block that nobody worked for. You may then tell the validation what was already checked, with `ChainSegment::with_validated_headers` and `with_receipt_checks`.

`accept` moves on before the coins and the scripts are checked. If the validation refuses the block afterwards, take it back, or every block that follows the good one will be refused.

## What a refusal says

- From `check_header`: the header is invalid, and so is any block that has it, but for `time-too-new`, which can become valid.
- From `check_block_mutation`: this copy is not the block. Ask somebody else, and do not remember the hash as invalid.
- From `check_contextual_block`, after it: the block itself is invalid, unless the error is `BlockCheckError::Context`, which says that the median time was not given.

## Which chain

Two chains can be valid. The one of the network has the most work, and you are the one who compares them: see [Headers from strangers](../consensus/safety.md).
