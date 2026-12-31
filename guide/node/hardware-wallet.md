<!-- title: Use a hardware wallet with your Bitcoin node -->
<!-- description: Your keys stay in the device. The node chooses the coins, the device shows the payment and signs it when you press its button. -->
# A hardware wallet

The device keeps the keys and signs. The node sees the coins, prepares the payments and sends them. A program between the two drives the device: HWI, the usual one, or any other that answers the same words.

## Tell the node which program

```sh,no_run
bitcoin2050d -signer="$HOME/hwi/hwi.py"
bitcoin2050-cli enumeratesigners
```

```text
{
  "signers": [
    {
      "fingerprint": "8038ecd9",
      "name": "trezor_t"
    }
  ]
}
```

Plug one device at a time: with two, the node does not guess.

## Make its wallet

```sh,no_run
bitcoin2050-cli -named createwallet wallet_name=device disable_private_keys=true external_signer=true
```

The device gives its descriptors, and the wallet has its addresses. No private key comes with them.

## Receive

A program on your computer could show you an address of its own. It does not write on the screen of the device: check there.

```sh,no_run
address=$(bitcoin2050-cli -rpcwallet=device getnewaddress)
bitcoin2050-cli -rpcwallet=device walletdisplayaddress "$address"
```

## Pay

```sh,no_run
bitcoin2050-cli -rpcwallet=device send "{\"$address\": 0.1}"
```

The command waits until you accept on the device. Read the amount and the address there. The node goes on meanwhile, and the wallet answers your other commands.

`send`, `sendall`, `walletprocesspsbt` and `bumpfee` go through the device; `sendtoaddress` and `sendmany` do not. What the program gives back must be the payment that was asked: anything else is refused, and nothing is sent.

If the program puts the signatures together wrongly, `send` still answers `"complete": true` with a txid, but no node takes that payment: it is not in the mempool, and the wallet keeps its coin aside. Give the coin back, then pay again:

```sh,no_run
bitcoin2050-cli getmempoolentry "$txid"
bitcoin2050-cli -rpcwallet=device abandontransaction "$txid"
```

The first command fails when the payment is not in the mempool. Abandon only a payment that is not there.

We have tried this with a program that plays a device, not with each device that exists. Try yours on regtest first.
