<!-- title: Build and run a Bitcoin node in Rust with one command -->
<!-- description: Build the Bitcoin 2050 node from its source, start it on regtest, a private network on your own machine, ask it something, and stop it. -->
# Build it and run it

You need Rust 1.100 or later, Git and a C compiler. Get the source:

```sh,no_run
git clone https://github.com/bitcoin-2050/node
cd node
```

Then one command builds the node and starts it. Try it first on regtest: a network of your own, on your machine, where nobody else is and coins are worth nothing. There is no chain to download.

```sh,no_run
cargo run --release --bin bitcoin2050d -- -regtest
```

It writes its log in the terminal and stays there. To stop it, type Ctrl-C.

## Put the programs within reach

The rest of this guide calls the programs by their name. Build them all, and tell your shell where they are:

```sh,no_run
cargo build --release
export PATH="$PWD/target/release:$PATH"
```

## On Windows

The installer of Rust asks for the C++ build tools of Visual Studio, which are the C compiler too. The commands of this page are the same in PowerShell, but for `export`: there, add the whole path of `target\release` to `$env:Path`.

Stop the node with Ctrl-C there too, before you close its window: closed first, the window ends the node as a power cut does. It then starts again from what it had written.

## Start it, ask it something, stop it

In one terminal:

```sh
bitcoin2050d -regtest
```

In another:

```sh
bitcoin2050-cli -regtest getblockchaininfo
```

```json
{
  "chain": "regtest",
  "blocks": 0,
  "headers": 0,
  "bestblockhash": "0f9188f13cb7b2c71f2a335e3a4fc328bf5beb436012afca590b1a11466e2206",
...
}
```

The chain has one block, the first, at height 0. `bitcoin2050-cli -regtest help` lists what you can ask, and `help` followed by a command explains it:

```sh
bitcoin2050-cli -regtest help getblockhash
```

```text
getblockhash height
...
```

On regtest, time is yours as well. A program that must do something once a day does not have to wait for tomorrow:

```sh
bitcoin2050-cli -regtest setmocktime 2000000000
bitcoin2050-cli -regtest getblocktemplate '{"rules": ["segwit"]}' | grep curtime
bitcoin2050-cli -regtest setmocktime 0
```

```text
  "curtime": 2000000000,
```

The clock stands still at the second you gave, until you give another one, or `0` to go back to the real time. What the node does from time to time counts the jump as time gone by: two minutes forward, and the ping that it sends to its peers every two minutes leaves at once.

A chain sometimes takes back its last blocks, for a longer one. Regtest is the place to see what your program does then. Mine three blocks, and refuse the second:

```sh
bitcoin2050-cli -regtest generatetoaddress 3 bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080
second=$(bitcoin2050-cli -regtest getblockhash 2)
bitcoin2050-cli -regtest invalidateblock "$second"
bitcoin2050-cli -regtest getblockcount
```

```text
[
  "...",
  "...",
  "..."
]
1
```

The third left with it, and the payments of both wait for the next block. (Refuse more than ten blocks at once, and only those of the last ten come back.) `getchaintips` still lists the chain that you refused, as `invalid`. The node refuses this block until you say otherwise, even after a restart:

```sh
bitcoin2050-cli -regtest reconsiderblock "$second"
bitcoin2050-cli -regtest getblockcount
```

```text
3
```

`preciousblock` settles which of two chains of the same length the node follows. On the real network, leave these commands alone: a node that refuses a block that the others accept is alone.

Then stop the node. It writes what it holds in memory and leaves:

```sh
bitcoin2050-cli -regtest stop
```

```text
Bitcoin 2050 stopping
```

## Without `-regtest`

The same commands without `-regtest` are for the real network. The node then starts to download the chain: read [The first start](first-start.md) before.

There are three public networks to practise on, whose coins are worth nothing: `-testnet4`, `-signet`, and the older `-testnet`. That last one, testnet3, is at its end, and an upcoming release will no longer follow it: for something new, take testnet4.
