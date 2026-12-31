<!-- title: Why is a Bitcoin header refused? high-hash, time-too-new -->
<!-- description: Read the reason a Bitcoin header is refused in Rust, in the words nodes write in their logs, and tell a final refusal from one to retry later. -->
# Know why a header is refused

The proof of work of the first block is real. With one number changed, it is not:

```rust
use bitcoin2050_consensus::{HeaderRuleViolation, NetworkParameters, check_proof_of_work};
use bitcoin2050_primitives::{BlockHash, BlockHeader, Hash256, MerkleRoot};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let merkle_root: MerkleRoot =
        "4a5e1e4baab89f3a32518a88c31bc87f618f76673e2cc77ab2127b7afdeda33b".parse()?;
    let mut header = BlockHeader {
        version: 1,
        previous_block_hash: BlockHash::from_hash(Hash256::ZERO),
        merkle_root,
        time: 1_231_006_505,
        bits: 0x1d00_ffff,
        nonce: 2_083_236_893,
    };
    assert!(check_proof_of_work(&header, &NetworkParameters::MAINNET).is_ok());

    header.nonce += 1;
    if let Err(refusal) = check_proof_of_work(&header, &NetworkParameters::MAINNET) {
        assert!(matches!(refusal, HeaderRuleViolation::HashAboveTarget { .. }));
        assert_eq!(refusal.reject_reason(), "high-hash");
        println!("{}: {refusal}", refusal.rule().identifier);
    }
    Ok(())
}
```

`reject_reason` gives the words that nodes write in their logs, so that you can compare. The variant is more precise: five different faults are all `high-hash`. For a person, `explanation` says the fault with its values: "its difficulty is 0x207fffff, and 0x1d00ffff is expected at height 2016".

## A verdict, or no verdict

`check_header` can fail in two ways, and only the first one says something about the header:

```rust
use bitcoin2050_consensus::HeaderCheckError;

enum Decision {
    /// Refuse it, and remember its hash.
    RefuseForGood,
    /// Refuse it now, but ask again later.
    TryLater,
    /// The header was not judged: my own chain has a hole.
    LookAtMyChain,
}

fn decide(error: &HeaderCheckError) -> Decision {
    match error {
        HeaderCheckError::Invalid(violation) if violation.is_deterministic() => {
            Decision::RefuseForGood
        }
        HeaderCheckError::Invalid(_) => Decision::TryLater,
        HeaderCheckError::Context(_) => Decision::LookAtMyChain,
    }
}
```

One rule only depends on the clock: a header may not be more than two hours ahead of it, `time-too-new`. Such a header can become valid. If you remember it as invalid, you may refuse the chain that everyone follows.

[Errors](errors.md) has the list of the rules.
