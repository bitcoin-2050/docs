<!-- title: Bitcoin 2050, a full Bitcoin node written in Rust -->
<!-- description: What the Bitcoin 2050 node does for you: it checks every block itself, keeps a wallet, serves miners and programs, in less than 10 GB of disk. -->
# The node

A Bitcoin node is a program that receives every block, checks it, and refuses the false ones. With your own, you ask nobody whether a payment is good. Bitcoin 2050 is such a node, written in Rust. It also keeps a wallet, gives work to miners and answers your programs.

On the real network, it keeps the recent blocks only: it takes up to 15 GB of disk while it checks the chain, and less than 10 GB afterwards. On a test network, it keeps every block unless you say otherwise.

**Version 1.0.0 is its first release.** What it does not do yet, and what it does differently, is on [one page](not-yet.md), and [how to keep a wallet safe](wallet-safety.md) on another.

## Install

You build it from its source, with one command: see [Build it and run it](run-it.md). It runs on Linux, macOS and Windows. With [Docker or Kubernetes](docker.md), there is nothing to build.

## What you can do

| You want to | Read |
| --- | --- |
| try it now, without downloading the chain | [Build it and run it](run-it.md) |
| follow the real network | [The first start](first-start.md) |
| run it in a container, or on a Raspberry Pi | [Docker and Kubernetes](docker.md) |
| change a setting, or know what is on your disk | [Settings](settings.md), [What it keeps on the disk](disk.md) |
| hide where your node is | [Go through Tor](tor.md) |
| have peers on other networks than the internet | [Reach peers on I2P and CJDNS](i2p-cjdns.md) |
| receive and send bitcoins | [The wallet](wallet.md), then [Keep your wallet safe](wallet-safety.md) |
| know who paid you, and sign a message | [Who paid you](payments.md) |
| keep the keys on a machine without a network, or share a wallet | [Sign somewhere else](psbt.md) |
| keep the keys in a device | [A hardware wallet](hardware-wallet.md) |
| add a key, or a kind of address | [The keys behind your addresses](wallet-keys.md) |
| choose the coins and the outputs yourself | [A transaction by hand](raw-transactions.md) |
| mine | [Give work to a miner](mine.md), [A miner for regtest](regtest-miner.md), [Hear about new blocks](news.md) |
| be told when it stops or falls behind | [Watch the node](watch.md) |
| write a program that asks it things | [JSON-RPC](rpc.md), [REST](rest.md) |
| keep all the old blocks, or a part | [History, pruning and archives](history.md) |

If it refuses to start, see [When something goes wrong](trouble.md).

## The programs

| Program | For |
| --- | --- |
| `bitcoin2050d` | the node |
| `bitcoin2050-cli` | ask it something from the command line |
| `bitcoin2050-wallet` | work on a wallet file while the node is stopped |
| `bitcoin2050-tx` | make or change a transaction by hand |
| `bitcoin2050-util` | small tools that need no node |
| `bitcoin2050` | one name for them all: `bitcoin2050 node`, `bitcoin2050 rpc`, `bitcoin2050 wallet`, `bitcoin2050 tx`, `bitcoin2050 util` |

## Limits

There is no window to click on: everything is done from a terminal. What else is not there, or is done differently, is on [a page of its own](not-yet.md).

## The rest

- The rules, the storage and the network code are libraries of their own: [How they fit together](../together.md).
- The code is on [GitHub](https://github.com/bitcoin-2050/node), under the AGPL-3.0 or later.
