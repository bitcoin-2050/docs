<!-- title: Check a taproot script tree and control block in Rust -->
<!-- description: Check in Rust that a taproot output key commits to a script: leaf hash, Merkle path, control block and tweak, as BIP341 defines them. -->
# Check a taproot output

A taproot output holds one key. Behind it there may be a tree of scripts, which nobody sees until one of them is used. To show that a script belongs to an output, one gives the script and a control block: the internal key, and the path from the script to the root of the tree.

`verify_input` checks this for you when a coin is spent. A wallet may want to check it earlier. This output, of the test vectors of BIP341, commits to two scripts:

```rust
use bitcoin2050_script::SignatureVerifier;
use bitcoin2050_script::taproot::{ControlBlock, merkle_root, tapleaf_hash, verify_commitment};

/// The hash of the leaf, if the taproot output `output_script` commits to `script`.
fn committed_leaf(
    output_script: &[u8],
    control_block: &[u8],
    script: &[u8],
) -> Result<[u8; 32], Box<dyn std::error::Error>> {
    // OP_1, then a push of the 32 bytes of the output key.
    let output_key = output_script.strip_prefix(&[0x51, 0x20]).ok_or("not a taproot output")?;
    let control_block = ControlBlock::parse(control_block)?;
    let verifier = SignatureVerifier::new();
    Ok(verify_commitment(&verifier, &control_block, output_key.try_into()?, script)?)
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
    let output_script =
        bytes("5120712447206d7a5238acc7ff53fbe94a3b64539ad291c7cdbc490b7577e4b17df5")?;
    // <a key> OP_CHECKSIG, and the way from this script to the output.
    let script = bytes("20387671353e273264c495656e27e39ba899ea8fee3bb69fb2a680e22093447d48ac")?;
    let control_block = bytes(
        "c0ee4fe085983462a184015d1f782d6a5f8b9c2b60130aff050ce221ecf3786592\
         f224a923cd0021ab202ab139cc56802ddb92dcfc172b9212261a539df79a112a",
    )?;

    let leaf = committed_leaf(&output_script, &control_block, &script)?;

    // The same in steps: the leaf, then the root of the tree from the leaf and its path.
    let parsed = ControlBlock::parse(&control_block)?;
    assert_eq!(leaf, tapleaf_hash(parsed.leaf_version, &script));
    assert_eq!(
        merkle_root(leaf, parsed.path).to_vec(),
        bytes("6c2dc106ab816b73f9d07e3cd1ef2c8c1256f519748e0813e4edd2405d277bef")?,
    );

    // Another script is not in the tree.
    assert!(committed_leaf(&output_script, &control_block, &[0x51]).is_err());
    Ok(())
}
```

`verify_commitment` gives the hash of the leaf back, for the signatures inside the script sign it: see [Know what to sign](what-to-sign.md).

## It is one way to spend, not the only one

The check proves that this script can spend the coin. It does not prove that nothing else can. Whoever has the secret of the internal key spends it without any script, and so does another leaf of the tree that you were not shown.

So before you send money to an output because of its script, know the whole tree, and know that the internal key is one of which nobody has the secret, or one that you agree with. BIP341 gives such a key that nobody has.

## Make an output

The functions go the other way too:

1. hash each script with `tapleaf_hash`, under `TAPSCRIPT_LEAF_VERSION`;
2. climb to the root with `merkle_root`, which takes a leaf and the hashes beside its way up;
3. compute the tweak with `tap_tweak`, from the internal key and the root.

The output key is the internal key plus the tweak times the generator of the curve. This crate does not do that addition for you. It checks the result, with `SignatureVerifier::verify_taproot_tweak`.

## The control block

| Bytes | What they are |
| ---: | --- |
| 1 | the version of the leaf, and in the lowest bit the parity of the output key |
| 32 | the internal key |
| 32 for each step, 128 steps at most | the path, from the leaf up |

`ControlBlock::parse` refuses any other size, with `CommitmentError::ControlBlockSize`. The largest one has 4,129 bytes.
