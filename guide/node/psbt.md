<!-- title: Sign a Bitcoin transaction somewhere else: PSBT, step by step -->
<!-- description: Keep your keys on a machine without a network, or share a wallet between three people: make a PSBT, sign it elsewhere, join the signatures, send it. -->
# Sign somewhere else

Your keys are safest on a machine that no network reaches. Your node is on another one, which sees the coins and cannot spend them. What travels between the two is a PSBT: a transaction, with everything its signer must know, in one line of text. A file, a USB stick or a QR code carries it.

## One machine watches, the other signs

Here both are on regtest, and each wallet plays one machine. `offline` has the keys:

```sh
bitcoin2050d -regtest
bitcoin2050-cli -regtest createwallet offline
bitcoin2050-cli -regtest -rpcwallet=offline -generate 102 > ~/blocks.txt
bitcoin2050-cli -regtest -rpcwallet=offline exportwatchonlywallet "$HOME/online.dat"
```

```text
{
  "name": "offline"
}
{
  "exported_file": "...online.dat"
}
```

The file is a wallet too, without its private keys: who has it sees every payment, and can spend nothing. Take it to the machine with the network:

```sh
bitcoin2050-cli -regtest restorewallet online "$HOME/online.dat"
bitcoin2050-cli -regtest -rpcwallet=online getbalance
```

```text
{
  "name": "online"
}
100.00000000
```

Now pay. `online` chooses the coins and the fee, and cannot sign:

```sh
address=bcrt1qw508d6qejxtdg4y5r3zarvary0c5xw7kygt080
made=$(bitcoin2050-cli -regtest -rpcwallet=online -named walletcreatefundedpsbt outputs="[{\"$address\": 1.5}]" fee_rate=3)
psbt=$(printf '%s' "$made" | python3 -c 'import json, sys; print(json.load(sys.stdin)["psbt"])')
bitcoin2050-cli -regtest analyzepsbt "$psbt" | grep -E '"next"|"fee"'
```

```text
...
  "fee": 0.00000423,
  "next": "signer"
```

`next` says who has to work on it now. Carry the line to the machine with the keys. **Before you sign, read what you sign**: `decodepsbt` shows where the money goes, and the fee. The machine that made it may lie.

```sh
bitcoin2050-cli -regtest decodepsbt "$psbt" | grep -E "$address|\"fee\""
signed=$(bitcoin2050-cli -regtest -rpcwallet=offline walletprocesspsbt "$psbt")
printf '%s' "$signed" | grep '"complete"'
```

```text
...
  "fee": 0.00000423
  "complete": true,
```

Carry it back, take the transaction out of it, and send it:

```sh
psbt=$(printf '%s' "$signed" | python3 -c 'import json, sys; print(json.load(sys.stdin)["psbt"])')
hex=$(bitcoin2050-cli -regtest finalizepsbt "$psbt" | python3 -c 'import json, sys; print(json.load(sys.stdin)["hex"])')
bitcoin2050-cli -regtest sendrawtransaction $hex
```

```text
...
```

