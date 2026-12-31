<!-- title: A first Bitcoin program in Rust: check a real payment -->
<!-- description: A first Rust program with four Bitcoin 2050 crates: decode block 170, check its work, verify the first Bitcoin payment and store the block. -->
# A first program

On 12 January 2009, Satoshi Nakamoto sent 10 bitcoins to Hal Finney. It was the first payment ever made with Bitcoin, and it is in block 170. This program checks it with four crates.

```sh
cargo new first-payment
cd first-payment
cargo add bitcoin2050-primitives bitcoin2050-consensus bitcoin2050-script bitcoin2050-block-codec
```

**Not checked here:** that the coin exists and was not spent before, and the place of the block in the chain. The end of the page says why.

Put this in `src/main.rs`:

```rust
use bitcoin2050_block_codec::{
    BlockCompression, BlockLayout, CompressionLevel, read_stored_block, store_block,
};
use bitcoin2050_consensus::{BlockHeight, Network, NetworkParameters, check_proof_of_work};
use bitcoin2050_primitives::Block;
use bitcoin2050_script::{
    ScriptFlags, SignatureVerifier, SpentOutput, TransactionDigests, verify_input,
};

/// The 490 bytes of block 170.
const BLOCK: &str = "\
    0100000055bd840a78798ad0da853f68974f3d183e2bd1db6a842c1feecf222a00000000ff104ccb05421ab9\
    3e63f8c3ce5c2c2e9dbb37de2764b3a3175c8166562cac7d51b96a49ffff001d283e9e700201000000010000\
    000000000000000000000000000000000000000000000000000000000000ffffffff0704ffff001d0102ffff\
    ffff0100f2052a01000000434104d46c4968bde02899d2aa0963367c7a6ce34eec332b32e42e5f3407e052d6\
    4ac625da6f0718e7b302140434bd725706957c092db53805b821a85b23a7ac61725bac000000000100000001\
    c997a5e56e104102fa209c6a852dd90660a20b2d9c352423edce25857fcd3704000000004847304402204e45\
    e16932b8af514961a1d3a1a25fdf3f4f7732e9d624c6c61548ab5fb8cd410220181522ec8eca07de4860a4ac\
    dd12909d831cc56cbbac4622082221a8768d1d0901ffffffff0200ca9a3b00000000434104ae1a62fe09c5f5\
    1b13905f07f06b99a2f7159b2225f374cd378d71302fa28414e7aab37397f554a7df5f142c21c1b7303b8a06\
    26f1baded5c72a704f7e6cd84cac00286bee0000000043410411db93e1dcdb8a016b49840f8c53bc1eb68a38\
    2e97b1482ecad7b148a6909a5cb2e0eaddfb84ccf9744464f82e160bfa9b8b64f9d4c03f999b8643f656b412\
    a3ac00000000";

/// The coin it spends, mined in block 9: a public key, then OP_CHECKSIG.
const SPENT_SCRIPT: &str = "\
    410411db93e1dcdb8a016b49840f8c53bc1eb68a382e97b1482ecad7b148a6909a5cb2e0eaddfb84ccf97444\
    64f82e160bfa9b8b64f9d4c03f999b8643f656b412a3ac";

/// The bytes that `text` writes in hexadecimal; `None` if it does not.
fn from_hex(text: &str) -> Option<Vec<u8>> {
    let digits: Vec<u32> = text.chars().map(|digit| digit.to_digit(16)).collect::<Option<_>>()?;
    let bytes = digits.chunks(2).map(|pair| match pair {
        [high, low] => u8::try_from(high * 16 + low).ok(),
        _ => None,
    });
    bytes.collect()
}

/// Checks block 170, and gives it back. `spent_script` is that of the coin its payment spends.
fn check(bytes: &[u8], spent_script: Vec<u8>) -> Result<Block, Box<dyn std::error::Error>> {
    // primitives: from bytes to a block. The header holds one hash for all the transactions.
    let block = Block::decode_exact(bytes)?;
    if block.compute_merkle_root().root() != block.header.merkle_root {
        return Err("these are not the transactions of this header".into());
    }

    // consensus: somebody did the work that the header claims.
    check_proof_of_work(&block.header, &NetworkParameters::MAINNET)?;

    // script: the owner of the coin signed the payment.
    let payment = block.transactions.get(1).ok_or("the block holds no payment")?;
    let spent_outputs = [SpentOutput { amount_sats: 5_000_000_000, script_pubkey: spent_script }];
    let digests = TransactionDigests::new(payment, &spent_outputs)?;
    let height = BlockHeight::new(170);
    let rules = ScriptFlags::for_block(Network::Mainnet, height, &block.block_hash());
    verify_input(&SignatureVerifier::new(), &digests, 0, rules)?;
    Ok(block)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = from_hex(BLOCK).ok_or("not hexadecimal")?;
    let spent_script = from_hex(SPENT_SCRIPT).ok_or("not hexadecimal")?;
    let block = check(&bytes, spent_script)?;
    println!("block {}, {} transactions", block.block_hash(), block.transactions.len());
    for transaction in block.transactions.iter().skip(1) {
        let sent_sats: i64 = transaction.outputs.iter().map(|output| output.value.0).sum();
        println!("{} moves {sent_sats} satoshis", transaction.txid());
    }

    // block-codec: the same block in fewer bytes, and back.
    let compression = BlockCompression::Zstd(CompressionLevel::DEFAULT);
    let stored = store_block(&bytes, BlockLayout::PackedWhenSmaller, compression)?;
    assert_eq!(read_stored_block(&stored.record)?, bytes);
    println!("{} bytes became {}", bytes.len(), stored.record.len());
    Ok(())
}
```

Then `cargo run`:

```text
block 00000000d1145790a8694403d4063f323d499e655c83426834d4ce2f8dd4a2ee, 2 transactions
f4184fc596403b9d638783cf57adfe4c75c605f6356fbc91338530e9831e9e16 moves 5000000000 satoshis
490 bytes became 438
```

Change one digit of the block, whichever you like: the program refuses it.

## What it does not check

The program believes you on one point: the coin. It takes the script and the amount of block 9 from the constant above, and does not know whether the coin was spent before. A node finds each coin in the set it keeps, and checks every block from the first one on. That is what [`validation`](validation/README.md) does, with the coins in [`utxo-store`](utxo-store/README.md).

## Next

- Read the section of [`script`](script/README.md), for all that an input can hold.
- Look for the library you need in [the table](which-one.md).
