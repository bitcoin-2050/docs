<!-- title: First start of a Bitcoin node: snapshot, time and disk space -->
<!-- description: What happens when the Bitcoin 2050 node starts on the real network: what it downloads, how a snapshot saves time, how long it took, and the disk it needs. -->
# The first start

On the real network, the node needs no setting and no account:

```sh,no_run
bitcoin2050d
```

It finds other nodes by itself. It receives every block since 2009, checks them in order, and deletes the old ones as it goes. The chain weighs close to 800 GB, and all of it comes through your connection once: at 100 Mbit/s, that alone takes 18 hours.

With a faster connection, this is what it takes. Three x86-64 servers, about 1 Gbit/s, from the first block to the last one, near 982,000, one start each. At the end, the three held exactly the same coins:

| | Debian, 6 cores, 12 GB of memory | Debian, 8 cores, 24 GB | Ubuntu, 8 cores, 24 GB |
| --- | --- | --- | --- |
| At the last block, the whole chain checked | 2 hours 40 minutes | 2 hours 23 minutes | 2 hours 7 minutes |
| Received | 796 GB | 799 GB | 799 GB |
| Most memory used | 3.4 GB | 3.4 GB | 3.2 GB |
| Most disk used on the way | 15.1 GB | 15.2 GB | 13.5 GB |
| Disk used afterwards | 8.9 GB | 9.2 GB | 8.4 GB |

## Start from a snapshot

A snapshot is a file with every coin that exists at one block. The node starts there, reaches the last block, and is ready. It then checks the history before the snapshot, in the background.

```sh,no_run
bitcoin2050d -snapshot=utxo-965000.dat
```

You need not trust the file: the node accepts five snapshots, at blocks 840,000, 880,000, 910,000, 935,000 and 965,000. It knows the hash of each, computes that of your file, and refuses it if one coin differs. So it does not matter who gives it to you. We do not offer one: ask someone whose node has the whole chain. [The library that reads them](../snapshot/README.md) says how they are made.

The option only counts the first time. Later, it is ignored.

Your node runs already, and is far from the last block? Give it the file without stopping it:

```sh,no_run
bitcoin2050-cli loadtxoutset /home/you/utxo-965000.dat
```

The path is on the computer of the node. The answer comes once the file is read and checked, a few minutes for a big one, and says at which block the node now stands. It leaves its peers for a moment, then calls them again. What it had validated is kept, and goes on in the background. Your programs stay connected, and your wallets stay open.

The node says no when:

