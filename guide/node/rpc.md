<!-- title: JSON-RPC of a Bitcoin node: call it from curl or a program -->
<!-- description: Call the JSON-RPC of your Bitcoin node with curl or from your own program: the cookie, a user of its own, a wallet, the errors, and another machine. -->
# JSON-RPC

Everything that `bitcoin2050-cli` does, your program can do: it sends a small JSON text over HTTP, and gets one back. The node listens on this computer only, on the addresses `127.0.0.1` and `::1`:

| Network | Port |
| --- | --- |
| real | 8332 |
| testnet3 | 18332 |
| testnet4 | 48332 |
| signet | 38332 |
| regtest | 18443 |

## Before you open it

Who can call the node can stop it, and send the coins of its wallets. Never open this port to the internet: there is no encryption, and the password goes in clear.

## A first call

The node writes a password in a file at each start, the cookie, that only your user can read. (On Windows, [the folder decides](disk.md#what-to-keep-secret).) Say where, so that your program finds it:

```sh
bitcoin2050d -regtest -rpccookiefile=$HOME/node.cookie
```

```sh
curl --silent --user "$(cat ~/node.cookie)" http://127.0.0.1:18443 \
  --data '{"jsonrpc": "2.0", "id": 1, "method": "getblockhash", "params": [0]}'
```

```json
{"jsonrpc":"2.0","result":"0f9188f13cb7b2c71f2a335e3a4fc328bf5beb436012afca590b1a11466e2206","id":1}
```

An array of calls gets an array of answers. `id` tells which is which:

```sh
curl --silent --user "$(cat ~/node.cookie)" http://127.0.0.1:18443 --data '[
  {"jsonrpc": "2.0", "id": "height", "method": "getblockcount"},
  {"jsonrpc": "2.0", "id": "peers", "method": "getconnectioncount"}
]'
```

```json
[{"jsonrpc":"2.0","result":0,"id":"height"},{"jsonrpc":"2.0","result":0,"id":"peers"}]
```

Without `-rpccookiefile`, the cookie is `.cookie` in the [directory of the network](disk.md). A program that runs as another user of the same group reads it with `-rpccookieperms=group`; `all` lets every user of the computer read it, and whoever reads it can spend from your wallets.

## When a call fails

With `"jsonrpc": "2.0"`, an answer has a `result` or an `error`, never both:

```sh
curl --silent --user "$(cat ~/node.cookie)" http://127.0.0.1:18443 \
  --data '{"jsonrpc": "2.0", "id": 1, "method": "getblockhash", "params": [7]}'
```

```json
{"jsonrpc":"2.0","error":{"code":-8,"message":"Block height out of range"},"id":1}
```

| What you get | Why |
| --- | --- |
| HTTP 401, and nothing else | the password is wrong, or the node has started again since you read the cookie |
| HTTP 403 | your address is not allowed, or [this user may not call this](#what-a-user-may-call) |
| code -28 | the node is starting: wait |
| code -32601 | no such method |
| code -18 | no wallet is loaded, or not this one |
| no connection | the node is stopped, or on another port |

## A user of its own

A cookie changes at each start. For a program that runs all the time, choose a name and a password. The node only keeps a hash of it, with a salt:

```sh
bitcoin2050-cli -regtest -rpccookiefile=$HOME/node.cookie stop
password=$(openssl rand -hex 32)
salt=$(openssl rand -hex 16)
hash=$(printf '%s' "$password" | openssl dgst -sha256 -hmac "$salt" | sed 's/.* //')
bitcoin2050d -regtest -rpcauth="shop:$salt\$$hash"
curl --silent --user "shop:$password" http://127.0.0.1:18443 --data '{"jsonrpc": "2.0", "id": 1, "method": "uptime"}'
```

```text
Bitcoin 2050 stopping
{"jsonrpc":"2.0","result":...,"id":1}
```

In [`bitcoin.conf`](settings.md), write `rpcauth=shop:` followed by the salt, a `$` and the hash.

## What a user may call

Whoever has the password can stop the node and spend the coins of its wallets. Give a program that only reads the chain a list of what it may call:

```sh
bitcoin2050-cli -regtest stop
bitcoin2050d -regtest -rpcauth="shop:$salt\$$hash" -rpcwhitelist=shop:getblockcount,uptime -rpcwhitelistdefault=0
curl --silent --user "shop:$password" http://127.0.0.1:18443 --data '{"jsonrpc": "2.0", "id": 1, "method": "getblockcount"}'
curl --silent --output /dev/null --write-out '%{http_code}\n' --user "shop:$password" http://127.0.0.1:18443 \
  --data '{"jsonrpc": "2.0", "id": 1, "method": "stop"}'
```

```text
Bitcoin 2050 stopping
{"jsonrpc":"2.0","result":0,"id":1}
403
```

With `-rpcwhitelistdefault=0`, a user without a list may call everything, you and your cookie included. Without it, such a user may call nothing. When one call of a batch is not in the list, none of the batch runs. Two lists of the same user, in the file or on the command line, leave what is in both.

For the rest of this page, start the node without the list:

```sh
bitcoin2050-cli -regtest stop
bitcoin2050d -regtest -rpcauth="shop:$salt\$$hash"
```

```text
Bitcoin 2050 stopping
```

## The wallet

A call about a wallet goes to an address that names it:

```sh
bitcoin2050-cli -regtest createwallet savings
curl --silent --user "shop:$password" http://127.0.0.1:18443/wallet/savings \
  --data '{"jsonrpc": "2.0", "id": 1, "method": "getbalance"}'
```

```text
{
  "name": "savings"
}
{"jsonrpc":"2.0","result":0.00000000,"id":1}
```

Amounts are in bitcoins, with eight decimals. Read them as decimal numbers or as text: a floating point number rounds, and a wrong last digit is a wrong payment.

## From another machine

Prefer a tunnel: the node needs no change, and the password is encrypted. Port 8332 of the other machine then leads to yours:

```sh,no_run
ssh -L 8332:127.0.0.1:8332 user@node.example
```

On a network that is yours, you may also open the port to one address. Nothing encrypts the calls then: whoever listens on that network reads the password in them, and commands your node and its wallets. Both options are needed:

```sh,no_run
bitcoin2050d -rpcbind=192.168.1.5 -rpcallowip=192.168.1.20
```

Each address of the network has sixteen wrong passwords in a quarter of a second, and the next one is looked at after that. If somebody behind the same address as you tries passwords without a pause, your own calls hardly get through. Command the node from its own computer, or through the tunnel above: its calls come from that computer, and are not counted.

When thousands of connections come each second, the answer to a call of yours takes a tenth of a second, and sometimes some seconds: the node reads those who came before.

## Several programs at once

Sixteen programs stay connected at the same time. One more is not refused: its call waits, without an answer, until a place is free. A program that gave its password keeps its place for thirty seconds after its last call, and gives it up if another waits. One that says nothing gives it up at once.

Sixteen is enough for the commands, a wallet and one server. A node that serves both a mining pool and a block explorer has more of them. Give it more places in `bitcoin.conf`:

```text
rpcmaxconnections=64
```

## When another program holds the port

The node listens on the two addresses of this computer, `127.0.0.1` and `::1`. When another program already listens on one of them, it does not start. The commands meant for the node would go to that program, with the password that opens your wallets. The software you may come from starts all the same, on the address that is left.

Stop the other program, or choose another port with `-rpcport`, for the node and for the commands. With `-rpcbind` and `-rpcallowip`, you name the addresses yourself, and one that is taken is only left out. `bitcoin2050-cli` still calls `127.0.0.1`: if that is the one that is taken, give it yours with `-rpcconnect`, or it talks to the other program.

## What you can call

| About | For instance |
| --- | --- |
| the chain | `getblockchaininfo`, `getblock`, `getblockstats`, `gettxout`, `gettxoutsetinfo`, `waitfornewblock`, `verifychain` |
| [what is in it](explore.md) | `getaddressbalance`, `getaddresshistory`, `getblockfrompeer`, `scantxoutset`, `scanblocks`, `getdescriptoractivity`, `gettxoutproof` |
| the transactions that wait | `getrawmempool`, `getmempoolentry`, `getmempoolfeeratediagram`, `getorphantxs`, `testmempoolaccept`, `sendrawtransaction`, `submitpackage` |
| [one transaction](raw-transactions.md) | `getrawtransaction`, `decoderawtransaction`, `createrawtransaction`, `signrawtransactionwithkey` |
| [a PSBT](psbt.md) | `createpsbt`, `analyzepsbt`, `combinepsbt`, `finalizepsbt`, `descriptorprocesspsbt` |
| the fees | `estimatesmartfee` |
| [mining](mine.md) | `getblocktemplate`, `waitforminingtip`, `submitblock`, `prioritisetransaction`, `getmininginfo` |
| the other nodes | `getpeerinfo`, `getnodeaddresses`, `addnode`, `disconnectnode`, `setban`, `ping`, `getnettotals` |
| [the keys of a wallet](wallet-keys.md) | `gethdkeys`, `addhdkey`, `createwalletdescriptor`, `exportwatchonlywallet` |
| [a hardware wallet](hardware-wallet.md) | `enumeratesigners`, `walletdisplayaddress` |
| the wallet | `getnewaddress`, `getbalances`, `sendtoaddress`, `send`, `bumpfee`, `listsinceblock`, `listunspent`, `backupwallet` |

`bitcoin2050-cli help` lists them all.

- `getrawtransaction` only finds a transaction that waits, unless you give the block that holds it, or start the node with [`-addressindex=1`](explore.md), or `-txindex=1 -prune=0`.
- With `-txindex=1`, `getrawtransaction` says of a transaction whose block left the chain where it was, with `"confirmations": 0`, until another block takes it. Without that index, give the hash of the block that it was in, and the node reads it there.
- `sendrawtransaction` sends for good. Try with `testmempoolaccept` before.
- During the first download, `gettxout`, `gettxoutsetinfo`, `scantxoutset`, `gettxoutproof` and `/rest/getutxos` tell the coins as they are at the last block checked, and name that block. A node that keeps every block (`-prune=0`) may name one that `getblockcount` does not count yet: it counts a block once a power cut cannot take it back.
- What needs the waiting payments or changes the chain gets the error -28 until the download is over: `sendrawtransaction`, `testmempoolaccept`, `submitblock`, `getblocktemplate`, `verifychain`, `invalidateblock`, `pruneblockchain`. So does any question about the coins while a [snapshot](first-start.md#start-from-a-snapshot) loads.
