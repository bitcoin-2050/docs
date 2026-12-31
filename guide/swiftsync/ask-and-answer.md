<!-- title: BIP455 getbspent and bspent messages in Rust -->
<!-- description: Ask a Bitcoin peer for the coins that a block spent, and answer such a request in Rust, with the two messages of the draft BIP455. -->
# Ask for coins, and answer

Two messages carry the coins that a block spent, from the peer that has them to the one that checks the history.

**Not checked here:** that the coins of an answer are true. A peer can invent them: only the sums at the end of [Check a chain](check-a-chain.md) say it.

A node keeps the coins that each block spent, in its `rev*.dat` files. A peer that checks the history asks for them with the messages of BIP455, a draft: a node that does not know them gives no answer.

```rust
use bitcoin2050_primitives::BlockHash;
use bitcoin2050_swiftsync::{
    BlockUndo, Cutoff, GetSpentCoins, SpentCoinsMessage, decode_block_undo, encode_block_undo,
};
use bitcoin2050_utxo_store::Coin;

/// The server: the answer to `request`, from the undo record of the block it asks for.
fn answer(
    request: &[u8],
    record_of: impl Fn(&BlockHash) -> Option<Vec<u8>>,
) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let request = GetSpentCoins::decode(request)?;
    let record = record_of(&request.block_hash).ok_or("I do not have this block")?;
    let undo = decode_block_undo(&record)?;
    let message = SpentCoinsMessage::of_block_undo(request.block_hash, &undo, request.cutoff);
    Ok(message.encode()?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // What the server has: the record of a block that spent one coin.
    let coin = Coin {
        height: 170,
        is_coinbase: false,
        amount_sats: 1_000_000_000,
        script_pubkey: vec![0x51].into(),
    };
    let record = encode_block_undo(&BlockUndo { transactions: vec![vec![coin]] })?;
    let known_hash = BlockHash::default();

    // The client asks, and reads the answer.
    let request = GetSpentCoins { block_hash: known_hash, cutoff: Cutoff::AllCoins }.encode();
    let message = answer(&request, |hash| (*hash == known_hash).then(|| record.clone()))?;
    let received = SpentCoinsMessage::decode(&message)?;
    // An answer about another block is no answer.
    assert_eq!(received.block_hash, known_hash);
    let amounts: Vec<u64> = received.coins.iter().map(|spent| spent.coin.amount_sats).collect();
    assert_eq!(amounts, [1_000_000_000]);
    Ok(())
}
```

The names of the messages are `getbspent` and `bspent`. To carry them, see [`p2p`](../p2p/README.md): its connections send and receive messages it does not know by their name and their bytes.

## Ask for less

Most coins are spent soon after they are made. A client that keeps the outputs of its last blocks asks only for the older coins, with `Cutoff::CreatedBefore` and a height. The coins of the answer say which input they are for.

## What the answer is worth

Nothing, by itself. The message is refused only for what no honest peer can send. Whether the coins are true, the sums say at the end.
