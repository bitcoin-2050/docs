<!-- title: Compute a Bitcoin sighash in Rust: legacy, BIP143, BIP341 -->
<!-- description: Compute the hash a Bitcoin wallet must sign, in Rust: legacy, segwit v0 (BIP143) and taproot (BIP341) signature hashes, then check the signature. -->
# Know what to sign

A wallet does not sign a transaction, it signs a hash of it, which depends on the kind of coin it spends. `TransactionDigests` computes them all:

| The coin | Method | From |
| --- | --- | --- |
| P2PK, P2PKH, P2SH | `legacy` | the first version of Bitcoin |
| P2WPKH, P2WSH, alone or in P2SH | `segwit_v0` | BIP143 |
| P2TR | `taproot` | BIP341, and BIP342 for a script |

## Before you sign

A signing device believes what it is told, and that can cost all the money of a wallet.

- **Check the amounts yourself.** They come from whoever built the transaction. A `legacy` signature commits to no amount at all, and `segwit_v0` to that of its own input only. A computer that lies about the others makes you sign an enormous fee without seeing it. Ask for the earlier transactions, compute their txid, and read the amounts there. Only `taproot` commits to all the amounts, unless the hash type has `SIGHASH_ANYONECANPAY`.
- **Refuse any hash type but `SIGHASH_ALL`, or `SIGHASH_DEFAULT` for taproot**, unless you know exactly why you need another one. With `SIGHASH_NONE` anyone can change where the money goes once you have signed. With `SIGHASH_SINGLE` they can change every output but one, and with `SIGHASH_ANYONECANPAY` add inputs.
- **For a taproot key path, sign with the tweaked key.** As BIP341 builds it, the output key is the internal key tweaked, even when there is no tree of scripts. A signature made with the internal key itself is refused.

## The hash

The transaction of this example is not signed yet. It is that of BIP143, and the hash is the one the BIP gives:

```rust
use bitcoin2050_primitives::Transaction;
use bitcoin2050_script::sighash::{SIGHASH_ALL, SignatureHashError};
use bitcoin2050_script::{SignatureVerifier, SpentOutput, TransactionDigests};

/// What the key of a P2WPKH coin signs, to spend it with the input at `input_index`.
fn hash_for_p2wpkh(
    transaction: &Transaction,
    spent_outputs: &[SpentOutput],
    input_index: usize,
    key_hash: &[u8; 20],
) -> Result<[u8; 32], SignatureHashError> {
    // The script code is the P2PKH script of the same key hash.
    let script_code = [&[0x76, 0xa9, 0x14][..], key_hash, &[0x88, 0xac]].concat();
    let digests = TransactionDigests::new(transaction, spent_outputs)?;
    Ok(digests.segwit_v0(input_index, &script_code, i32::from(SIGHASH_ALL))?.digest)
}

/// The bytes that `text` writes in hexadecimal; `None` if it does not.
fn from_hex(text: &str) -> Option<Vec<u8>> {
    let digits: Vec<u32> = text.chars().map(|digit| digit.to_digit(16)).collect::<Option<_>>()?;
    let bytes = digits.chunks(2).map(|pair| match pair {
        [high, low] => u8::try_from(high * 16 + low).ok(),
        _ => None,
    });
    bytes.collect()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = |text| from_hex(text).ok_or("not hexadecimal");
    let transaction = Transaction::decode_exact(&bytes(
        "0100000002fff7f7881a8099afa6940d42d1e7f6362bec38171ea3edf433541db4e4ad969f000000000\
         0eeffffffef51e1b804cc89d182d279655c3aa89e815b1b309fe287d9b2b55d57b90ec68a0100000000\
         ffffffff02202cb206000000001976a9148280b37df378db99f66f85c95a783a76ac7a6d5988ac90935\
         10d000000001976a9143bde42dbee7e4dbe6a21b2d50ce2f0167faa815988ac11000000",
    )?)?;
    let key_hash = bytes("1d0f172a0ecb48aee1be1f2687d2963ae33f71a1")?;
    let spent_outputs = [
        SpentOutput {
            amount_sats: 625_000_000,
            script_pubkey: bytes(
                "2103c9f4836b9a4f77fc0d81f7bcb01b7f1b35916864b9476c241ce9fc198bd25432ac",
            )?,
        },
        SpentOutput {
            amount_sats: 600_000_000,
            script_pubkey: [&[0x00, 0x14][..], &key_hash].concat(),
        },
    ];

    let key_hash = key_hash.as_slice().try_into()?;
    let to_sign = hash_for_p2wpkh(&transaction, &spent_outputs, 1, key_hash)?;
    assert_eq!(
        to_sign.to_vec(),
        bytes("c37af31116d1b27caf68aae9e3ac82f1477929014d5b917657d0eb49478cb670")?,
    );

    // The signature your key makes of it. Check it before you send the transaction.
    let public_key =
        bytes("025476c2e83188368da1ff3e292e7acafcdb3566bb0ad253f62fc70f07aeee6357")?;
    let signature = bytes(
        "304402203609e17b84f6a7d30c80bfa610b5b4542f32a8a0d5447a12fb1366d7f01cc44a0220573a954c\
         4518331561406f90300e8f3358f51928d43c212a8caed02de67eebee",
    )?;
    SignatureVerifier::new().verify_ecdsa(&to_sign, &signature, &public_key)?;
    Ok(())
}
```

