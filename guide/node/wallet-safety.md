<!-- title: Back up, encrypt and restore the wallet of your Bitcoin node -->
<!-- description: Copy the wallet of your Bitcoin node, protect it with a password, and restore it. What a copy holds, and why a pruned node needs a recent one. -->
# Keep your wallet safe

The keys of your coins are in one file, on your disk and nowhere else. No server has a copy, and nobody can give them back to you.

## Back it up

```sh
bitcoin2050d -regtest
bitcoin2050-cli -regtest createwallet savings
bitcoin2050-cli -regtest backupwallet "$HOME/savings-copy.dat"
```

Put the copy somewhere else than on this computer. Whoever has it can spend your coins, unless the wallet has a password. Make it before you give any address.

## Give it a password

A few words that nobody could guess are better than a short one with strange signs. `read` waits until you have typed them, and shows nothing:

```sh
read -rs passphrase
printf '%s\n' "$passphrase" | bitcoin2050-cli -regtest -stdin encryptwallet
```

```text
wallet encrypted; ... You need to make a new backup with the backupwallet RPC.
```

The keys are now encrypted on the disk. **If you forget the password, the coins are lost.**

The wallet also made new keys, which the first copy does not have. And the first copy has the old keys without a password. Make a new one, and delete the other:

```sh
bitcoin2050-cli -regtest backupwallet "$HOME/savings-copy-2.dat"
rm "$HOME/savings-copy.dat"
```

The password goes through a pipe on purpose. On the command line, any program of the machine could read it, and your shell would keep it in its history. With `<<<`, the shell may write it in a file.

To see your balance or get an address, you need no password. To send, open the wallet for 60 seconds, send, and close it at once:

```sh
printf '%s\n' "$passphrase" | bitcoin2050-cli -regtest -stdinwalletpassphrase walletpassphrase 60
bitcoin2050-cli -regtest walletlock
unset passphrase
```

`unset` makes your terminal forget the password. After 60 seconds the wallet closes by itself; `walletlock` closes it at once, which is better. Closed, the wallet refuses:

```sh
address=$(bitcoin2050-cli -regtest getnewaddress)
bitcoin2050-cli -regtest sendtoaddress $address 1
```

```text
error code: -13
error message:
Error: Please enter the wallet passphrase with walletpassphrase first.
```

## Restore it

`restorewallet` makes a wallet from the copy, under the name you choose, and loads it:

```sh
bitcoin2050-cli -regtest restorewallet restored ~/savings-copy-2.dat
bitcoin2050-cli -regtest listwallets
```

```text
{
  "name": "restored"
}
[
...
  "restored"
]
```

The copy is only read, and a wallet that has this name already is never replaced. The payments that arrived since the copy was made are found in the blocks.

To put a copy back by hand, in the place of `wallet.dat`, close the wallet first, with `unloadwallet` or by stopping the node. A wallet that is open goes on writing in the file that it opened, and damages what you put there.

Try it once with a wallet that has nothing in it, before you need it.

**A pruned node needs a recent copy.** The wallet looks for its payments in the blocks since the copy was made. If the node has deleted some of them, it refuses to load the wallet:

```text
Prune: last wallet synchronisation goes beyond pruned data. ...
```

The coins are not lost: a node that keeps [every block](history.md) shows them again. But by default yours is only sure to keep the last two days. Give it more room, and copy the wallet more often than it forgets: `-prune=20000` takes 20 GB more, and keeps several weeks.

## A wallet of before the descriptors

Until a few years ago, a wallet kept its keys one by one, in a file of another format. The node does not open such a file: `loadwallet` answers `The wallet appears to be a Legacy wallet`. `migratewallet` makes a new wallet of it.

Stop the program that made it. Copy its `wallet.dat` in a directory of its own among the wallets of the node, `wallets/old/wallet.dat` for example, and run `bitcoin2050-cli migratewallet old`. If it has a password, give it through a pipe, as above: `printf '%s\n' "$passphrase" | bitcoin2050-cli -stdin migratewallet old`. The new wallet keeps the same one.

A wallet of today signs for all that it has, or for nothing. So the old one may become up to three:

| New wallet | What it has |
| --- | --- |
| `old` | the keys, and every address that they gave: it signs |
| `old_watchonly` | the addresses that the old one watched without their keys |
| `old_solvables` | the shared addresses that it knew without watching them, because other people have keys of them too |

The answer names those that were made. Each one is loaded, and finds its payments in the blocks since the last one that the old wallet had read. A pruned node may not have them any more: it refuses then, and leaves the old wallet as it was.

Before anything else, the old file is copied beside the wallets, as `old_<time>.legacy.bak`, and `backup_path` says where. Keep it until you have seen your balance and your addresses. It has all your keys: protect it like the wallet itself.

If the computer stops in the middle, nothing is lost: run the command again.

## A former version of the node

A later version may write its wallets in a new format. Put back the former version, and it refuses such a wallet, with `Wallet requires newer version of Bitcoin 2050`. Nothing is lost, and nothing in the file was changed: start the later version again.

## Its file is damaged

A disk that fails can change a byte of the file, and the node then refuses the wallet. A copy, even an old one, is the best way back: see [Restore it](#restore-it). Without one, save what still reads. Stop the node, then:

```sh,no_run
bitcoin2050-wallet -wallet=savings -dumpfile="$HOME/savings.txt" dump
bitcoin2050-wallet -wallet=savings-2 -dumpfile="$HOME/savings.txt" createfromdump
```

The text file holds the keys in clear: delete it once the new wallet is loaded. The first command says what is missing, and how it ended:

| Exit code | The dump |
| --- | --- |
| `0` | is whole |
| `2` | holds what is left of a damaged file |
| `1` | was not written |

A script that saves wallets must look at it: after `2`, keep the copies that you have. Then load the new wallet, run `rescanblockchain`, and compare its balance and its addresses with what you know.

## The keys in clear

`listdescriptors true` prints the keys themselves. Whoever sees them has your coins: never paste them anywhere. `importdescriptors` gives them to another wallet, which then looks for the payments since the `timestamp` that you write beside each one: a time in seconds, `0` for the whole chain, or `"now"` for none. A pruned node can only look in the blocks that it kept, and says so when that is not enough. The `range` names the addresses to follow, by their number: the wallet follows those and no other, so start it at 0 to leave nothing out. Another node may show coins from before the range, until it is started again. To move a wallet, its copy is simpler.

## While the wallet is open

An open wallet has in memory the key that decrypts all the others. `walletlock` wipes it. The passphrase itself is wiped as soon as it has served.

Many systems write the memory of a program that crashes to a file. On Linux and macOS, yours is left out: no such file is written, whatever the settings of the system. If you look for the cause of a crash and want one, raise the limit of the running node, on Linux, with `prlimit --core=unlimited --pid <its number>`, with no wallet open, and send that file to nobody.

The system may also move a part of the memory to its swap, or all of it when the computer hibernates. The node cannot prevent that. Encrypt the disk and the swap, or turn the swap off, and close the wallet before the computer sleeps.
