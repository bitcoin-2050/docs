<!-- title: ZMQ notifications of a Bitcoin node: blocks and transactions -->
<!-- description: Let your Bitcoin node tell your program about each new block and transaction over ZeroMQ, without asking again and again, and know when one was lost. -->
# Hear about new blocks

A program that asks the node every second learns late, and asks for nothing most of the time. With ZeroMQ, the node tells it: a message when the last block changes, once the first download is over, and one for each transaction.

```sh
bitcoin2050d -regtest -zmqpubhashblock=tcp://127.0.0.1:28332 -zmqpubrawtx=tcp://127.0.0.1:28332
bitcoin2050-cli -regtest getzmqnotifications
```

```json
[
  {
    "type": "pubhashblock",
    "address": "tcp://127.0.0.1:28332",
    "hwm": 1000
  },
  {
    "type": "pubrawtx",
    "address": "tcp://127.0.0.1:28332",
    "hwm": 1000
  }
]
```

| Option | What each message holds |
| --- | --- |
| `-zmqpubhashblock` | the hash of the new last block |
| `-zmqpubrawblock` | the block itself |
| `-zmqpubhashtx` | the hash of a transaction, when it arrives and when it enters a block |
| `-zmqpubrawtx` | the transaction itself |
| `-zmqpubsequence` | every block and transaction that comes or goes, in order |

Each may be given several times: every address has its messages. Any ZeroMQ library can listen. In Rust and without libzmq, [Hear about each new block](../zmtp/hear-about-blocks.md) is a whole program.

## Where the node listens

| Address | Who can listen |
| --- | --- |
| `tcp://127.0.0.1:28332`, `tcp://[::1]:28332` | the programs of this computer |
| `unix:/run/user/1000/news.sock` | the programs of the same user, on macOS and Linux. They call it `ipc:///run/user/1000/news.sock` |
| `tcp://192.168.1.5:28332`, `tcp://eth0:28332` | whoever reaches this address, or this network card on Linux |
| `tcp://*:28332` | whoever reaches this computer over IPv4; `tcp://[::]:28332`, over IPv6 too |

The folder of a Unix socket must exist. If the node was killed, its next start takes the same file again. It never replaces a file of another kind, nor the socket of a program that still answers.

When the node cannot listen at one of its addresses, it starts all the same and publishes nothing, at any of them. Ask `getzmqnotifications`: an empty list means that nothing is published, and `debug.log` says why. Only an address without a port, like `tcp://127.0.0.1`, stops the start.

## What to know

- **A message can be lost.** When your program is too slow, the node drops what it cannot keep: beyond 1,000 messages, or what `-zmqpubhashblockhwm` says. With 0 it keeps them all, as long as there is memory. Each topic has a counter. If it jumps, ask the node what happened.
- **There is no password, and nothing is encrypted.** On an address that other computers reach, let your firewall choose which ones. An address serves 64 subscribers at a time: strangers could take every place. The log reminds you of it at each start.
- **A message is only news.** Ask the node before you act on it.

For mining, prefer [the socket](mine.md#through-the-socket): it gives the new block to work on, not only the news.