In the transaction, the signature is followed by one byte, the hash type: `0x01` for `SIGHASH_ALL`.

## The script code

`legacy` and `segwit_v0` ask for the script that runs, without its length:

- the script of the output for P2PK and P2PKH;
- the redeem script for P2SH, and the witness script for P2WSH;
- `OP_DUP OP_HASH160 <key hash> OP_EQUALVERIFY OP_CHECKSIG` for P2WPKH.

If the script holds an `OP_CODESEPARATOR`, only what follows the last one that ran is signed.

## For taproot

`taproot` takes the hash type and a `TaprootExtension`. By default it is empty, for a key path without an annex:

```rust
use bitcoin2050_script::TransactionDigests;
use bitcoin2050_script::sighash::{
    SIGHASH_DEFAULT, SignatureHashError, TaprootExtension, TapscriptLeaf,
};
use bitcoin2050_script::taproot::{TAPSCRIPT_LEAF_VERSION, tapleaf_hash};

/// What the output key signs. Its secret is not that of the internal key: it is that one, tweaked
/// (BIP341).
fn for_key_path(
    digests: &TransactionDigests<'_>,
    input_index: usize,
) -> Result<[u8; 32], SignatureHashError> {
    let extension = TaprootExtension::default();
    Ok(digests.taproot(input_index, SIGHASH_DEFAULT, &extension)?.digest)
}

/// What a key signs inside `script`, a leaf of the tree.
fn for_script_path(
    digests: &TransactionDigests<'_>,
    input_index: usize,
    script: &[u8],
) -> Result<[u8; 32], SignatureHashError> {
    let leaf = TapscriptLeaf {
        tapleaf_hash: tapleaf_hash(TAPSCRIPT_LEAF_VERSION, script),
        code_separator_position: TapscriptLeaf::NO_CODE_SEPARATOR,
    };
    let extension = TaprootExtension { annex: None, leaf: Some(leaf) };
    Ok(digests.taproot(input_index, SIGHASH_DEFAULT, &extension)?.digest)
}
```

A taproot signature signs the amount and the script of every coin the transaction spends, or of its own alone with `SIGHASH_ANYONECANPAY`. Give all the spent outputs, not only those that are yours, or the hash is wrong.

## Old ways that remain

With `legacy`, `SIGHASH_SINGLE` and no output at the position of the input, the hash is the number one, whatever the transaction says. A signature of it can be used again elsewhere: never make one. Taproot refuses the case, with `SignatureHashError::TaprootSingleWithoutOutput`.
