<!-- title: Compute a txid and a Merkle root in Rust -->
<!-- description: Txids, block hashes, SHA-256, RIPEMD-160 and Merkle roots of Bitcoin in Rust, and why a hash is shown with its bytes reversed. -->
# Hashes and Merkle roots

A txid, a wtxid, a block hash and a Merkle root are all 32 bytes, and mixing them up is an easy mistake. Here each one has its type: the compiler refuses a txid where a block hash is expected.

```rust
use bitcoin2050_primitives::{Block, DecodeError, Hash256, Txid, compute_merkle_root};

/// The txids of a block, if they are those of its header.
fn txids_of(bytes: &[u8]) -> Result<Option<Vec<Txid>>, DecodeError> {
    let block = Block::decode_exact(bytes)?;
    let txids: Vec<Txid> = block.transactions.iter().map(|each| each.txid()).collect();
    let computed = compute_merkle_root(&txids);
    let are_its_own = computed.root() == block.header.merkle_root && !computed.is_mutated();
    Ok(are_its_own.then_some(txids))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The header holds one hash for all the transactions.
    let txids = txids_of(&std::fs::read("block.raw")?)?.ok_or("other transactions")?;

    // A hash is shown with its last byte first, and read back in the same way.
    for txid in &txids {
        let shown = txid.to_string();
        println!("{shown}");
        assert_eq!(shown.parse::<Txid>()?, *txid);
    }

    // Any bytes, hashed as Bitcoin does: SHA-256 twice.
    println!("{}", Hash256::double_sha256(b"hello").to_display_hex());
    Ok(())
}
```

`Block::compute_merkle_root` does the first part in one call. To know that a block is whole, take `Block::integrity`: this root leaves out the signatures of segwit, which are under another one, and it compares both.

## Prove that one item is in a list

Whoever has the root can check one item, without seeing the others:

```rust
use bitcoin2050_primitives::{Hash256, MerkleProof, Txid, compute_merkle_root};

/// The words in front matter: without them, two hashes of the tree side by side would pass for a file of 64 bytes.
fn hash_of(content: &str) -> Txid {
    Txid::from_hash(Hash256::double_sha256(format!("a file: {content}").as_bytes()))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let files = ["contract.pdf", "invoice.pdf", "photo.jpg"];
    let hashes = files.map(hash_of);
    let root = compute_merkle_root(&hashes).root();

    let proof = MerkleProof::for_item(&hashes, 1).ok_or("no such item")?;
    assert_eq!(proof.root_from(&hashes[1]), root);
    Ok(())
}
```

To send a proof, send its `position` and its `siblings`; `from_parts` takes them back, and refuses a position that a tree of that height does not have. For a transaction given by a stranger, decode it before you hash it: 64 bytes that are no transaction can be two hashes of the tree side by side.

## A block that is not what it seems

When a level of the tree has an odd number of nodes, the last one is paired with itself. So two different lists of transactions can have the same root (CVE-2012-2459): repeat the last transactions of a block, and the header still matches.

`is_mutated` tells you. Refuse such a block, but do not remember its hash as invalid: the true block has the same one.

It covers that case only. There is another one, with a transaction of 64 bytes that is really two hashes of the tree. For a block that comes from a stranger, take `check_block_mutation` of [`validation`](../validation/a-received-block.md), which looks for both, and for the witnesses too.

## The order of hashes

`Ord` compares the bytes as they are stored, to sort or to search. It is not the order of the numbers that the proof of work compares. For that, take `check_proof_of_work` of [`consensus`](../consensus/README.md).

## SHA-256 and the others

```rust
use bitcoin2050_primitives::{Sha256, ripemd160};

/// HASH160: what a P2PKH address holds of a public key.
fn hash160(public_key: &[u8]) -> [u8; 20] {
    ripemd160(&Sha256::digest(public_key))
}

fn main() {
    // In one call, or piece by piece.
    let mut hasher = Sha256::new();
    hasher.update(b"hel");
    hasher.update(b"lo");
    assert_eq!(hasher.finalize(), Sha256::digest(b"hello"));
    println!("{:02x?}", hash160(&[0x02; 33]));
}
```

`Sha256` uses the instructions of the processor when it has them, on ARM and on x86, with the feature `std`, which is there by default; `backend` says which. `sha1` is there for the opcode `OP_SHA1` only: collisions are known, never build anything on it.