A payment that waits too long can be [paid more](wallet.md#raise-the-fee) in the same way: `psbtbumpfee` gives the PSBT of its replacement.

## Two signatures out of three

Three people hold a wallet together, and any two of them can pay. Nobody sends a private key to anybody: each gives a public key, and `createmultisig` makes the address. The three keys here are known to the whole world; do not send anything real to them.

```sh
first=0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798
second=02c6047f9441ed7d6d3045406e95c07cd85c778e4b8cef3ca7abac09b95c709ee5
third=02f9308a019258c31049344f85f89d5229b531c845836f99b08601f113bce036f9
shared=$(bitcoin2050-cli -regtest createmultisig 2 "[\"$first\", \"$second\", \"$third\"]" bech32)
printf '%s\n' "$shared"
```

```text
{
  "address": "bcrt1...",
  "redeemScript": "5221...53ae",
  "descriptor": "wsh(multi(2,...))#..."
}
```

Keep the `descriptor`: it holds the three public keys, without which nobody can spend the coins. Pay the address, then make the PSBT that spends the coin. No wallet is needed: `createpsbt` writes it, and `utxoupdatepsbt` adds what the signers need to know:

```sh
descriptor=$(printf '%s' "$shared" | python3 -c 'import json, sys; print(json.load(sys.stdin)["descriptor"])')
pot=$(printf '%s' "$shared" | python3 -c 'import json, sys; print(json.load(sys.stdin)["address"])')
paid=$(bitcoin2050-cli -regtest -rpcwallet=offline -named sendtoaddress address=$pot amount=2 fee_rate=2)
place=$(bitcoin2050-cli -regtest getrawtransaction $paid true | python3 -c '
import json, sys
for output in json.load(sys.stdin)["vout"]:
    if output["value"] == 2:
        print(output["n"])')
bare=$(bitcoin2050-cli -regtest createpsbt "[{\"txid\": \"$paid\", \"vout\": $place}]" "[{\"$address\": 1.9999}]")
psbt=$(bitcoin2050-cli -regtest utxoupdatepsbt "$bare" "[\"$descriptor\"]")
bitcoin2050-cli -regtest analyzepsbt "$psbt" | grep '"next"' | tail -1
```

```text
  "next": "signer"
```

Two of the three sign the same line, each at home. `descriptorprocesspsbt` signs with a key that is in no wallet: it takes the descriptor with the private key in the place of the public one.

```sh
first_secret=cMahea7zqjxrtgAbB7LSGbcQUr1uX1ojuat9jZodMN87JcbXMTcA
third_secret=cMahea7zqjxrtgAbB7LSGbcQUr1uX1ojuat9jZodMN87KcLPVfXz
one=$(bitcoin2050-cli -regtest descriptorprocesspsbt "$psbt" "[\"wsh(multi(2,$first_secret,$second,$third))\"]")
other=$(bitcoin2050-cli -regtest descriptorprocesspsbt "$psbt" "[\"wsh(multi(2,$first,$second,$third_secret))\"]")
printf '%s\n%s\n' "$one" "$other" | grep '"complete"'
```

```text
  "complete": false
  "complete": false
```

Neither is enough. Put them together, and it is:

```sh
one=$(printf '%s' "$one" | python3 -c 'import json, sys; print(json.load(sys.stdin)["psbt"])')
other=$(printf '%s' "$other" | python3 -c 'import json, sys; print(json.load(sys.stdin)["psbt"])')
both=$(bitcoin2050-cli -regtest combinepsbt "[\"$one\", \"$other\"]")
hex=$(bitcoin2050-cli -regtest finalizepsbt "$both" | python3 -c 'import json, sys; print(json.load(sys.stdin)["hex"])')
bitcoin2050-cli -regtest sendrawtransaction $hex
```

```text
...
```

`combinepsbt` joins signatures of one transaction. `joinpsbts` is something else: it makes one transaction out of several, so that people who pay different things share its fee.

```sh
mine=$(bitcoin2050-cli -regtest -named createpsbt inputs="[{\"txid\": \"$paid\", \"vout\": 0}]" outputs="[{\"$address\": 1}]" psbt_version=0)
yours=$(bitcoin2050-cli -regtest -named createpsbt inputs="[{\"txid\": \"$paid\", \"vout\": 1}]" outputs="[{\"$pot\": 1}]" psbt_version=0)
together=$(bitcoin2050-cli -regtest joinpsbts "[\"$mine\", \"$yours\"]")
bitcoin2050-cli -regtest decodepsbt "$together" | grep -c '"txid"'
```

```text
3
```

## A key that works only later

A second key can wait behind the first one: for an heir, or for the day when you lose yours. Say it in the descriptor, in [Miniscript](https://github.com/bitcoin/bips/blob/master/bip-0379.md): with `or_d(pk(yours),and_v(v:pk(other),older(4320)))`, you pay when you like, and the other key pays once a coin has not moved for 4,320 blocks, about a month. Each time you move your coins, the month starts again. Here it is five blocks:

```sh
later=$(bitcoin2050-cli -regtest getdescriptorinfo "wsh(or_d(pk($first),and_v(v:pk($third),older(5))))" | python3 -c 'import json, sys; print(json.load(sys.stdin)["descriptor"])')
pot=$(bitcoin2050-cli -regtest deriveaddresses "$later" | python3 -c 'import json, sys; print(json.load(sys.stdin)[0])')
paid=$(bitcoin2050-cli -regtest -rpcwallet=offline -named sendtoaddress address=$pot amount=3 fee_rate=2)
place=$(bitcoin2050-cli -regtest getrawtransaction $paid true | python3 -c '
import json, sys
for output in json.load(sys.stdin)["vout"]:
    if output["value"] == 3:
        print(output["n"])')
```

The other key says how long it waited, in the `sequence` of the input, then signs alone:

```sh
bare=$(bitcoin2050-cli -regtest createpsbt "[{\"txid\": \"$paid\", \"vout\": $place, \"sequence\": 5}]" "[{\"$address\": 2.9999}]")
psbt=$(bitcoin2050-cli -regtest utxoupdatepsbt "$bare" "[\"$later\"]")
hex=$(bitcoin2050-cli -regtest descriptorprocesspsbt "$psbt" "[\"wsh(or_d(pk($first),and_v(v:pk($third_secret),older(5))))\"]" | python3 -c 'import json, sys; print(json.load(sys.stdin)["hex"])')
bitcoin2050-cli -regtest testmempoolaccept "[\"$hex\"]" | grep '"reject-reason"'
```

```text
    "reject-reason": "non-BIP68-final",
```

It is too early. Five blocks later, it pays:

```sh
bitcoin2050-cli -regtest -rpcwallet=offline -generate 5 > ~/blocks.txt
bitcoin2050-cli -regtest sendrawtransaction $hex
```

```text
...
```

The node refuses a descriptor that would lose your coins. Without the second key, this one gives them to whoever comes first after five blocks:

```sh
bitcoin2050-cli -regtest getdescriptorinfo "wsh(or_d(pk($first),older(5)))"
```

```text
error code: -5
error message:
or_d(pk(0279be667ef9dcbbac55a06295ce870b07029bfcdb2dce28d959f2815b16f81798),older(5)) is not sane: witnesses without signature exist
```

## Several people, one signature

With `multi`, everybody sees on the chain that several people paid, and each signature costs its room. With MuSig2 (BIP 327), several keys make one, and the payment looks like that of a single person. All of them must sign. Say it in the descriptor of a wallet, with [`musig`](https://github.com/bitcoin/bips/blob/master/bip-0390.mediawiki): each signer imports the same one, with their own private key and the public keys of the others.

```sh
one_key=tprv8ZgxMBicQKsPeDgjzdC36fs6bMjGApWDNLR9erAXMs5skhMv36j9MV5ecvfavji5khqjWaWSFhN3YcCUUdiKH6isR4Pwy3U5y5egddBr16m
other_key=tpubD6NzVbkrYhZ4WaWSyoBvQwbpLkojyoTZPRsgXELWz3Popb3qkjcJyJUGLnL4qHHoQvao8ESaAstxYSnhyswJ76uZPStJRJCTKvosUCJZL5B
together="tr(musig($one_key,$other_key)/<0;1>/*)"
checksum=$(bitcoin2050-cli -regtest getdescriptorinfo "$together" | python3 -c 'import json, sys; print(json.load(sys.stdin)["checksum"])')
bitcoin2050-cli -regtest createwallet one false true > /dev/null
bitcoin2050-cli -regtest -rpcwallet=one importdescriptors "[{\"desc\": \"$together#$checksum\", \"active\": true, \"timestamp\": \"now\"}]" | grep '"success"'
bitcoin2050-cli -regtest -rpcwallet=one getnewaddress "" bech32m
```

```text
    "success": true,
bcrt1p...
```

They sign in two rounds. In the first one, each gives the PSBT to `walletprocesspsbt`, which adds a nonce, a number that serves once. Put the answers together with `combinepsbt`, and give the result to each wallet again: this time it adds its part of the signature. `combinepsbt` once more, then `finalizepsbt`.

A wallet keeps the secret side of its nonces in memory: between the two rounds, leave the node running and the wallet loaded. After a restart, begin again from the PSBT without any nonce.

## What to look out for

- A signature covers the amounts and the addresses, unless the PSBT asks for another kind. The node refuses such a PSBT until you name that kind yourself, with `sighashtype`.
- A PSBT shows which coins are yours. Send it to the other signers only.
- The version is 2. Old devices read version 0 only: ask for it with `psbt_version=0`.
