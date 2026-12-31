<!-- title: Address index on a pruned Bitcoin node: balance and history -->
<!-- description: Balance and history of any address, any transaction by its hash and any block since 2009, from a Bitcoin node that deletes its old blocks. -->
# Look into the chain

A block explorer shows any block, any transaction and any address. The usual way to have one at home is to keep every block, then an index beside them. This node answers without the blocks: it keeps an index, and asks another node again for the block that you want to read.

## Any address, any transaction

Start the node with the index from its first day:

```sh,no_run
bitcoin2050d -addressindex=1
```

It reads each block once, as it validates it, and writes down where each transaction is, its fee, and what each address received and sent in that block. Then the block may go. On regtest:

```sh
bitcoin2050d -regtest -addressindex=1
bitcoin2050-cli -regtest createwallet savings
bitcoin2050-cli -regtest -generate 101 > /dev/null
shop=$(bitcoin2050-cli -regtest getnewaddress)
payment=$(bitcoin2050-cli -regtest -named sendtoaddress address=$shop amount=1.5 fee_rate=10)
bitcoin2050-cli -regtest -generate 1 > /dev/null
bitcoin2050-cli -regtest getaddressbalance $shop | grep -E 'balance|received|sent|block_count'
```

```text
{
  "name": "savings"
}
  "balance": 1.50000000,
  "received": 1.50000000,
  "sent": 0.00000000,
  "block_count": 1,
```

`getaddresshistory` lists the blocks where the address received or sent, the last one first:

```sh
bitcoin2050-cli -regtest getaddresshistory $shop | tail -10
```

```text
  "blocks": [
    {
      "height": 102,
      "blockhash": "...",
      "time": ...,
      "received": 1.50000000,
      "sent": 0.00000000
    }
  ]
}
```

It gives 25 blocks at a time, or as many as you say, 1,000 at most. When there are more, the answer ends with `next_before_height`: give it back as the third argument for the next page. An address with millions of movements is no trouble: only the page asked for is read.

`getaddresstransactions` gives the transactions of one of these blocks that paid the address or spent from it, with what each one received and sent:

```sh
bitcoin2050-cli -regtest getaddresstransactions $shop 102 | grep -E 'received|inputs|sent'
bitcoin2050-cli -regtest getrawtransaction $payment 1 | grep confirmations
bitcoin2050-cli -regtest gettransactionheights $payment | grep -A 1 -E 'heights|fees'
```

```text
      "received": 1.50000000,
      "inputs": 0,
      "sent": 0.00000000
  "confirmations": 1,
  "heights": [
    102
--
  "fees": [
    0.0000...
```

- `getrawtransaction` and [`/rest/tx`](rest.md) find any transaction by its hash alone. The node asks another one for its block when it has deleted it.
- `gettransactionheights` says in which block a transaction is and what fee it paid, without reading the block.
- `getblockplace` says whether a block is here, before you ask for it: `kept`, `asked_again` for one that came back, or `absent`.
- Coins sent to a bare key have no address: give the script in hex in its place.
- What waits in the mempool is not counted.

## What the index needs

