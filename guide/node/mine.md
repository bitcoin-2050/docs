<!-- title: Mine with your own Bitcoin node: getblocktemplate and socket -->
<!-- description: Connect a pool or a miner to your own Bitcoin node: getblocktemplate and submitblock over JSON-RPC, or the Unix socket that gives a block at once. -->
# Give work to a miner

A miner needs a block to work on: the transactions that pay the most, in a valid order, on top of the last block. Your node prepares it. Your software takes it, adds the transaction that pays you, searches, and sends the block back.

There are two ways. JSON-RPC is what mining software knows. The socket is faster to answer, and says at once when a better block exists.

## Before you mine

- The node must know the last block. On the real network it refuses while it is behind, or without any connection: a block on top of an old one is worth nothing.
- The node does not know your address. The software puts it in the block: check it there, on a small amount first.
- The machines that mine do not speak to a node. Between them, there is a pool software, yours or that of somebody else.

## With JSON-RPC

Ask for a block. `segwit` must be in the request:

```sh
bitcoin2050d -regtest
bitcoin2050-cli -regtest getblocktemplate '{"rules": ["segwit"]}'
```

```json
{
...
  "previousblockhash": "0f9188f13cb7b2c71f2a335e3a4fc328bf5beb436012afca590b1a11466e2206",
  "transactions": [
  ],
...
  "coinbasevalue": 5000000000,
  "longpollid": "...",
  "target": "7fffff0000000000000000000000000000000000000000000000000000000000",
...
  "height": 1,
  "default_witness_commitment": "..."
}
```

- `coinbasevalue`, in satoshis, is all that you may pay yourself: the subsidy and the fees.
- Your first transaction, the one that pays you, must respect three rules, or the block is refused and the reward lost:
  - the script of its input starts with the `height` ([BIP34](https://github.com/bitcoin/bips/blob/master/bip-0034.mediawiki));
  - it has an output of value zero whose script is `default_witness_commitment`;
  - its input then has a witness of one item, 32 bytes of zero ([BIP141](https://github.com/bitcoin/bips/blob/master/bip-0141.mediawiki)).
- `default_witness_commitment` counts for these `transactions`, all of them and in this order. If you take one out, compute it again.
- Ask again with the `longpollid` you received: the node answers as soon as the last block changes, or, after a minute, when the transactions that wait have changed.

Send the block you found with `submitblock`. It prints nothing when the block is accepted, and a reason when it is not. Bytes that are not a block give an error:

```sh
bitcoin2050-cli -regtest submitblock 00
```

```text
error code: -22
error message:
Block decode failed
```

To know whether a block is good before you search, send it to `getblocktemplate` with `"mode": "proposal"`: every rule is checked but the work.

A program on another machine needs a password and a permission: see [JSON-RPC](rpc.md#from-another-machine).

## Work on a block while the node checks it

A block announced by another node takes time to check: the transactions that yours lacks have to come first. On the real network we measured 50 to 1,200 milliseconds. An empty block needs none of it, only the header under it, which your node checks in microseconds: its rules, and the work it cost.

`waitforminingtip` answers at that moment, with all that an empty block needs:

```sh
bitcoin2050-cli -regtest waitforminingtip 1000
```

```json
{
  "previousblockhash": "0f9188f13cb7b2c71f2a335e3a4fc328bf5beb436012afca590b1a11466e2206",
  "checked": true,
  "height": 1,
  "bits": "207fffff",
...
  "coinbasevalue": 5000000000
}
```

- Give it a time to wait, in milliseconds, then the `previousblockhash` and the `checked` that you know: it answers when either changes.
- `"checked": false`: the header is good, the block is still being checked. Give your miners an empty block on it, and wait again.
- `"checked": true` for the same block: it is good. Ask for the whole template with `getblocktemplate`.
- Another block: the one before was refused, or did not come within 4 seconds. Give your miners the new one at once.

What is mined on a refused block is lost, for the time that your miners were on it. A false header costs its author as much work as a real block, so it hardly ever happens. A block that you find meanwhile may be sent with `submitblock`: the node keeps it, and tells the others once the block under it is checked.

## Hear of a block sooner

Until your node hears of a new block, your miners work on an old one. The first of its peers that has the block tells it: with more peers, the first comes sooner.

```sh,no_run
bitcoin2050d -outboundpeers=28
```

- By itself, a node picks and calls eight peers for blocks and payments, and two for blocks alone. This asks for 28, and the same two. You may ask for 8 to 40.
- On our servers, over 31 blocks of the real network, the first of 30 peers told a block at least 135 milliseconds before the first of 10, and the first of 18 at least 76.
- Each of these peers costs about 0.7 MB sent in an hour, and 1.1 MB received at most.
- The first synchronisation is that of any node: those past eight are called once it has the last block, and its whole history if it started from a snapshot.
- It still calls a single node of each group of addresses, so that nobody takes several of these places cheaply.
- `-maxconnections` comes first, and `-connect`, which names your peers, does not go with it.

Each one takes a place that another node lends. If you do not mine, eight are enough. The setting is this node's own: another program does not know it.

## Through the socket

```sh
bitcoin2050-cli -regtest stop
bitcoin2050d -regtest -ipcbind=unix:$HOME/node.sock
```

The node then listens on the file that you name. With `-ipcbind=unix` alone, it is `node.sock`, in the [directory of the network](disk.md). Only programs of the same machine and the same user can connect. Windows has no such socket: ask the node over JSON-RPC there.

The node speaks there the mining interface that Stratum V2 templates use. [A miner for regtest](regtest-miner.md) is a whole program that takes a block, solves it and sends it. For a pool, read [`ipc`](../ipc/README.md): it says how to be told of a better block without asking.

## Which transactions

The node takes those that pay the most for the space they use, with the ones they depend on. To have one taken before the others, yours for instance, make it count for more than it pays, here 10,000 satoshis:

```sh,no_run
bitcoin2050-cli prioritisetransaction <txid> 0 10000
```

It still pays what it paid: only the order of your block changes. `getprioritisedtransactions` lists those you moved, and a negative amount takes back what you added.

`-blockmintxfee=0.00001` leaves out the payments that pay less, in bitcoins for 1,000 vbytes, and `-blockreservedweight` keeps more room for a large first transaction.

`-blockminpaymentage=500` leaves to a later block the payments that came less than 500 milliseconds ago. Other nodes may not have them yet: each one that lacks a payment of your block asks for it before it passes the block on, and the block travels more slowly. You give up the fees of that half second, until the next block. By default, 0, every payment is taken; the most is 60,000. The setting is this node's own: another program does not know it.
