<!-- title: Miniscript in Rust: bitcoin2050-miniscript -->
<!-- description: bitcoin2050-miniscript reads, checks, compiles and spends miniscript in Rust: multisig, time locks, secrets, descriptors, addresses and PSBTs. -->
# miniscript

`bitcoin2050-miniscript` turns the conditions under which an output is spent, written in words, into a script and its address, signs what spends the money, and turns a script back into words.

Two keys out of three, one key now and another in six months, a key and a secret: a Bitcoin script says all of these, in a form that is hard to read and easy to get wrong. Miniscript ([BIP379](https://github.com/bitcoin/bips/blob/master/bip-0379.md)) says them as `or_d(pk(A),and_v(v:pk(B),older(4320)))`. Use this library to write a wallet with several keys, to check the script that a co-signer sends you, or to find what to show to spend an output.

## Install

```sh
cargo add bitcoin2050-miniscript
```

You need Rust 1.89 or later, and a C compiler: the curve of the keys is that of libsecp256k1. With `default-features = false` there is the language alone, from its text to its script and back: no dependency, no C compiler, and no standard library.

Paste this in `src/main.rs`, then `cargo run --release`:

```rust
use bitcoin2050_miniscript::Network;
use bitcoin2050_miniscript::descriptor::WalletDescriptor;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Their public keys.
    let alice = "02f9308a019258c31049344f85f89d5229b531c845836f99b08601f113bce036f9";
    let bob = "03e493dbf1c10d80f3581e4904930b1404cc6c13900ee0758474fa94abe8c4cd13";

    // Alice spends when she wants. If she loses her key, Bob can, a month after the money came.
    let conditions = format!("wsh(or_d(pk({alice}),and_v(v:pk({bob}),older(4320))))");
    let wallet: WalletDescriptor = conditions.parse()?;
    let receiving = wallet.branches().first().ok_or("no address")?;
    let address = receiving.at(0)?.address(Network::TESTNET);
    println!("pay to {}", address.ok_or("no address")?);

    // The same without Bob's key: after a month, anybody could take the money.
    let mistake = format!("wsh(or_d(pk({alice}),older(4320)))");
    if let Err(refusal) = mistake.parse::<WalletDescriptor>() {
        println!("{refusal}");
    }
    Ok(())
}
```

```text
pay to tb1qtpar6nlzyycl77ewv0j08t9j4879pnll3m36e5w5ufwm3wzkc6ks04z68r
or_d(pk(02f9308a019258c31049344f85f89d5229b531c845836f99b08601f113bce036f9),older(4320)) is not sane: witnesses without signature exist
```

## What you can do

| Page | For |
| --- | --- |
| [Write a condition and spend it](write-and-spend.md) | from the words to the script, then to the witness |
| [Read the script of somebody else](read-a-script.md) | what it asks for, and whether to pay to it |

The README of the crate has the rest, each with its program: [the addresses of a wallet](https://github.com/bitcoin-2050/miniscript#from-the-descriptor-of-a-wallet-to-its-addresses) from its descriptor, [a payment](https://github.com/bitcoin-2050/miniscript#sign-and-finish-a-payment) signed and finished as a PSBT, and [a policy](https://github.com/bitcoin-2050/miniscript#say-what-you-want-and-let-it-find-the-script), from which the cheapest script is found for you.

## Limits

- It refuses a script that no expression makes, even when it can be spent.
- It talks to no signing device: a PSBT is signed with the private keys that your program holds, or with signatures that you bring.
- `Miniscript` alone, without a descriptor, signs nothing and hashes no key: you do, as in the two pages above. [`script`](../script/README.md) tells what to sign.

## The rest

- [How it works](how-it-works.md): how an expression is kept, what bounds the work, and the errors.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-miniscript).
- The code is on [GitHub](https://github.com/bitcoin-2050/miniscript), under the Apache License 2.0. Its README has the words of the language.
