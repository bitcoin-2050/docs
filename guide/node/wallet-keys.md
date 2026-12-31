<!-- title: The keys of a Bitcoin wallet: list them, add one, derive from one -->
<!-- description: Every address of a wallet comes from one key. See which, add a second one, make a new kind of address, and derive the key of an account for another program. -->
# The keys behind your addresses

You see hundreds of addresses, and the wallet keeps one key. Each address is derived from it by a path, as `m/84h/1h/0h/0/7`: with the key and the path, any wallet finds the address again.

## Which key

```sh
bitcoin2050d -regtest
bitcoin2050-cli -regtest createwallet savings
bitcoin2050-cli -regtest gethdkeys | grep -c '"active": true'
```

```text
{
  "name": "savings"
}
8
```

`gethdkeys` shows the key under its public form, the `xpub`, and the eight descriptors that use it: four kinds of addresses, to receive and for the change. With `'{"private": true}'` it shows the private form too. Whoever reads that one line has every coin of these addresses.

## Add a key

You have a key from another wallet, or want coins that share nothing with the others. `addhdkey` keeps one: yours, or a new one when you give none.

```sh
added=$(bitcoin2050-cli -regtest addhdkey)
key=$(printf '%s' "$added" | python3 -c 'import json, sys; print(json.load(sys.stdin)["xpub"])')
bitcoin2050-cli -regtest gethdkeys | grep -c '"xpub"'
```

```text
2
```

It gives no address yet. **Make a new backup**: the old one does not have this key.

## A new kind of address

A wallet made from one key alone, or an old one without taproot, can learn a kind of address. Here a wallet that starts empty takes the key, then gives taproot addresses from it:

```sh
bitcoin2050-cli -regtest -named createwallet wallet_name=taproot blank=true
private=$(bitcoin2050-cli -regtest -rpcwallet=savings gethdkeys '{"private": true}' | grep -o 'tprv[0-9A-Za-z]*' | head -n 1)
printf '%s\n' "$private" | bitcoin2050-cli -regtest -rpcwallet=taproot -stdin addhdkey | grep -c xpub
xpub=$(bitcoin2050-cli -regtest -rpcwallet=taproot gethdkeys | grep -o 'tpub[0-9A-Za-z]*' | head -n 1)
bitcoin2050-cli -regtest -rpcwallet=taproot createwalletdescriptor bech32m "{\"hdkey\": \"$xpub\"}" | grep -c 'tr('
bitcoin2050-cli -regtest -rpcwallet=taproot getnewaddress "" bech32m
```

```text
{
  "name": "taproot"
}
1
2
bcrt1p...
```

The private key goes through a pipe: on the command line, any program of the machine could read it.

## The key of an account

Another program wants the public key of an account, to follow it or to sign with you. `derivehdkey` gives it, with where it comes from:

```sh
bitcoin2050-cli -regtest -rpcwallet=taproot derivehdkey "m/48h/1h/0h/2h"
```

```text
{
  "origin": "[.../48h/1h/0h/2h]",
  "xpub": "tpub..."
}
```

Give both: the signer finds its key by the origin. At least one step must have an `h`. A child key without any, next to the public key of its parent, gives the private key of the parent away.

## An address you have already spent from

`setwalletflag avoid_reuse` sets apart what comes to an address you have already spent from, so that a stranger who sends you a little cannot tie your payments together. The other flags of a wallet are fixed when it is made.
