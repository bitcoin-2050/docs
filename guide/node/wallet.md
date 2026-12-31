<!-- title: Create a Bitcoin wallet, receive and send from the command line -->
<!-- description: Create a wallet in your own Bitcoin node, get an address, receive coins, send some and choose the fee. Each command is played on regtest first. -->
# The wallet

The node has a wallet of its own. Here you create one, receive coins and send some, on regtest: the coins are worth nothing, so you can break everything. On the real network the commands are the same, without `-regtest`.

## Before you pay

- A payment cannot be taken back. Compare the address with the one you were given, by its first and last characters at least.
- An address can be well written and belong to somebody else: a program on your machine can change what you copy. The node cannot see that.
- A lost wallet file is lost coins: make a copy before you receive any, and [try it](wallet-safety.md).

## Create it

In one terminal:

```sh
bitcoin2050d -regtest
```

In another:

```sh
bitcoin2050-cli -regtest createwallet savings
bitcoin2050-cli -regtest getnewaddress
```

```text
{
  "name": "savings"
}
bcrt1...
```

Ask for a new address for each payment you wait for. All of them stay yours. On the real network they start with `bc1`.

## Receive

On regtest nobody pays you, so mine: `-generate` makes blocks at once, and the reward goes to your wallet. A reward can be spent once 100 blocks stand on top of it, so make 101:

```sh
bitcoin2050-cli -regtest -generate 101
bitcoin2050-cli -regtest getbalances
```

```text
{
  "address": "bcrt1...",
  "blocks": [
...
  ]
}
{
  "mine": {
    "trusted": 50.00000000,
    "untrusted_pending": 0.00000000,
    "immature": 5000.00000000,
...
}
```

`trusted` can be spent now. `untrusted_pending` is on its way to you, in no block yet. `immature` is the rewards that are too young.

## Send

`fee_rate` is what you pay for the space your transaction takes, in satoshis per virtual byte. The wallet takes some of your coins, pays, and sends the rest back to an address of its own.

```sh
address=$(bitcoin2050-cli -regtest getnewaddress)
payment=$(bitcoin2050-cli -regtest -named sendtoaddress address=$address amount=1.5 fee_rate=2)
bitcoin2050-cli -regtest gettransaction $payment | grep -E '"fee"|"confirmations"' | head -2
```

```text
  "fee": -0.00000282,
  "confirmations": 0,
```

A payment with no confirmation is in no block: whoever receives it should wait. Make one block, and look again:

```sh
bitcoin2050-cli -regtest -generate 1
bitcoin2050-cli -regtest gettransaction $payment | grep '"confirmations"'
```

```text
...
  "confirmations": 1,
```

Without `fee_rate`, the wallet asks the node what the last blocks paid. A node that has not seen enough of them does not guess: it refuses.

```sh
bitcoin2050-cli -regtest sendtoaddress $address 1
```

```text
error code: -6
error message:
Fee estimation failed. Fallbackfee is disabled. Wait a few blocks or enable -fallbackfee.
```

## Raise the fee

A payment waits for hours: its fee was too low. Replace it with the same payment, at a higher fee. A block will hold one of the two and never both, the second nearly always, for miners take the higher fee:

```sh
slow=$(bitcoin2050-cli -regtest -named sendtoaddress address=$address amount=1 fee_rate=1)
bitcoin2050-cli -regtest -named bumpfee txid=$slow fee_rate=20
```

```text
{
  "txid": "...",
  "origfee": 0.00000141,
  "fee": 0.00002820,
  "errors": [
  ]
}
```

`origfee` is what you were paying, and `fee` what you pay now, in bitcoins. The receiver gets the same amount: the rest comes out of your change. Once a block holds the payment, it is too late, and not needed any more. Before you give the number of the payment to anybody, look at which of the two was mined: `gettransaction` shows `confirmations` above 0 for that one, and below 0 for the other.

## Send everything

`sendall` empties the wallet: every coin that can be spent now goes, and the fee is taken out of what arrives. The rewards that are too young stay. Here the wallet pays itself:

```sh
bitcoin2050-cli -regtest -generate 1 > ~/blocks.txt
bitcoin2050-cli -regtest -named sendall recipients="[\"$address\"]" fee_rate=2
```

```text
{
  "txid": "...",
  "complete": true
}
```

With several addresses, they share. An address with an amount gets that amount, and the others share what is left: `[{"bc1...": 0.5}, "bc1..."]`.

## After a restart

The node does not load a wallet that you did not name. Say which:

```sh
bitcoin2050-cli -regtest stop
bitcoin2050d -regtest
bitcoin2050-cli -regtest loadwallet savings
bitcoin2050-cli -regtest getbalance
```

```text
Bitcoin 2050 stopping
{
  "name": "savings"
}
...
```

`-wallet=savings` on the command line of the node, or `wallet=savings` in [`bitcoin.conf`](settings.md), under `[regtest]` for regtest, does it at each start. With several wallets loaded, name the one you speak to: `bitcoin2050-cli -rpcwallet=savings getbalance`.

## What is left to know

- [Keep your wallet safe](wallet-safety.md): a copy, and a password.
- [Who paid you](payments.md): labels, receipts, and messages that you sign.
- [Sign somewhere else](psbt.md): keys on a machine without a network, or shared between several people.
- [A hardware wallet](hardware-wallet.md): keys in a device.
- [The keys behind your addresses](wallet-keys.md): list them, add one, make a new kind of address.
- `listtransactions`, `listunspent`, `sendmany`: `bitcoin2050-cli help` followed by the name explains each.
- Its addresses are SegWit (`bech32`). Ask for another type with `getnewaddress "" bech32m`, `p2sh-segwit` or `legacy`.
