<!-- title: REST interface of a Bitcoin node: blocks over plain HTTP -->
<!-- description: Read blocks, headers, transactions and the mempool from your Bitcoin node with plain HTTP and no password. The paths, the formats, and who can call it. -->
# REST

To read the chain without a password, there is a simpler door than [JSON-RPC](rpc.md): plain HTTP addresses. It gives public data only, and changes nothing. It is closed until you ask for it:

```sh
bitcoin2050d -regtest -rest=1
```

```sh
curl --silent http://127.0.0.1:18443/rest/blockhashbyheight/0.json
```

```json
{"blockhash":"0f9188f13cb7b2c71f2a335e3a4fc328bf5beb436012afca590b1a11466e2206"}
```

The end of the address chooses the format: `.json` to read, `.hex` for the bytes in text, `.bin` for the bytes. For a program, `.bin` is the shortest:

```sh
first=0f9188f13cb7b2c71f2a335e3a4fc328bf5beb436012afca590b1a11466e2206
curl --silent http://127.0.0.1:18443/rest/headers/$first.hex
curl --silent http://127.0.0.1:18443/rest/block/$first.bin | wc -c
```

```text
0100000000000000000000000000000000000000000000000000000000000000000000003ba3edfd7a7b12b27ac72c3e67768f617fc81bc3888a51323a9fb8aa4b1e5e4adae5494dffff7f2002000000
...285
```

## The addresses

The format goes at the end of each one, as above, and before the `?` when there is one: `/rest/headers/<hash>.hex?count=10`. Those that the table shows with `.json` have no other, and a part of a block has `.hex` and `.bin` only.

| Address | What it gives |
| --- | --- |
| `/rest/chaininfo.json` | where the node is |
| `/rest/blockhashbyheight/<height>` | the hash of a block |
| `/rest/block/<hash>` | a block |
| `/rest/block/notxdetails/<hash>` | a block, its transactions by their hash only |
| `/rest/blockpart/<hash>?offset=<n>&size=<n>` | some bytes of a block: a transaction whose place you know |
| `/rest/headers/<hash>?count=<n>` | headers from this one on: 5, or as many as you say, 2,000 at most |
| `/rest/tx/<txid>` | a transaction: one that waits, or any with `-txindex=1` or [`-addressindex=1`](explore.md) |
| `/rest/getutxos/<txid>-<n>` | whether a coin is unspent, for 15 coins at most; `/rest/getutxos/checkmempool/<txid>-<n>` counts the transactions that wait |
| `/rest/spenttxouts/<hash>` | the coins that a block spent |
| `/rest/mempool/info.json`, `/rest/mempool/contents.json` | the transactions that wait |
| `/rest/blockfilter/basic/<hash>` | the compact filter of a block, with `-blockfilterindex=1` |
| `/rest/blockfilterheaders/basic/<hash>?count=<n>` | the headers of these filters, from this block on |
| `/rest/deploymentinfo.json` | which changes of the rules are active; `/rest/deploymentinfo/<hash>.json` says it at a block |

A pruned node says so when it no longer has the block. With [`-fetcholdblocks=1`](explore.md#a-block-that-the-node-has-deleted), it asks another node for it.

## When it refuses

The answer is a line of text, with an HTTP code: 400 for an address badly written, 404 for what does not exist.

```sh
curl --silent http://127.0.0.1:18443/rest/block/7.json
curl --silent http://127.0.0.1:18443/rest/headers/$first$first.json
curl --silent http://127.0.0.1:18443/rest/blockhashbyheight/7.json
```

```text
Invalid hash: 7
...
Block height out of range
```

## Who can call it

It uses the port of JSON-RPC, on this machine only. A page in your browser can send requests to that port too: it cannot read the answers, but do not turn this on where you do not need it. To offer it to others, put a web server of yours in front: it does not limit who asks, nor how much.
