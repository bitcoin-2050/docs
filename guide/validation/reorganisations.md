<!-- title: Handle a Bitcoin reorg in Rust: undo and reconnect blocks -->
<!-- description: Undo validated Bitcoin blocks in Rust when the chain takes another way: keep the undo records, disconnect the blocks, connect the new branch. -->
# Undo blocks

This takes connected blocks back, and gives the coins they spent to the set again.

**Not checked here:** that the new branch has more work, and that its headers are valid. Do it before you undo anything: see "Before you leave a branch" below.

Two miners find a block at the same height, and the chain goes on after the other one. The blocks you connected must leave, and give back the coins they spent. Ask to keep what that needs with `UndoRetention::Keep`:

```rust
use bitcoin2050_consensus::Network;
use bitcoin2050_validation::prepared_set::PreparedSet;
use bitcoin2050_validation::{
    ChainSegment, ExecutionError, ScriptVerifier, UndoRecord, UndoRetention, disconnect_blocks,
    validate_sequentially,
};

/// Connects `blocks` from `first_height` on, all of them or none.
fn connect(
    coins: &mut PreparedSet,
    blocks: &[Vec<u8>],
    first_height: u32,
) -> Result<Option<Vec<UndoRecord>>, ExecutionError> {
    let segment = ChainSegment::new(Network::Mainnet, first_height, blocks);
    let verifier = ScriptVerifier::new();
    let outcome = validate_sequentially(coins, &segment, &verifier, UndoRetention::Keep)?.outcome;
    let Some(failure) = outcome.first_failure else {
        return Ok(Some(outcome.undo_records));
    };
    println!("block {}: {}", failure.height, failure.error);
    // The valid blocks before the bad one are connected: take them back.
    disconnect_blocks(coins, &outcome.undo_records)?;
    Ok(None)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut coins = PreparedSet::new();
    let old_branch = vec![std::fs::read("block-1.raw")?];
    let old_records = connect(&mut coins, &old_branch, 1)?.ok_or("a valid block")?;

    // Another branch from the same place, whose block is not valid.
    let mut new_branch = old_branch.clone();
    if let Some(last) = new_branch.last_mut().and_then(|block| block.last_mut()) {
        *last ^= 1;
    }

    disconnect_blocks(&mut coins, &old_records)?;
    assert_eq!(coins.coin_count(), 0);
    if connect(&mut coins, &new_branch, 1)?.is_none() {
        // The old branch is already gone: connect it again.
        connect(&mut coins, &old_branch, 1)?.ok_or("it was valid before")?;
    }
    assert_eq!(coins.coin_count(), 1);
    Ok(())
}
```

## Before you leave a branch

Undoing blocks is work, and a stranger must not be able to ask for it. So first, with the headers of the new branch alone:

1. check each of them, as in [Apply the rules left to you](what-is-left.md);
2. add up their work, and compare it with that of the branch you have. Move only for more work.

A new branch can still hold an invalid block, which shows only once its blocks are connected. The old branch is then already undone: keep its blocks until the new one is in place, and connect them again, as above.

## The records

The records are in the order of the chain, and `disconnect_blocks` takes them that way: it starts from the last.

## What a record holds

The block, and every coin it spent. That can be much more than the block: a coin of ten thousand bytes is spent by an input of forty. When you connect many blocks at once, put a limit with `UndoRetention::KeepUpTo { spent_bytes }`: the execution ends with the blocks it has, you take their records, and go on from there.

`UndoRetention::Discard` keeps nothing. Take it for old blocks, which nobody will undo.

## If it fails

`disconnect_blocks` fails only when the set does not hold what the block left. Then the set cannot be trusted any more, and must be built again from what you saved: `ExecutionError::leaves_the_set_unknown` tells that case from the others.
