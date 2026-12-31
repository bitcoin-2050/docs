<!-- title: Know at once when a new Bitcoin block arrives, in Rust -->
<!-- description: Wait inside a Bitcoin node for a new block or for better fees, in Rust, without polling: wait_next, wait_tip_changed, time limits and how to stop. -->
# Follow the chain

A miner that works on an old block works for nothing. Do not ask again and again: these calls wait inside the node, and come back when there is something new.

## A better block to mine

```rust
use bitcoin2050_ipc::node_client::{BlockTemplateClient, WaitOptions};
use bitcoin2050_ipc::rpc::client::ClientError;

/// Gives each better template to `work_on`, until it says to stop.
fn follow(
    mut template: BlockTemplateClient,
    mut work_on: impl FnMut(&BlockTemplateClient) -> bool,
) -> Result<(), ClientError> {
    let options = WaitOptions {
        timeout_ms: Some(60_000.0),
        fee_threshold_sats: Some(10_000),
    };
    while work_on(&template) {
        // `None` after a minute without anything better: the same work is still the best.
        if let Some(better) = template.wait_next(options)? {
            template = better;
        }
    }
    Ok(())
}
```

`wait_next` comes back with a new template when a block arrived, or when the fees went up by `fee_threshold_sats` at least. Without a threshold, only a new block counts. Without a time limit, it waits for ever. It gives `None` when the time is over, and also when the node stops: the next call then fails.

Each better template is new work to send to the machines, so choose a threshold that is worth it.

## A new block

`wait_tip_changed` is for tools that do not mine: an indexer, an alert.

```rust
use bitcoin2050_ipc::node_client::MiningClient;
use bitcoin2050_ipc::rpc::client::ClientError;
use bitcoin2050_primitives::{BlockHash, Hash256};

/// Gives the height and the hash of each new last block to `see`, until it says to stop.
fn watch(
    mining: &MiningClient,
    mut see: impl FnMut(i32, BlockHash) -> bool,
) -> Result<(), ClientError> {
    // 32 zero bytes are the hash of no block: the first answer comes at once.
    let mut last = vec![0; 32];
    loop {
        // `None` when the node stops, or when it was interrupted.
        let Some(tip) = mining.wait_tip_changed(&last, None)? else {
            return Ok(());
        };
        let Ok(bytes) = <[u8; 32]>::try_from(tip.hash.as_slice()) else {
            return Err(ClientError::Protocol("a hash of another size than 32 bytes".into()));
        };
        if tip.hash != last && !see(tip.height, BlockHash::from_hash(Hash256::from_bytes(bytes))) {
            return Ok(());
        }
        last = tip.hash;
    }
}
```

**The last block is not always one block further.** When the chain changes branch, its height can stay the same or go down. And if several blocks arrive while you work, you only see the last: ask for those in between.

## Stop a wait

- From another thread, `interrupt_wait` on the template ends `wait_next`, and `interrupt` on `MiningClient` ends its `wait_tip_changed` and its `create_new_block`.
- `NodeConnection::close` ends every call with `ClientError::Disconnected`.

## Several calls at once

The calls of a `MiningClient` run one after the other in the node: while one waits, the others wait behind it, the block that you found included. Each call to `node.make_mining()` gives a client with a thread of its own there. So take two: one waits, the other mines and sends its block.
