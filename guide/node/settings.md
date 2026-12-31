<!-- title: bitcoin.conf: the settings of your Bitcoin node -->
<!-- description: Where bitcoin.conf goes on Linux, macOS and Windows, how to write it, the settings that matter most in the Bitcoin 2050 node, and what it does with a mistake. -->
# Settings

The node works without any setting. To change one, give it on the command line, or write it in `bitcoin.conf` to keep it.

## Where the file is

The node reads `bitcoin.conf` in its data directory, where it also keeps the chain and the wallets:

| System | Data directory |
| --- | --- |
| macOS | `~/Library/Application Support/Bitcoin-2050` |
| Linux | `~/.bitcoin-2050` |
| Windows | `C:\Users\<you>\AppData\Local\Bitcoin-2050` |

You choose another with `-datadir`. The node does not create that one: make it before. Written in `bitcoin.conf`, `datadir=` does the same: above the sections, in the file of the usual place.

## Try one

A directory apart, for regtest:

```sh
mkdir -p ~/practice
cat > ~/practice/bitcoin.conf <<'end'
# A network of my own.
regtest=1

# Keep every block.
prune=0

[regtest]
rpcport=18443
end
bitcoin2050d -datadir="$HOME/practice"
```

The commands read the same file. Give them the same directory:

```sh
bitcoin2050-cli -datadir="$HOME/practice" getblockchaininfo | grep chain
bitcoin2050-cli -datadir="$HOME/practice" stop
```

```text
  "chain": "regtest",
...
Bitcoin 2050 stopping
```

## How to write it

- One `name=value` on each line, without the dash of the command line. `#` starts a comment.
- `1` turns a setting on, `0` turns it off.
- What stands under `[main]`, `[test]`, `[testnet4]`, `[signet]` or `[regtest]` counts for that network only. `[test]` is testnet3, that of `-testnet`. The ports, the addresses, the peers and the wallets of a test network (`port`, `bind`, `rpcport`, `rpcbind`, `connect`, `addnode`, `wallet`, `walletdir`) must be there: the node does not start when one of them stands above.
- The command line wins over the file.
- `includeconf=other.conf` reads another file as well: what the first says wins.

A name that the file should not have gives a warning in the log. A line that cannot be read stops the start, and the error gives its number.

`-conf=other.conf` reads another file in the place of `bitcoin.conf`. If the data directory has a `bitcoin.conf` too, the node does not start: a password or a limit written there would be left out without a word. Rename that file, or give `-allowignoredconf`. `-noconf` reads no file at all.

The node has a file of its own beside yours, `settings.json`, for what the commands change: the wallets to load at each start. `-settings=other.json` puts it elsewhere, `-nosettings` does without it, and the wallets to load are then those of `-wallet` alone.

## A signet of your own

A signet is a test network under the rules of Bitcoin: a difficulty that adjusts, a reward that halves, and coins that are worth nothing. A script, its *challenge*, names it: every block must satisfy that script. Give one of your own, and you have a network that starts at its first block:

```sh
mkdir -p ~/our-signet
cat > ~/our-signet/bitcoin.conf <<'end'
signet=1

[signet]
# OP_TRUE: any block satisfies it, so that anyone may mine.
signetchallenge=51
end
bitcoin2050d -datadir="$HOME/our-signet"
```

Its first node waits for nobody. A block takes about five million tries at first, a second or so, and `-generate` gives up after one million unless you allow more:

```sh
bitcoin2050-cli -datadir="$HOME/our-signet" createwallet savings
bitcoin2050-cli -datadir="$HOME/our-signet" -generate 1 1000000000 | grep -c blocks
bitcoin2050-cli -datadir="$HOME/our-signet" getblockchaininfo | grep -E '"(chain|blocks|signet_challenge)"'
bitcoin2050-cli -datadir="$HOME/our-signet" stop
```

```text
{
  "name": "savings"
}
1
  "chain": "signet",
  "blocks": 1,
  "signet_challenge": "51",
Bitcoin 2050 stopping
```

