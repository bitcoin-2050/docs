<!-- title: Pruned Bitcoin node or full history: prune, txindex, archives -->
<!-- description: Choose how many old blocks your Bitcoin node keeps: the recent ones, a chosen size, all of them, or a part shared with others. What each choice gives up. -->
# History, pruning and archives

To check a new block, a node needs the coins that exist today, not the old blocks. So the node deletes them once it has checked them. This is pruning. A pruned node checks everything that another checks.

| You start it with | It keeps | Disk |
| --- | --- | --- |
| nothing, on the real network | the recent blocks: 550 MiB, and the last 288 blocks whatever their size | less than 10 GB in all |
| `-prune=20000` | 20,000 MiB of blocks | 20 GB more |
| `-prune=0` | every block since 2009 | several hundred GB |
| `-prune=1` | every block, until you delete some yourself | up to the same |

On testnet3, testnet4, signet and regtest, it keeps every block unless you say otherwise.

A node that keeps every block goes on so when you start it one day without `-prune`: it would otherwise delete a chain that took days to download. It says so in its log. Only a `-prune` with a number deletes blocks.

A number is for the starts that give it. Started without one, a node that had `-prune=20000` goes back to 550 MiB, and says so in its log before it deletes anything. Put it in the [settings](settings.md) to keep it.

## What a pruned node cannot do

- Give you an old block out of its own files: it can [ask another node for it](explore.md#a-block-that-the-node-has-deleted).
- Find an old transaction by its hash, unless it was started with [`-addressindex=1`](explore.md). `-txindex=1` needs `-prune=0`.
- Give the old blocks to others. It serves the last 288.
- Load a wallet copied long ago: see [Restore it](wallet-safety.md#restore-it).

To go from a pruned node to `-prune=0`, the node must download the chain again, in an empty [data directory](disk.md). On the directory that it pruned, it does not start with `-prune=0`, and says up to which height it lacks some: it would tell you, and the other nodes, that it has blocks that it deleted.

## A payment in a block it has deleted

You add an old address to a pruned wallet, and its payments are in blocks that are gone. Somebody who has the block gives you the payment and its proof, with `getrawtransaction` and `gettxoutproof`:

```sh,no_run
bitcoin2050-cli importprunedfunds "$transaction" "$proof"
```

The node checks the proof against the headers that it keeps, so nobody can invent a payment. Tell it of the payments that spent the coins too: the wallet does not look for them. `-fetcholdblocks=1` does without all this when a peer [still has the blocks](explore.md).

## Delete by hand

With `-prune=1`, the node waits for your order. It never deletes the last 288 blocks. Whole files go at once, so it often deletes less than you ask, and answers with the last block that is gone. On regtest, `-fastprune` makes files small enough to see it:

```sh
bitcoin2050d -regtest -prune=1 -fastprune
bitcoin2050-cli -regtest createwallet savings
bitcoin2050-cli -regtest -generate 1100 | grep -c '",'
bitcoin2050-cli -regtest pruneblockchain 800
bitcoin2050-cli -regtest getblockchaininfo | grep prune
bitcoin2050-cli -regtest getblock $(bitcoin2050-cli -regtest getblockhash 5)
```

```text
{
  "name": "savings"
}
1100
5...
  "pruned": true,
  "pruneheight": 5...,
error code: -1
error message:
Block not available (pruned data)
```

## Keep a part of the history

If everybody deletes the old blocks, who has them? A node can keep a part of them, chosen so that several nodes together have them all. The history is cut into pieces of 2,016 blocks, two weeks, and the pieces are dealt into classes, like cards.

```sh,no_run
bitcoin2050d -archiveclasses=40:seed -archivebudget=50000
```

- `40:seed` cuts the chain into 40 classes, and lets the node draw its own by chance. `40:3` keeps class 3.
- `-archivebudget` is the room this may take, in MiB. The default is 50 GB.
- `-archivesource=<address:port>` names a node that has every block, to fetch the pieces from.
- `-archivepeer=<address:port>` names other nodes that share the work. Yours counts how many keep each class, and helps with the rarest.

Only the nodes that speak this extension know about it: it is a rule of this project, not a standard. How many nodes it takes, and what others can try, is in [`partial-archives`](../partial-archives/how-it-works.md).

## Indexes

An index makes the node find faster, and takes disk:

| Option | For |
| --- | --- |
| `-txindex=1` | any transaction by its hash, with `-prune=0` |
| `-txospenderindex=1` | which transaction spent a coin, and in which block, with `-prune=0`: `gettxspendingprevout` |
| [`-addressindex=1`](explore.md) | any transaction by its hash, the balance and the history of any address, on a node that prunes too |
| `-blockfilterindex=1` | the compact filters of blocks, that light wallets read |
| `-peerblockfilters=1` | giving those filters to other nodes, with `-blockfilterindex=1` |
| `-coinstatsindex=1` | `gettxoutsetinfo muhash` at once and after any block, where a walk of every coin tells the last block only |

`bitcoin2050-cli getindexinfo` says how far each one is. The node above has deleted blocks that `-txindex=1` would read: this one starts in a directory of its own, and keeps them all from the first.

```sh
bitcoin2050-cli -regtest stop
mkdir -p ~/indexed
bitcoin2050d -regtest -datadir="$HOME/indexed" -prune=0 -txindex=1
bitcoin2050-cli -regtest -datadir="$HOME/indexed" getindexinfo
```

```text
...
```

An index that needs a block which the disk no longer gives back stops under it. `getindexinfo` then has `stopped_by`, with the block and why, and the log says what to do; the node itself goes on. After a start without the coins, because their disk was not there, an index waits with `"synced": false` until the node is back at its last block: it loses nothing.

A node that prunes and starts from a snapshot deletes the old blocks as it validates them. `-blockfilterindex=1` and `-coinstatsindex=1` read each one before it goes, when the option is there from the start of that validation: added later, the index lacks the first blocks and stops.

When the disk refuses one of these two indexes on a node that prunes, because it is full for instance, the node stops rather than delete a block that the index has still to read. It stops again at each start until you make room, and the index then goes on from where it was, or leave the option out.
