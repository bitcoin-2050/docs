<!-- title: What a Bitcoin node keeps on disk, file by file -->
<!-- description: Every file and directory of the Bitcoin 2050 node: blocks, coins, wallets, log. Which to save, which to keep secret, and which you may delete. -->
# What it keeps on the disk

Everything is in the [data directory](settings.md#where-the-file-is). The real network is at its top, and each test network has a directory of its own in it: `testnet3`, `testnet4`, `signet`, `regtest`, and `signet-` with eight letters and digits for [a signet of your own](settings.md#a-signet-of-your-own). Look at a node that has just started:

```sh
mkdir -p ~/practice
bitcoin2050d -regtest -datadir="$HOME/practice"
bitcoin2050-cli -regtest -datadir="$HOME/practice" createwallet savings
bitcoin2050-cli -regtest -datadir="$HOME/practice" stop
ls ~/practice/regtest
ls ~/practice/regtest/wallets
```

```text
{
  "name": "savings"
}
Bitcoin 2050 stopping
banlist.json
blocks
debug.log
fees
mempool.dat
peers.dat
segwit-height
settings.json
utxo-set.bin
wallets
savings
```

There is `anchors.dat` too, unless you named the peers of the node with `-connect`.

| Name | What it is | If you delete it, the node stopped |
| --- | --- | --- |
| `wallets/` | your wallets, one directory each | **your coins are lost**, unless you have a copy |
| `blocks/` | the blocks kept, with what it takes to undo them | with `chainstate/`: the node starts again from nothing |
| `chainstate/` | every coin that exists | the same |
| `utxo-set.bin` | the same coins in one file: on regtest, or with `-utxo-state=memory`. A testnet4 directory that has it goes on with it | the same |
| `chainstate.chain` | the name of the chain that `chainstate/` is of | it does not start, and says which word to write there again |
| `chainstate.snapshot`, then `chainstate.base` | the block of the snapshot that it started from: before its history is checked, then after | leave them: they go with `chainstate/` |
| `chainstate.former` | which form of its coins the node had before you tried the other one with `-utxo-state`. Without the option, it is back on it: remove `utxo-set.bin`, or `chainstate/`, to keep the other for good | with both forms there and no option, it takes the usual one of its network |
| `segwit-height` | on regtest, the height from which the witnesses of its blocks were checked | it takes the height that its options give now |
| `background/` | the coins of the past, while it checks the history under a snapshot | the same |
| `history-counts` | how many transactions each old block has, after a start from a snapshot | the old blocks no longer say it |
| `blocks-kept.dat` | blocks that it received ahead of their turn before it stopped | it asks for them again |
| `invalidated-blocks.json` | the blocks that you refused with `invalidateblock` | it still refuses them, until `reconsiderblock` |
| `settings.json` | the wallets to load when it starts | load them yourself, with `loadwallet` |
| `mempool.dat` | the transactions that wait for a block | it hears about them again |
| `peers.dat` | the nodes it knows | it finds others |
| `anchors.dat` | two of the nodes it was connected to when it stopped, called first at the next start | it calls others |
| `banlist.json` | the addresses that you banned with `setban` | they may call it again |
| `onion_v3_private_key` | the key of its onion service, with [Tor](tor.md) | it gets another address |
| `i2p_private_key` | the key of its address on [I2P](i2p-cjdns.md#i2p) | the same |
| `fees/` | what it learned about fees | it learns again |
| `indexes/` | the indexes you asked for | it makes them again; that of the [addresses](explore.md#what-the-index-needs) needs the whole chain again on a node that prunes |
| `old-blocks/` | the deleted blocks that it [got back](explore.md#a-block-that-the-node-has-deleted) | it asks for them again |
| `debug.log` | its log | nothing |
| `.cookie` | the password of the commands, new at each start | it is made again |
| `bitcoin2050d.pid`, `.lock` | its number while it runs, and what keeps a second node away | they are made again |
| `node.sock` | the socket for miners, with `-ipcbind`; it stays when the node stops, and nobody answers there | it is made again |

## What to save

The wallets, and nothing else: see [Keep your wallet safe](wallet-safety.md). The chain can always be downloaded again.

## Copy a node

A copy of the directory saves another computer the whole download. **Stop the node first**, then copy, then start both:

```sh
cp -R ~/practice ~/practice-copy
rm -r ~/practice-copy/regtest/wallets
bitcoin2050d -regtest -datadir="$HOME/practice-copy"
bitcoin2050-cli -regtest -datadir="$HOME/practice-copy" getblockcount
bitcoin2050-cli -regtest -datadir="$HOME/practice-copy" stop
```

```text
0
Bitcoin 2050 stopping
```

A node that runs writes and deletes files all the time. A copy made meanwhile can miss one that it needs, and the program that copies does not always say so. The node checks its files when it starts, and refuses such a copy: `The coins in … are not whole`. Stop the first node, and copy its directory again.

Leave `wallets/`, `onion_v3_private_key` and `i2p_private_key` out of the copy: the coins stay in one place, and each node has its own address.

## What to keep secret

`wallets/` and `.cookie`. Who can read the cookie can order the node to send your coins. On Linux and macOS, the node creates its files so that only your user can read them. On Windows, a file has the permissions of its folder: leave the data directory in its usual place, inside your own profile, or look at who may read the folder that you choose.

## One node for each directory

Two nodes cannot use the same directory: the second one refuses to start. Give it another with `-datadir`, and other ports: `-rpcport` for the commands, and `-port` for the peers, or `-listen=0`.
