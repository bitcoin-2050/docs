<!-- title: Validate a chain of Bitcoin headers in Rust -->
<!-- description: Follow a chain of Bitcoin block headers in Rust: check that each names its parent, then its work, difficulty, time and version with check_header. -->
# Check a header

`check_header` says whether a header may come after those you accepted: its work, its difficulty, its time and its version.

**Not checked here:** the block behind the header, and whether this chain is the one of the network: see [Headers from strangers](safety.md).

The rules of a header depend on those before it: the difficulty on the last period, the time on the eleven headers before. So you keep the time and the target of each header you accepted, and give them with the next one.

This program follows the first headers of Bitcoin:

```rust
use bitcoin2050_consensus::{
    AncestorHeader, BlockHeight, HeaderContext, NetworkParameters, UnixTimeSeconds, check_header,
};
use bitcoin2050_primitives::{BlockHash, BlockHeader, ByteReader};

/// The headers accepted so far, from the first block on.
struct Chain {
    /// At position `height`, what the rules read of the header at that height.
    ancestors: Vec<AncestorHeader>,
    tip_hash: BlockHash,
}

impl Chain {
    fn starting_at(first: &BlockHeader) -> Chain {
        Chain {
            ancestors: vec![AncestorHeader::from_header(first)],
            tip_hash: first.block_hash(),
        }
    }

    fn accept(
        &mut self,
        header: &BlockHeader,
        now: UnixTimeSeconds,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if header.previous_block_hash != self.tip_hash {
            return Err("this header does not follow the last one".into());
        }
        let parent_height = u32::try_from(self.ancestors.len())? - 1;
        let context = HeaderContext {
            network: &NetworkParameters::MAINNET,
            parent_height: BlockHeight::new(parent_height),
            ancestry: self.ancestors.as_slice(),
            current_time: now,
        };
        check_header(header, &context)?;
        self.ancestors.push(AncestorHeader::from_header(header));
        self.tip_hash = header.block_hash();
        Ok(())
    }
}

/// The headers of blocks 0, 1 and 2.
const HEADERS: [&str; 3] = [
    "0100000000000000000000000000000000000000000000000000000000000000000000003ba3edfd7a7b12b2\
     7ac72c3e67768f617fc81bc3888a51323a9fb8aa4b1e5e4a29ab5f49ffff001d1dac2b7c",
    "010000006fe28c0ab6f1b372c1a6a246ae63f74f931e8365e15a089c68d6190000000000982051fd1e4ba744\
     bbbe680e1fee14677ba1a3c3540bf7b1cdb606e857233e0e61bc6649ffff001d01e36299",
    "010000004860eb18bf1b1620e37e9490fc8a427514416fd75159ab86688e9a8300000000d5fdcc541e25de1c\
     7a5addedf24858b8bb665c9f36ef744ee42c316022c90f9bb0bc6649ffff001d08d2bd61",
];

/// The header that `text` writes in hexadecimal.
fn header(text: &str) -> Result<BlockHeader, Box<dyn std::error::Error>> {
    let bytes = from_hex(text).ok_or("not hexadecimal")?;
    Ok(BlockHeader::decode(&mut ByteReader::new(&bytes))?)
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
    let now = UnixTimeSeconds::new(1_800_000_000);
    let [first, second, third] = HEADERS;

    let mut chain = Chain::starting_at(&header(first)?);
    chain.accept(&header(second)?, now)?;
    chain.accept(&header(third)?, now)?;
    println!("height {}, {}", chain.ancestors.len() - 1, chain.tip_hash);

    // The same header again does not follow itself, and the chain does not move.
    assert!(chain.accept(&header(third)?, now).is_err());
    assert_eq!(chain.ancestors.len(), 3);
    Ok(())
}
```

## The parts

- **The parent.** `check_header` does not compare `previous_block_hash` with anything: you are the one who knows the parent.
- **The ancestry.** A slice of `AncestorHeader`, from the first block on, is the simplest. If your headers are elsewhere, implement `HeaderAncestry`: one method, which gives the header at a height. On a fork, answer for the branch of the parent, not for your best chain.
- **The clock.** One rule needs the time. The crate reads no clock, so you give it.
- **The network.** `NetworkParameters` has a constant for each: `MAINNET`, `TESTNET3`, `TESTNET4`, `SIGNET`, `REGTEST`.

## In two steps

A header alone is enough to check its work, before you know its parent. `check_proof_of_work` does that part and `check_contextual_header` the rest; `check_header` is one then the other. Check the work first: it costs one hash to you, and a real effort to whoever would flood you.
