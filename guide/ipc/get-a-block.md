<!-- title: Get a Bitcoin block template from a node's Unix socket -->
<!-- description: Connect to the Unix socket of a Bitcoin node in Rust, ask for the next block to mine, and read its reward, its fees and its coinbase, without any JSON. -->
# Get a block to mine

This program asks a node what the next block is worth. Start the node with `-ipcbind=unix`, and give the program [the path of its socket](#where-the-socket-is):

```rust,no_run
use std::error::Error;
use std::path::Path;

use bitcoin2050_ipc::node_client::{CreateOptions, MiningClient, NodeConnection};

/// What the next block is worth: all that a coinbase may claim, and the part that is fees.
fn next_block_sats(mining: &MiningClient) -> Result<(i64, i64), Box<dyn Error>> {
    let template = mining
        .create_new_block(CreateOptions::default(), None)?
        .ok_or("the node gave no block: it is stopping, or somebody interrupted it")?;
    let coinbase = template.get_coinbase_tx()?;
    Ok((coinbase.block_reward_remaining_sats, template.get_tx_fees()?.iter().sum()))
}

fn main() -> Result<(), Box<dyn Error>> {
    let socket = std::env::args().nth(1).ok_or("give the path of the socket")?;
    let node = NodeConnection::connect(Path::new(&socket), "miner")?;
    let mining = node.make_mining()?;

    let tip = mining.get_tip()?.ok_or("the node has no block yet")?;
    let (reward, fees) = next_block_sats(&mining)?;
    println!("after the block {}: {reward} satoshis, {fees} of them in fees", tip.height);
    Ok(())
}
```

```sh,no_run
cargo run --release -- ~/.bitcoin-2050/node.sock
```

"miner" is a name of yours: the node shows it in its logs.

## Where the socket is

With `-ipcbind=unix`, it is `node.sock`, in the data folder of the node. On a test network, it is in the folder of that network inside it. With the node of Bitcoin 2050:

| System | On the real network | On regtest |
| --- | --- | --- |
| Linux | `~/.bitcoin-2050/node.sock` | `~/.bitcoin-2050/regtest/node.sock` |
| macOS | `~/Library/Application Support/Bitcoin-2050/node.sock` | `~/Library/Application Support/Bitcoin-2050/regtest/node.sock` |

On macOS, write the space as `\ ` in a terminal. `-ipcbind=unix:/a/short/path` puts the socket elsewhere. Nothing proves who answers on a socket: leave it in the folder of the node rather than in `/tmp`, where another user of the machine could put one of their own.

## A node that is not ready

A node that is still downloading the chain has no good block to give. `create_new_block` then waits until it has caught up. Pass `Some(false)` as the last argument to have an answer at once, on a test network for instance. `is_initial_block_download` tells you where it stands.

If you gave the node a time to answer, with `connect_within` or `set_patience`, that time covers this wait too: from here, a node that catches up and one that is frozen look the same. Ask again after `TimedOut`.

## What a template has

| Call | It gives |
| --- | --- |
| `get_block_header` | the 80 bytes of the header, for you to complete |
| `get_coinbase_tx` | what your coinbase must hold, and may claim |
| `get_coinbase_merkle_path` | the hashes that link your coinbase to the header |
| `get_tx_fees`, `get_tx_sigops` | the fee and the cost of signatures of each transaction |
| `get_block` | the whole block |

The template stays in the node until you drop the `BlockTemplateClient`. Keep only those you still work on.

`CreateOptions` changes what the node keeps for your coinbase. If it pays many outputs, ask for a larger `block_reserved_weight`.