It must see every block. Ask for it on a node that keeps them all (`-prune=0`), and it reads them behind it, while the node works. A node that prunes has deleted what the index would read, so it refuses to start, removes nothing, and gives the command that starts the chain again. The same goes for a start from a [snapshot](first-start.md#start-from-a-snapshot).

If the index is stopped for a while, start it again within the 550 MiB of blocks that the node keeps, two days or so: it catches up. Later, it needs the chain again.

## A block that the node has deleted

A pruned node does not have the block of 2009 that you ask for. It has its header, though, and so it knows its hash: it can ask another node for the block, and see that it is the right one. The index turns this on. Without the index, start the node with:

```sh,no_run
bitcoin2050d -fetcholdblocks=1
bitcoin2050-cli getblock $(bitcoin2050-cli getblockhash 170)
```

The first call takes a moment, the time for a peer to send the block. The next ones are immediate: the blocks brought back are kept in a place of their own, 1 GiB unless you say otherwise with `-oldblockspace`, in MiB. The one unread for the longest goes first.

The node stays polite with those who serve it: four requests at a time, one for each peer, sixty a minute. A peer that sends another block is disconnected, and another one is asked. When nobody answers in twenty seconds, the call says why.

Without either option, nothing is asked for you. You name the block and the peer yourself, by its number in `getpeerinfo`:

```sh,no_run
bitcoin2050-cli getblockfrompeer 00000000d1145790a8694403d4063f323d499e655c83426834d4ce2f8dd4a2ee 7
```

It answers `{}` at once. The block comes a little later, and `getblock` then has it.

## The coins of an address, without an index

`scantxoutset` reads every coin that exists and gives those of an address. It takes neither a wallet, nor an index, nor an old block, and says nothing of what was spent. On the real network, it takes a minute or so.

```sh
address=$(bitcoin2050-cli -regtest -generate 1 | grep address | cut -d '"' -f 4)
bitcoin2050-cli -regtest scantxoutset start "[\"addr($address)\"]" | grep -E 'success|height|amount'
```

```text
  "success": true,
  "height": 103,
      "amount": 50.00000000,
      "height": 103,
  "total_amount": 50.00000000
```

What is looked for is written as a descriptor: `addr(...)` for an address, `wpkh(xpub...)` for a whole wallet, `raw(...)` for a script in hex. `getdescriptorinfo` checks one and gives its checksum, `deriveaddresses` lists its addresses, and `scantxoutset status` says how far a scan is.

## The payments of an address in some blocks

With `-blockfilterindex=1`, `scanblocks` says in which blocks a script may appear, and `getdescriptoractivity` what it received and spent there:

```sh
bitcoin2050-cli -regtest stop
bitcoin2050d -regtest -blockfilterindex=1
until bitcoin2050-cli -regtest getindexinfo | grep -q '"synced": true'; do sleep 1; done
bitcoin2050-cli -regtest scanblocks start "[\"addr($address)\"]" 1 103 | grep -c '^    "'
block=$(bitcoin2050-cli -regtest getblockhash 103)
bitcoin2050-cli -regtest getdescriptoractivity "[\"$block\"]" "[\"addr($address)\"]" | grep -E 'receive|amount'
```

```text
Bitcoin 2050 stopping
1
      "type": "receive",
      "amount": 50.00000000,
```

The first start with this option reads every block. Until then `scanblocks` refuses to look at a block not read yet, rather than leave it out: `getindexinfo` says when it is done.

What an address spent is read in the undo data of the block, which goes with the block when the node deletes it.

## The proof that a payment is in a block

`gettxoutproof` makes a proof of a few hundred bytes. Whoever has the headers can check it, without the block:

```sh
txid=$(bitcoin2050-cli -regtest getblock $block | grep -A 1 '"tx"' | tail -1 | tr -d ' ",')
proof=$(bitcoin2050-cli -regtest gettxoutproof "[\"$txid\"]" $block)
bitcoin2050-cli -regtest verifytxoutproof $proof | grep -c $txid
```

```text
1
```

Without the block's hash, the node finds it as long as the payment has a coin that nobody spent, or with `-addressindex=1` or `-txindex=1`.

## Payments that wait

`getmempoolancestors` and `getmempooldescendants` give the payments that a waiting one depends on, and those that depend on it. `getmempoolcluster` gives the whole group, in the order a miner would take it. `gettxspendingprevout` says which waiting payment spends a coin.

## Wait for a block

A program that waits for a height does not need to ask again and again:

```sh
bitcoin2050-cli -regtest waitforblockheight 103 1000 | grep height
bitcoin2050-cli -regtest getnetworkhashps
```

```text
  "height": 103
...
```

`waitforblock` waits for one block by its hash. The last number is how long to wait, in milliseconds; without it, there is no limit.
