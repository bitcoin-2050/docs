<!-- title: What the Bitcoin 2050 node does not do yet, or does differently -->
<!-- description: The options that change nothing in the Bitcoin 2050 node, what it does not have around it, and what it does in another way: files, wallets, words of the log. -->
# Not there yet, or done differently

The node has every command and every option of the software that you may come from. What follows is what works in another way, or not at all.

## Options that change nothing

The node takes these and they change nothing, which its log says at the start: `-checkpoints`, `-limitancestorsize`, `-limitdescendantsize`, `-walletcrosschain`, and those of a window, such as `-lang`, `-min` and `-splash`. The command line refuses an option that it does not know, and [`bitcoin.conf`](settings.md) only gives a warning in the log.

## What is around

- No window: it is a program for the terminal.
- On Windows, no Unix socket: a miner asks it over [JSON-RPC](mine.md), and `-ipcbind` is refused. With an address `unix:` for the [ZeroMQ messages](news.md), nothing is published, or the node does not start: give one that begins with `tcp://`.
- On Windows, `-daemon` is refused too: [let the system start it](first-start.md#leave-it-running).

## Files of its own

- The blocks, the coins, the list of the peers and the wallets are in [files of its own](disk.md). A program that reads the `blk` files or the coins of a node on the disk finds none here: let it ask over [JSON-RPC](rpc.md) or [REST](rest.md).
- **It does not open the wallet file of another node**, and says `this is a wallet of another node: dump it with the tool that made it, then import the dump`. Write the text file with that tool, then make a wallet of it: `bitcoin2050-wallet -wallet=mine -dumpfile="$HOME/wallet.txt" createfromdump`. The file has your keys in clear: delete it after. A wallet of before the descriptors [becomes a new one](wallet-safety.md#a-wallet-of-before-the-descriptors) without that step.
- [A signet of your own](settings.md#a-signet-of-your-own) has a directory of its own, so that two of them never mix.
- A block takes less room, so a file has more of them, and a node that prunes may keep a few more than you expect.

## Done in another way

- **The sentences** of the log, of the start and of some errors are its own. A script that looks for one of them has to be changed: let it read the codes of the errors, or the answers.
- **A block that you refuse** stays refused, even if the node is killed right after. A block that the node refused by itself is not kept, so you cannot read it back.
- **A height is told**, while the node downloads the chain or goes through its blocks again with `-reindex`, once the coins under it are safe on the disk. That can be ten minutes later. Once it follows the network, it tells each block at once: after a power cut, it starts from the state that it last wrote, which it does about every hour, and asks its peers for the blocks that came since.
- **A clock that is years behind** stops the node at its start, when its last block is ahead of it: set the clock, and nothing is lost. While it runs, a long branch that looks too far in the future is given up, the log says why, and the node goes on.
- **A peer that holds up the download**: the node first asks others for the block, and leaves that peer only when the block still does not come.
- **Many calls sent at once on one connection** are read one at a time, each once the one before has its answer.
- **A signing device** that gives back another payment than the one that it was given [is refused](hardware-wallet.md).
- **A private key** in a descriptor that is refused is not repeated in the error, where a log or a screen would keep it.
- **The directory of `-debuglogfile`** is made when it is not there.

This page is checked against the program: a command that arrives must leave it.
