<!-- title: Bitcoin node will not start or sync: errors and what to do -->
<!-- description: The errors of the Bitcoin 2050 node when it starts, syncs or loads a wallet, what each one means, and what to do. Damaged files, ports, passwords. -->
# When something goes wrong

The node says why it stops, on its last line. The same line is at the end of `debug.log`, in the [directory of the network](disk.md). When another node uses that directory, the log there is that node's, and the line is on the screen alone.

**Before you delete anything, copy `wallets/`.** Everything else can be downloaded again.

## It does not start

| It says | What to do |
| --- | --- |
| `another program already listens on …` | a node already runs, or another program holds the port, on one of the two addresses of this computer. [Your commands would go to it](rpc.md#when-another-program-holds-the-port). Stop it, or choose another with `-rpcport`, for the node and for the commands |
| `unable to bind to … on this computer` | another node has the port for the peers. Stop it, or give this one its own with `-port`, or `-listen=0` |
| `Cannot obtain a lock on directory` | another node uses this directory. Stop it, or give this one its own `-datadir` |
| `Specified data directory … does not exist` | create it: the node does not, in case you mistyped the name |
| `Invalid parameter` | no option has this name: `bitcoin2050d -help` lists them |
| `Error reading configuration file` | correct the line it names in `bitcoin.conf` |
| `Prune mode is incompatible with -txindex`, or `-txospenderindex` | an index of every transaction needs every block: add `-prune=0` |
| `-addressindex reads each block once` | the node has deleted blocks that this index needs. It has removed nothing: [the choice is yours](explore.md#what-the-index-needs) |
| `a block which appears to be from the future` | the clock of this computer is behind its last block. Set it right, and start again: nothing is lost |
| `exceeded maximum socket path length` | the system wants a short name for a socket: `-ipcbind=unix:/tmp/node.sock` |

```sh
bitcoin2050d -regtest -datadir="$HOME/nowhere"
```

```text
Error: Specified data directory "..." does not exist.
```

```sh
bitcoin2050d -regtest -prune=550 -txindex=1
```

```text
Error: Prune mode is incompatible with -txindex.
```

```sh
mkdir -p ~/practice
printf 'regtest=1\n-prune=550\n' > ~/practice/bitcoin.conf
bitcoin2050d -datadir="$HOME/practice"
```

```text
Error: Error reading configuration file: parse error on line 2: -prune=550, options in configuration file must be specified without leading -...
```

## Its files are damaged

After a power cut, the node goes back to the last state it wrote and asks its peers for the blocks that came after. It writes its state about every hour, and when you stop it: so stop it before you turn the computer off.

At each start it reads the last six blocks again. When a disk fails, it says one of these:

- `Corrupted block database detected`;
- `The coins in … are not whole`;
- `the state file's checksum does not match: damaged`;
- `… tells where each block is`: `block-index.log`, the list of the blocks, is damaged.

While the node runs, `bitcoin2050-cli verifychain 3 100` reads the last hundred blocks again and answers `true` when they are as they should be. The log says what is wrong otherwise. It also answers `false` when some of these blocks are no longer on the disk, or when `-dbcache` is too small to look at their coins: a node that keeps two days of blocks answers for the last 288.

`The block database cannot be read` is another matter: the system refuses one of its files to the node. See who owns the file, who may read it, and the disk it is on, then start the node again. There is nothing to delete.

If its directory is a copy, made while the other node was running, nothing is damaged: stop that node, and [copy it again](disk.md#copy-a-node).

Otherwise, copy `wallets/` first. Then, if the node keeps every block (`-prune=0`), stop it, remove `chainstate/` (or `utxo-set.bin`) and nothing else, and start it as usual. It finds that its coins are gone, and makes them again from its own blocks. It downloads nothing, except a block that is damaged, which it asks of its peers. If only the coins are damaged, starting it once with `-reindex-chainstate` comes to the same, with no folder to remove by hand.

If it still refuses to start, or if the list of where its blocks are is damaged, stop the node, and start it once with `-reindex`. It keeps its block files, and makes all the rest again from them. It checks the whole chain from the first block, and asks other nodes only for the blocks that no longer read. It takes as long as a first start, without the download.

A node that does not keep every block starts from the first one all the same: with `-reindex`, it downloads all those that it had deleted. [A snapshot](first-start.md#start-from-a-snapshot) is faster: delete `blocks/` and `chainstate/` (or `utxo-set.bin`), and start from it.

If it happens again, test the disk and the memory of the computer.

## It does not move

```sh
bitcoin2050d -regtest
bitcoin2050-cli -regtest getconnectioncount
```

```text
0
```

With `0` on the real network, the node reaches nobody. Look at your connection and your firewall. `-connect` in `bitcoin.conf` forbids any other node than the ones it names.

With connections, and `headers` far above `blocks` in `getblockchaininfo`, the node works: it is checking the history.

`Found invalid chain more than 6 blocks longer than our best chain`, in the log and under `warnings` in `getblockchaininfo`: the node refused a chain that has more work than its own. Compare its last block with that of another node. If the others follow the chain that yours refuses, a file of yours is damaged: see [the section above](#its-files-are-damaged). If you refused the block yourself, with `invalidateblock`, `reconsiderblock` takes it back.

`A chain of more work leaves ours under the snapshot`, in the same place: the node started from [a snapshot](first-start.md#start-from-a-snapshot), and cannot judge a better chain that leaves its own before it. What it says of the last blocks may not be what the others say. It decides once the history under the snapshot is validated: give it peers that have it.

## An address bothers you

The node leaves by itself a peer that breaks the rules. To keep one away yourself, for a day, or for the seconds you give:

```sh
bitcoin2050-cli -regtest setban 192.0.2.7 add
bitcoin2050-cli -regtest setban 198.51.100.0/24 add 3600
bitcoin2050-cli -regtest listbanned
bitcoin2050-cli -regtest clearbanned
```

```json
[
  {
    "address": "192.0.2.7/32",
...
  },
...
]
```

The bans survive a restart. `setnetworkactive false` cuts the node from everyone, and `setnetworkactive true` lets it back.

## The snapshot is refused

- `not a UTXO snapshot`: this is another file, or its download was cut.
- Its block is not [one of the five](first-start.md#start-from-a-snapshot) that the node accepts.
- Its hash is not the expected one: somebody changed it, or the copy is damaged. Take it from somebody else.

If the history does not lead to the coins of the snapshot, the node stops and says that the snapshot failed to validate. Do not use what it showed before. Start it again: it goes on from the history that it checked itself.

## The commands do not answer

```sh
bitcoin2050-cli -regtest stop
bitcoin2050-cli -regtest getblockcount
```

```text
Bitcoin 2050 stopping
error: Error while attempting to communicate with server 127.0.0.1:18443 (Could not connect to the server)
...
```

The node is stopped, still starting, or on another network: a command without `-regtest` asks the node of the real network. `-rpcwait` waits until the node is ready.

With `incorrect password`, or `401`, the command reads the cookie of another directory: give it the `-datadir` of the node.

## The wallet

| It says | What to do |
| --- | --- |
| `No wallet is loaded` | `bitcoin2050-cli loadwallet` and its name |
| `Multiple wallets are loaded` | name one: `bitcoin2050-cli -rpcwallet=savings` |
| `Fee estimation failed` | give `fee_rate`, or wait until the node has seen a few blocks |
| `Please enter the wallet passphrase` | [open the wallet](wallet-safety.md#give-it-a-password) for a few seconds |
| `Insufficient funds` | what you can spend, in `trusted`, does not cover the amount and the fee |
| `last wallet synchronisation goes beyond pruned data` | the copy is older than the blocks kept: [your coins are not lost](wallet-safety.md#restore-it) |

## Something else

`-debug=net`, `-debug=validation` or `-debug=all` write more in the log. Then tell us, with the last lines of the log, on [GitHub](https://github.com/bitcoin-2050/node/issues). Read them before you send them: they hold your addresses, those of your peers, and your transactions. For a weakness, see [Security](../security.md).
