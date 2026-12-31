<!-- title: Replace Bitcoin txids by positions to shrink an archive -->
<!-- description: Each Bitcoin input holds a 32-byte txid. With a table of the txids of the chain, bitcoin2050-block-codec writes a position of a few bytes instead, in Rust. -->
# Keep the whole chain

An input still holds the txid of the transaction it spends, 32 random bytes that nothing compresses. If you keep the whole chain, you can write each txid once in a table, and let each input say "transaction 812 of the block 140 below" in a few bytes. The module `positions` does that. You bring the table. The file that this program reads is in [`examples-check`](https://github.com/bitcoin-2050/docs/tree/main/examples-check), with the others of this guide:

```rust
use std::collections::HashMap;

use bitcoin2050_block_codec::positions::{
    ExternalPosition, ExternalReference, TxidTable, external_txids_of, position_external_txids,
    restore_external_txids,
};
use bitcoin2050_block_codec::{decode_block, encode_block};
use bitcoin2050_primitives::{BlockIntegrity, BlockView, ByteReader};

/// The txids of the chain, block by block, from height 1.
#[derive(Default)]
struct Txids(Vec<Vec<[u8; 32]>>);

impl TxidTable for Txids {
    fn transaction_count(&self, height: u32) -> Option<u32> {
        let index = usize::try_from(height.checked_sub(1)?).ok()?;
        u32::try_from(self.0.get(index)?.len()).ok()
    }

    fn txid(&self, height: u32, rank: u32) -> Option<[u8; 32]> {
        let index = usize::try_from(height.checked_sub(1)?).ok()?;
        self.0.get(index)?.get(usize::try_from(rank).ok()?).copied()
    }
}

/// The block that `positioned` stands for. A checksum of the txids sees a table that changed by
/// accident. The header sees also a table, or a block, that somebody changed on purpose.
fn read_back(
    positioned: &[u8],
    height: u32,
    table: &Txids,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let block = decode_block(&restore_external_txids(positioned, height, table)?)?;
    let view = BlockView::decode_exact(&block)?;
    if view.integrity() != BlockIntegrity::Whole {
        return Err("these are not the transactions of this header".into());
    }
    Ok(block)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 230 blocks, each behind its size on four bytes.
    let bytes = std::fs::read("chain-blocks.dat")?;
    let mut reader = ByteReader::new(&bytes);
    let mut table = Txids::default();
    let mut places = HashMap::new();
    let (mut packed_bytes, mut positioned_bytes) = (0, 0);

    for height in 1.. {
        if reader.unread_byte_count() == 0 {
            break;
        }
        let size_bytes = usize::try_from(reader.read_u32_le()?)?;
        let block = reader.read_bytes(size_bytes)?;
        let packed = encode_block(block)?;

        // Where is each transaction that this block spends from?
        let references: Vec<ExternalReference> = external_txids_of(&packed)?
            .iter()
            .map(|txid| match places.get(txid) {
                Some((created_at, rank)) => ExternalReference::Position(ExternalPosition {
                    height_gap: height - created_at,
                    rank: *rank,
                }),
                None => ExternalReference::Verbatim,
            })
            .collect();
        let positioned = position_external_txids(&packed, height, &references, &table)?;
        packed_bytes += packed.len();
        positioned_bytes += positioned.len();

        // And back, with the table alone.
        assert_eq!(read_back(&positioned, height, &table)?, block);

        let mut txids = Vec::new();
        for (rank, each) in (0..).zip(BlockView::decode_exact(block)?.transaction_identifiers()) {
            let txid = *each.txid.as_hash().as_bytes();
            places.insert(txid, (height, rank));
            txids.push(txid);
        }
        table.0.push(txids);
    }
    println!("{packed_bytes} bytes packed, {positioned_bytes} with positions");
    assert!(positioned_bytes < packed_bytes);
    Ok(())
}
```

A positioned block is not compressed: give it to zstd, as any packed one.

## Do not forget the table

It takes 32 bytes for each transaction of the chain. You win when transactions have more than one input that spends an earlier block, and more so if you need that table anyway, to find a transaction by its txid.

## What it costs

A block can no longer be read alone: it needs the table, for every height below it. Lose the table, and the txids are lost with it. Keep it with the same care as the blocks.

## When the chain changes

**A block opens only with the table it was written with.** After a reorganisation, the table holds other txids at the same places, and a block that names one of the old ones is refused, with `PositionError::TxidsChecksumMismatch` most of the time. It is not lost if you still have the old txids. So keep the last blocks packed, without positions, as long as they can still be replaced. Nodes that delete old blocks keep the last 288 at least: do the same.

The checksum is made for accidents. If the table or the blocks come from somebody else, compare the Merkle root with the header, as `read_back` does.
