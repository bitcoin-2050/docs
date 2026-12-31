<!-- title: Make a Bitcoin chain of your own, from its first block -->
<!-- description: One command makes a chain of your own: its first block, its rhythm, its reward, its addresses. For tests and lessons: its coins are worth nothing. -->
# Make a chain of your own

A chain that starts at its first block, on your computers alone: to try a pool with real blocks, to teach how a difficulty moves, to see in an afternoon what takes Bitcoin years. **Its coins are worth nothing**, and nobody but you is on it.

If the rules of Bitcoin suit you as they are, and other nodes must follow the chain too, take [a signet of your own](settings.md#a-signet-of-your-own): two lines are enough. Here you choose the time between two blocks, the reward, the addresses, and only this node knows the chain.

## Make it

One command writes a file, `our-town.chain`. It takes a second or two: it finds the first block.

```sh
cd ~
bitcoin2050-util newchain our-town
```

```text
The chain our-town is described by ...
Its first block is ...
Its coins are worth nothing: it is a chain of your own.
...
```

The rest of the answer is the commands that follow. Everything is in this file, and every node of the chain needs it. Look at it:

```sh
grep -E '^(name|seconds|blocks|reward|port|address_start)' our-town.chain
```

```text
name=our-town
seconds_between_blocks=600
blocks_between_adjustments=2016
reward=50.00000000
blocks_between_halvings=210000
port=...
address_start=ourtown
```

## Start it, and mine

Give the file its place in a data directory of its own, and name it in `bitcoin.conf`:

```sh
mkdir -p ~/our-town
mv our-town.chain ~/our-town/
echo 'chainfile=our-town.chain' > ~/our-town/bitcoin.conf
bitcoin2050d -datadir="$HOME/our-town"
```

The first node waits for nobody. A block takes about five million tries at first, and `-generate` gives up after one million unless you allow more:

```sh
bitcoin2050-cli -datadir="$HOME/our-town" createwallet savings
bitcoin2050-cli -datadir="$HOME/our-town" -generate 2 1000000000 | grep -c blocks
bitcoin2050-cli -datadir="$HOME/our-town" getblockchaininfo | grep -E '"(chain|blocks)"'
bitcoin2050-cli -datadir="$HOME/our-town" getnewaddress | cut -c1-8
bitcoin2050-cli -datadir="$HOME/our-town" stop
```

```text
{
  "name": "savings"
}
1
  "chain": "our-town",
  "blocks": 2,
ourtown1
Bitcoin 2050 stopping
```

An address begins with the name of your chain: nobody can take it for one of Bitcoin, and this node refuses those of Bitcoin here.

## Another computer

Copy the file there, and give the address of the first one:

```sh,no_run
bitcoin2050d -datadir="$HOME/our-town" -addnode=203.0.113.7:<the port of the file>
```

Or write that address once in the file, `seed=203.0.113.7`, before you copy it: whoever has the file finds the chain, without `-addnode`. An address of your home or of your class, such as `192.168.1.20`, does as well. This line changes nothing of the chain, and there may be several. The node it names looks for another one for ten seconds, then begins the chain: until then, it answers that it is synchronizing.

The two files must say the same of the blocks. If one number differs, they are two chains: the nodes take nothing from each other, and each writes why in its log.

```text
[warning] peer=0 at 203.0.113.7:20001 is not on this chain: ... All the nodes of a chain have the same file (-chainfile)
```

## Choose its numbers

Each line of the file has an option, before the word `newchain`. A chain for an afternoon: a block every eight seconds, a difficulty that adjusts every sixty blocks, ten coins a block, halved every thousand:

```sh
bitcoin2050-util -secondsbetweenblocks=8 -blocksbetweenadjustments=60 -reward=10 -blocksbetweenhalvings=1000 newchain fast-town > /dev/null
grep -E '^(seconds|blocks|reward)' fast-town.chain
rm fast-town.chain
```

```text
seconds_between_blocks=8
blocks_between_adjustments=60
reward=10.00000000
blocks_between_halvings=1000
```

| Option | What it sets | Without it |
| --- | --- | --- |
| `-secondsbetweenblocks` | the time between two blocks that the difficulty aims at | 600 |
| `-blocksbetweenadjustments` | how many blocks keep the same difficulty | 2016 |
| `-firstbits` | the first difficulty, the lowest there will be, as a header writes it | `1e0377ae`, about five million tries |
| `-reward` | the coins of the first blocks | 50 |
| `-blocksbetweenhalvings` | how many blocks before the reward is halved | 210000 |
| `-genesismessage` | what the first block says | The first block of *name* |
| `-addressstart` | the letters that begin an address | those of the name |
| `-port`, `-rpcport` | where the nodes listen, and take commands | drawn from the name |
| `-output` | the file to write | *name*`.chain`, here |

Choose before the first start. Later, another time between two blocks, another number of blocks between two adjustments or two halvings makes another chain, which begins again at its first block, in a directory of its own. Put the number back, and the first chain is where you left it. The reward, the first difficulty and the first message are in the first block itself: change one in the file, and the node refuses to start. The ports and the letters of the addresses may change, and the chain goes on.

Every other rule is that of Bitcoin, from the first block on: SegWit, Taproot, the size of a block, the checks of a script.

## What it cannot be

The file is refused, with the reason, when the chain would pass for one that exists: the name, the ports, the first letters of an address, or the first bytes of a message of Bitcoin or of its test networks. So is a chain that could not go on: no time between two blocks, more than 21 million coins, a difficulty that no adjustment could follow.

```sh
bitcoin2050-util newchain bitcoin 2>&1 || true
```

```text
`bitcoin` is the name of a chain that exists already
```

## Start again from the first block

Stop the node, then remove the directory of the chain, and nothing else. It has the name of the chain and eight more characters, `our-town-…`, beside your `bitcoin.conf`. The next start begins at the first block again. The wallets of the chain are in that directory: they go with it.