- it does not know the block of the snapshot yet: a new node first gets the headers, in a few minutes;
- it is past that block, or has loaded a snapshot before;
- payments wait in it: that is a node at the last block, which has no use for a snapshot;
- it keeps the [index of the addresses](explore.md#what-the-index-needs): that index reads each block from the first one;
- it keeps [a part of the history](history.md#keep-a-part-of-the-history): such a node takes a snapshot at its first start alone, with `-snapshot`.

## Start from a file of blocks

Someone gave you the chain on a disk, as one file or several? The node takes the blocks there, and asks others only for those that are missing:

```sh,no_run
bitcoin2050d -loadblock=bootstrap.dat
```

You need not trust that file either: each block is checked as if it came from a stranger. The blocks are one after the other, each after the four bytes that name the network and its size on four bytes. Their order does not matter. Give the option again for each file. They can go once the node has caught up.

## How long it took

From the snapshot at block 935,000, a file of 9.4 GB, on a 64-bit ARM processor with 14 cores:

| What | Measured |
| --- | --- |
| Snapshot read and checked | 3 minutes |
| At the last block, 46,000 blocks later | 17 minutes after the start |
| The same with another node at work on the machine | 22 minutes |
| Most memory used | 1.4 GB |

Your machine and your connection will give other figures. These are one start each.

## The disk it needs

While the history is checked, there are two sets of coins on the disk: that of today, and that of the past. We measured up to 14.8 GB, before the end of the history. Keep 25 GB free, besides the snapshot. The file can go as soon as it is loaded.

When the history is checked, the second set is of no use any more. The node deletes it the next time it starts, and [takes less than 10 GB](https://bitcoin2050.org/disk/).

## What it takes on trust

A node that says "valid" should say what it did not look at:

- **The snapshot, until the history is checked.** Its hash is written in the program. When the history is done, the node has computed the same coins by itself, from the first block. `bitcoin2050-cli getchainstates` says where it is, and `"validated": true` when nothing is left to check.
- **The signatures before block 966,143, and its own.** The program names this block as good, and runs neither its scripts nor those of the blocks before it. It checks every other rule: the work, the amounts, that each coin exists and is spent once. `-assumevalid=0` runs these scripts too, and takes longer.

`-assumevalid` also takes the hash of a block that you vouch for yourself, in the place of that one. The node spares only the blocks that lead to it, and only when it stands on the chain of most work, more than two weeks of work below its end. If it does not, or if the node has never heard of it, every script is run: a hash that leads nowhere costs time, and not safety.

## See where it is

```sh,no_run
bitcoin2050-cli -getinfo
```

`Blocks` is the last block checked, `Headers` the last one known. The node is ready when `Headers` has stopped growing and `Blocks` has caught up with it.

You can stop it whenever you want, with Ctrl-C or `bitcoin2050-cli stop`. It goes on from there the next time. Stop it before you turn the computer off: it writes its state when it stops, and otherwise about every hour.

## Leave it running

The node stays in its terminal. On Linux and macOS, `-daemon` sends it to the background, and `-daemonwait` gives the terminal back only once it is ready, or says that it is not:

```sh,no_run
bitcoin2050d -daemonwait
```

The number of the process is in `bitcoin2050d.pid`, beside its other files. On a server, make it a service of the system instead: it starts again with the computer. With systemd, `Type=simple` and the whole path of `bitcoin2050d` in `ExecStart` are enough to begin: systemd stops a service with the signal SIGTERM, and the node then writes its state and leaves, as with Ctrl-C. Give it time to finish, with `TimeoutStopSec=600`, and do not run it as root.

On Windows, a scheduled task starts it with the computer. In a PowerShell opened as administrator, with the folder of your programs and that of its data:

```powershell,no_run
$run = New-ScheduledTaskAction -Execute 'C:\bitcoin2050\bitcoin2050d.exe' -Argument '-datadir=C:\bitcoin2050\data'
$rules = New-ScheduledTaskSettingsSet -Priority 4 -ExecutionTimeLimit ([TimeSpan]::Zero)
Register-ScheduledTask 'bitcoin2050' -Action $run -Settings $rules -Trigger (New-ScheduledTaskTrigger -AtStartup) -User 'LOCAL SERVICE'
```

**Keep `-Priority 4`.** Without it, Windows puts a task behind everything else, its reads of the disk included: the same computer then checked blocks five times more slowly. The time limit of zero matters too: a task is stopped after three days otherwise. The account `LOCAL SERVICE` can write in the folder of the data once you have said `icacls C:\bitcoin2050\data /grant 'LOCAL SERVICE:(OI)(CI)M'`. Your wallets are in this folder: see [who may read it](disk.md#what-to-keep-secret). Before the computer stops, `bitcoin2050-cli -datadir=C:\bitcoin2050\data stop`.

## Your connection

The node listens on port 8333, so that others can connect to it and take recent blocks. It tells its address to its peers, who pass it on: this is how a new node finds others. Behind a router, it asks the router to open that port, by PCP or NAT-PMP, and asks again before the time given is over: the log says with which address your node is then reached from outside. `-natpmp=0` leaves the router alone. To be reached only by those who know where you are, start the node with `-advertise-address=0`. To be reached by nobody, `-listen=0`. Behind [a proxy](tor.md), it does none of this unless you ask, and a node that listens on `127.0.0.1` alone asks for nothing. To limit the connections, `-maxconnections=20`.
