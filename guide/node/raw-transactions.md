<!-- title: Make, sign and check a Bitcoin transaction by hand -->
<!-- description: Choose the coins and the outputs, let the wallet pay the fee, sign with a wallet or with a key alone, and see what it changes before you send it. -->
# A transaction by hand

`sendtoaddress` does everything at once. Sometimes you want to decide: which coins, which outputs, a text in the chain, a transaction that you keep for later. Here is each step on its own, on regtest.

## Say what you want, and how much you pay for it

`send` still does it in one go, with every choice as an option. It answers what it did:

```sh
bitcoin2050d -regtest
bitcoin2050-cli -regtest createwallet savings
bitcoin2050-cli -regtest -generate 103 > ~/blocks.txt
address=bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080
bitcoin2050-cli -regtest -named send outputs="[{\"$address\": 0.5}]" fee_rate=2
```

```text
{
  "name": "savings"
}
{
  "txid": "...",
  "complete": true
}
```

With `add_to_wallet=false`, nothing is sent: you get the signed transaction, for later.

## Step by step

1. Write the outputs. `data` puts a few bytes in the chain, for everyone and for ever:

```sh
bare=$(bitcoin2050-cli -regtest createrawtransaction '[]' "[{\"$address\": 1.5}, {\"data\": \"68656c6c6f\"}]")
```

2. Let the wallet add coins to pay for them, and its change. Without this step, what the outputs leave of the inputs is the fee, and a forgotten change goes to a miner:

```sh
funded=$(bitcoin2050-cli -regtest -named fundrawtransaction hexstring=$bare fee_rate=3)
printf '%s\n' "$funded" | grep -E '"fee"|"changepos"'
hex=$(printf '%s' "$funded" | python3 -c 'import json, sys; print(json.load(sys.stdin)["hex"])')
```

```text
  "fee": 0.00000471,
  "changepos": ...
```

3. Look at it before you sign. `simulaterawtransaction` says what it changes for your wallet, without doing it:

```sh
bitcoin2050-cli -regtest simulaterawtransaction "[\"$hex\"]"
```

```text
{
  "balance_change": -1.50000471
}
```

4. Sign it, ask whether the network would take it, and send it. Sending is for good:

```sh
hex=$(bitcoin2050-cli -regtest signrawtransactionwithwallet $hex | python3 -c 'import json, sys; print(json.load(sys.stdin)["hex"])')
bitcoin2050-cli -regtest testmempoolaccept "[\"$hex\"]" | grep '"allowed"'
bitcoin2050-cli -regtest sendrawtransaction $hex
```

```text
    "allowed": true,
...
```

## Sign with a key that is in no wallet

`signrawtransactionwithkey` signs with the keys you give, and with nothing else. This key is the number one: the whole world knows it.

```sh
key=cMahea7zqjxrtgAbB7LSGbcQUr1uX1ojuat9jZodMN87JcbXMTcA
paid=$(bitcoin2050-cli -regtest -named sendtoaddress address=$address amount=0.2 fee_rate=2)
place=$(bitcoin2050-cli -regtest getrawtransaction $paid true | python3 -c '
import json, sys
for output in json.load(sys.stdin)["vout"]:
    if output["value"] == 0.2:
        print(output["n"])')
back=$(bitcoin2050-cli -regtest getnewaddress)
spend=$(bitcoin2050-cli -regtest createrawtransaction "[{\"txid\": \"$paid\", \"vout\": $place}]" "[{\"$back\": 0.1999}]")
bitcoin2050-cli -regtest signrawtransactionwithkey $spend "[\"$key\"]" | grep '"complete"'
```

```text
  "complete": true
```

When it says `false`, `errors` tells which input, and why: a key that is missing, a coin that is spent. `combinerawtransaction` puts together the signatures of several people on one transaction; for that, [a PSBT](psbt.md) is easier, because it carries what each of them needs. `converttopsbt` makes one of a transaction that nobody has signed:

```sh
psbt=$(bitcoin2050-cli -regtest converttopsbt $spend)
bitcoin2050-cli -regtest analyzepsbt "$psbt" | tail -2
```

```text
  "next": "updater"
}
```

Each signature is checked before you get it: one made while the memory was damaged could tell something of the key. That takes about 15 ms for a thousand coins, and nothing that you would see for one.

## Without the node

`bitcoin2050-tx` makes a transaction, changes it and signs it on a machine where no node runs:

```sh
bitcoin2050-tx -regtest -create outaddr=0.5:$address
```

```text
02000000000180f0fa0200000000160014751e76e8199196d454941c45d1b3a323f1433bd600000000
```
