<!-- title: Know who paid you: labels and receipts in your own Bitcoin node -->
<!-- description: Give each customer an address and a label, see what each one paid, ask your node what is new since the last block you read, and sign a message with an address. -->
# Who paid you

A shop, a landlord, a club: many people pay you, and you must know who has. The wallet sorts what arrives by address, and by the name you give to each address. Here you are a landlord, on regtest.

## One address, one name

Give each payer an address of their own, with a label. The payer never sees it.

```sh
bitcoin2050d -regtest
bitcoin2050-cli -regtest createwallet rent
anna=$(bitcoin2050-cli -regtest getnewaddress anna)
paul=$(bitcoin2050-cli -regtest getnewaddress paul)
bitcoin2050-cli -regtest listlabels
bitcoin2050-cli -regtest getaddressesbylabel anna
```

```text
{
  "name": "rent"
}
[
  "anna",
  "paul"
]
{
  "bcrt1...": {
    "purpose": "receive"
  }
}
```

You may change the label later, or give one to an address you pay: `setlabel`.

```sh
bitcoin2050-cli -regtest setlabel $paul "paul, second floor"
bitcoin2050-cli -regtest listlabels receive
```

```text
[
  "anna",
  "paul, second floor"
]
```

## What each one paid

Anna pays. On regtest nobody has coins but you, so you play her too:

```sh
bitcoin2050-cli -regtest -generate 101 > ~/blocks.txt
rent=$(bitcoin2050-cli -regtest -named sendtoaddress address=$anna amount=0.02 fee_rate=2)
bitcoin2050-cli -regtest getreceivedbylabel anna
bitcoin2050-cli -regtest getreceivedbylabel anna 0
bitcoin2050-cli -regtest -generate 1 > ~/blocks.txt
bitcoin2050-cli -regtest getreceivedbyaddress $anna
```

```text
0.00000000
0.02000000
0.02000000
```

The first answer is zero: a payment in no block does not count, unless you ask with `0`. To wait for six blocks before you say thank you, ask with `6`.

`listreceivedbylabel` shows everyone at once. With `true` in second place, it also shows those who paid nothing, which is what a landlord wants:

```sh
bitcoin2050-cli -regtest listreceivedbylabel 1 true
```

```text
[
...
  {
    "amount": 0.02000000,
    "confirmations": 1,
    "label": "anna"
  },
  {
    "amount": 0.00000000,
    "confirmations": 0,
    "label": "paul, second floor"
  }
]
```

`listreceivedbyaddress` does the same address by address, with the transactions that paid each one.

These sums count what arrived, and never go down when you spend. What you still have is in `getbalances`.

## What is new since last time

A program that follows your payments must miss none, even when it was off for a week, and even when the network replaces a block. Keep the last block you read, and ask for what came after:

```sh
seen=$(bitcoin2050-cli -regtest getbestblockhash)
bitcoin2050-cli -regtest -named sendtoaddress address=$paul amount=0.03 fee_rate=2 > ~/paid.txt
bitcoin2050-cli -regtest -generate 1 > ~/blocks.txt
bitcoin2050-cli -regtest listsinceblock $seen | grep -E '"label"|"lastblock"|"removed"'
```

```text
...
      "label": "paul, second floor",
...
  "removed": [
  "lastblock": "..."
```

Read `lastblock`, keep it with your accounts, and give it back at the next call. A payment that was in a block which the network has since replaced comes under `removed`: take it off your accounts, it comes again when another block holds it.

## What others can guess

When you pay with coins of two addresses, everyone sees that both are yours. `listaddressgroupings` shows what your payments have already told:

```sh
bitcoin2050-cli -regtest listaddressgroupings | grep -c bcrt1
```

```text
...
```

Addresses in one group are known to belong together. To keep two activities apart, give each its own wallet.

## Sign a message

An address can prove that it is yours, without paying. You sign a text with its key; anyone checks it with the address and the text. It works with the addresses called `legacy`:

```sh
mine=$(bitcoin2050-cli -regtest getnewaddress "" legacy)
text="Anna has paid for January"
signature=$(bitcoin2050-cli -regtest signmessage $mine "$text")
bitcoin2050-cli -regtest verifymessage $mine "$signature" "$text"
bitcoin2050-cli -regtest verifymessage $mine "$signature" "Anna has paid for February"
```

```text
true
false
```

`signmessagewithprivkey` signs with a key that is in no wallet. Never sign a text that somebody else wrote for you without reading it: it says that you agree.