Another node joins it with the same challenge, and the address of the first in its file: `addnode=203.0.113.7:38333`. If your network has a name where nodes look for each other, give it to all of them: `signetseednode=seed.example.org`. This node also takes an address of your home or of your class there, such as `192.168.1.20`. Other programs may leave it aside without a word: give those `addnode` instead.

Each signet keeps its data in a directory of its own, here `signet-54d26fbd`. Take the lines away and the same program follows Bitcoin; put them back and your network is where you left it.

To choose the time between two blocks, the reward or the addresses too, [make a chain of your own](your-own-chain.md).

## Those that matter

| You want to | Setting |
| --- | --- |
| keep every block, or more than 550 MiB of them | `-prune=0`, `-prune=5000`: see [History](history.md) |
| use less memory, or more | `-dbcache`, in MiB |
| not be reached from outside | `-listen=0` |
| be reached, without its address being told to others | `-advertise-address=0` |
| go through Tor | `-proxy=127.0.0.1:9050`: see [Go through Tor](tor.md) |
| have peers on I2P or CJDNS | `-i2psam=127.0.0.1:7656`, `-cjdnsreachable`: see [Reach peers on I2P and CJDNS](i2p-cjdns.md) |
| leave the router alone | `-natpmp=0`: see [Your connection](first-start.md#your-connection) |
| have fewer connections | `-maxconnections=20` |
| give a slow node more time to answer a call | `-timeout=20000`, in milliseconds |
| hold less memory for each peer | `-maxreceivebuffer=1000`, `-maxsendbuffer=500`, in thousands of bytes |
| ask the DNS seeds for nodes at each start | `-forcednsseed`, when `-seednode` would be tried first |
| never use the addresses written in the program | `-fixedseeds=0`. The node takes them, once, when nobody else gave it any within a minute |
| hear of a new block sooner | `-outboundpeers=28`: see [Give work to a miner](mine.md#hear-of-a-block-sooner) |
| send less to others | `-maxuploadtarget=5G`, for a day: past it, others get your new blocks, no longer the old ones |
| have its peers in different networks, not only in different ranges of addresses | `-asmap=networks.map`: see [Peers in different networks](#peers-in-different-networks) |
| start without any connection | `-networkactive=0`, then `bitcoin2050-cli setnetworkactive true` |
| talk to one node of yours only | `-connect=192.168.1.5`, `-connect=node.example.com` |
| run the scripts of the old blocks too | `-assumevalid=0`: see [what it takes on trust](first-start.md#what-it-takes-on-trust) |
| begin a private test chain | `-testnet4 -minimumchainwork=0 -connect=0`: without the first option, the node trusts no chain with less work than the public one |
| have your wallet loaded at each start | `-wallet=savings` |
| do without a wallet | `-disablewallet` |
| look up any transaction or any address | `-addressindex=1` from the first start: see [Look into the chain](explore.md) |
| look up transactions only, with every block kept | `-txindex=1`, with `-prune=0` |
| know which transaction spent a coin | `-txospenderindex=1`, with `-prune=0`, then `gettxspendingprevout` |
| have a wallet read the old blocks again in less time | `-blockfilterindex=1`, with `-prune=0`: it opens only those that may have something of it |
| read the blocks it has deleted | `-fetcholdblocks=1`: see [Look into the chain](explore.md) |
| let your programs ask it things | see [JSON-RPC](rpc.md) and [REST](rest.md) |
| let more of them stay connected, or fewer | `-rpcmaxconnections=64`: see [Several programs at once](rpc.md#several-programs-at-once) |
| mine | see [Give work to a miner](mine.md) |
| choose the payments it keeps and relays | `-maxmempool=50`, in megabytes, `-minrelaytxfee=0.00001`, `-datacarrier=0` |
| tell the others of payments faster, or slower | `-txsendrate=30`, for each second |
| rebuild more blocks without asking for their payments | `-blockreconstructionextratxn=1000`: the payments refused or replaced that it keeps in case a block has them |
| take the payments that wait to a node of before 2024 | `-persistmempoolv1`, then `savemempool`: it writes `mempool.dat` in the form that this node reads |
| have the files of the blocks as they are, for a program that reads them | `-blocksxor=0 -block-encoding=raw`, from the first start: otherwise they are compressed, and masked, so that an antivirus does not find in them the signature of a virus that somebody wrote in a block |
| try your program on what miners signal | `-regtest -vbparams=testdummy:0:1800000000`, the start and the end, in seconds since 1970 |
| send a payment without showing that it comes from you | `-privatebroadcast`: see [Go through Tor](tor.md#send-a-payment-without-showing-that-it-comes-from-you) |
| serve an old light wallet of yours | `-peerbloomfilters`, or `-whitelist=bloomfilter@192.168.1.20` for that one alone: see [Light wallets](#light-wallets) |
| take and give blocks alone | `-blocksonly`: see [Blocks alone](#blocks-alone) |
| stop by itself at a height | `-stopatheight=900000`: the blocks that come while it stops are kept too |
| have it read the blocks of its disk, then stop | `-stopafterblockimport` |
| know more about what it does | `-debug=net`, `-debug=mempool` |
| keep those lines for one subject, and leave the others out | `-debug -loglevel=info -loglevel=net:debug` |
| see the subject and the level of every line of the log | `-loglevelalways` |
| know which address each line about a peer is for | `-logips`. The log then holds those of everyone your node talks to |
| find the line of the code that wrote each line of the log | `-logsourcelocations` |
| see what the files of a node are worth after a crash | `-regtest -dbcrashratio=100`: the node stops by itself at one writing of its coins in a hundred, and you start it again. `-dbbatchsize=100000`, in bytes, makes these writings smaller, and more of them |
| study what nodes say to each other | `-capturemessages`: each message goes to `message_capture/`, a folder for each address. It grows without end |
| tell your peers that payments may be reconciled with it (BIP 330) | `-txreconciliation`. It is the first step alone: nothing is reconciled yet, by this node or by others |

What you keep and relay is your choice. The blocks are not: a node with `-datacarrier=0` still accepts a block whose payments carry data, since the rules of the chain allow it.

## Peers in different networks

The node picks its peers far from each other, so that nobody holds them all. Without a map, far means different ranges of addresses. But one company can rent addresses in hundreds of ranges, all announced to the Internet by the same network.

A map says which network announces each address. With `-asmap=networks.map`, found in the folder of the chain unless you give its whole path, no two of the peers that the node picks share a network of this map, whatever their addresses. The node carries no map of its own: take one from people you trust, and compare its hash with theirs. `getnetworkinfo` gives it under `asmap_version`, and `getpeerinfo` gives the number of the network of each peer under `mapped_as`.

Networks change. Once a day, the log says how many of the addresses that the node knows are on the map: when many are not, take a newer one.

## Blocks alone

`-blocksonly` is for a slow or costly connection, or a computer with little memory. The node tells the others that it takes no payment of theirs, and leaves those who send one all the same. It still checks every block, and gives those that it keeps.

Three settings change with it, unless you give them yourself:

| Setting | Why |
| --- | --- |
| `-maxmempool=5` | few payments wait here: yours, and those of the nodes you trust |
| `-walletbroadcast=0` | a payment sent by a node that relays none can only be its own. Your wallet makes it and keeps it: give it to another node, or say `-walletbroadcast=1` |
| `-whitelistrelay=0` | an address of `-whitelist` without a word before it no longer gives `relay` |

What you give to `sendrawtransaction` goes to the others as usual. A node of yours that has the word [`relay`](#trust-some-nodes-more) may still give its payments. `estimatesmartfee` has nothing to learn from, and answers with an error: say what you pay with `fee_rate`, or give `-fallbackfee`.

## Light wallets

A light wallet does not keep the chain. Some give the node a filter of what they own (BIP 37), and hear only of the payments that go through it. `-peerbloomfilters` takes these filters from anyone.

It is off, for two reasons: each block asked for in this way is read and looked through again, so a few strangers can keep your node busy; and a filter tells whoever reads it much of what the wallet owns. Give it to your own wallets only, with `-whitelist=bloomfilter@` and their address. Newer light wallets ask for [the filters of the blocks](history.md) instead, which tell your node much less.

## Trust some nodes more

`-whitelist` names an address, or a network, whose nodes may do more than strangers:

```sh,no_run
bitcoin2050d -whitelist=noban,addr@192.168.1.0/24 -whitebind=mempool@127.0.0.1:8335
```

| Word | What the node may do |
| --- | --- |
| `bloomfilter` | give a filter, as a [light wallet](#light-wallets) does |
| `noban` | break a rule without being left nor kept away, read the old blocks of a node that prunes, and hear of payments at once |
| `download` | read old blocks once `-maxuploadtarget` is spent |
| `relay` | announce as many payments as it likes |
| `forcerelay` | have you tell others again of a payment that you had |
| `mempool` | ask for every payment that waits |
| `addr` | send and ask for as many addresses as it likes |

Without a word before the `@`, an address gives `noban`, `relay` and `mempool`. `out` before the others is for the nodes that you call, `in` for those that call you. `-whitebind` opens one more door, and whoever comes by it has the words you wrote. `getpeerinfo` shows them under `permissions`.

Trust only machines of yours. A node with `noban` that no longer gives the blocks it promised is left all the same, and may come back.

## Test the node

These are for those who measure a node, or try to break it.

| You want to | Setting |
| --- | --- |
| compare the payments that wait with themselves and with the coins | `-checkmempool=1`: after each change; `=100`: once in a hundred. The default on regtest |
| compare the chain and its branches with themselves | `-checkblockindex=1`, the same way. The default on regtest |
| compare the addresses of the peers with their tables | `-checkaddrman=1` |
| run the scripts of every payment again in its block | `-maxsigcachesize=0`: nothing is remembered of those checked before. The default is 32 MiB, of which this node uses a half |
| read the coins of the blocks to come on fewer threads | `-prevoutfetchthreads=4`, or `0` for none. The default is 32 |
| put the files of the coins together before anything else | `-forcecompactdb` |
| write the wallets without waiting for the disk | `-unsafesqlitesync`: faster, and a power cut may lose keys. Never with money |

At the first thing that does not hold, the node stops, and the last line of the log says what it was. When you measure a node on regtest, turn the first two off: `-checkmempool=0 -checkblockindex=0`.

## Run a command of yours

The node can tell your programs what happens. It hands the line to the shell of the system, with what it knows in the place of `%s`:

| When | Setting |
| --- | --- |
| it is ready | `-startupnotify='systemd-notify --ready'` |
| the best block changes, once the first download is over | `-blocknotify='/usr/local/bin/new-block %s'`: the hash of the block |
| a payment of a wallet comes, or a block takes it | `-walletnotify='/usr/local/bin/payment %s %w'`: the payment, and the wallet; `%b` and `%h` are its block and the height |
| it warns of something about its chain | `-alertnotify='/usr/local/bin/tell-me %s'`: the sentence, between quotes |
| it stops | `-shutdownnotify='/usr/local/bin/goodbye'`: the node waits for its end |

```sh
bitcoin2050d -regtest -blocknotify="echo %s >> $HOME/blocks"
bitcoin2050-cli -regtest generatetoaddress 1 bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080
sleep 1
wc -l < ~/blocks
bitcoin2050-cli -regtest stop
```

```text
[
  "..."
]
...1
Bitcoin 2050 stopping
```

For more than a few blocks a minute, or for a program that must miss nothing, [listen to ZeroMQ](news.md).

`bitcoin2050d -help` gives them all, each with what it does when you say nothing.
