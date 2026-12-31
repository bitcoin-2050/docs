<!-- title: Compute the Bitcoin difficulty and nBits in Rust -->
<!-- description: Compute the target of a Bitcoin block and the bits of the next one in Rust, with the retarget every 2,016 blocks and the exceptions of testnets. -->
# Compute the difficulty

The target is a number of 256 bits, and the hash of a header must not be above it. The header holds it in a short form of 32 bits, `bits`:

```rust
use bitcoin2050_consensus::{NetworkParameters, U256, derive_target, encode_compact};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // The bits of the first block, the easiest target of mainnet.
    let target = derive_target(0x1d00_ffff, &NetworkParameters::MAINNET)?;
    // Four zero bytes, 0xffff, then zeros.
    let expected = std::array::from_fn(|index| if (4..6).contains(&index) { 0xff } else { 0 });
    assert_eq!(target, U256::from_big_endian_bytes(expected));
    assert_eq!(encode_compact(target), 0x1d00_ffff);

    // An easier one is refused, whatever its form.
    assert!(derive_target(0x1e00_ffff, &NetworkParameters::MAINNET).is_err());
    Ok(())
}
```

## The next one

`expected_bits` gives the bits that the next header must carry. Every 2,016 blocks the target moves, by a factor of four at most, so that a block takes ten minutes on average. In between it stays:

```rust
use bitcoin2050_consensus::{
    AncestorHeader, BlockHeight, HeaderContext, NetworkParameters, UnixTimeSeconds, expected_bits,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A made-up chain, with a block every five minutes: twice too fast.
    let ancestors: Vec<AncestorHeader> = (0..2_016)
        .map(|height| AncestorHeader { time: 1_231_006_505 + height * 300, bits: 0x1d00_ffff })
        .collect();
    let next_bits = |parent_height| {
        let context = HeaderContext {
            network: &NetworkParameters::MAINNET,
            parent_height: BlockHeight::new(parent_height),
            ancestry: ancestors.as_slice(),
            current_time: UnixTimeSeconds::new(1_800_000_000),
        };
        expected_bits(1_231_700_000, &context)
    };
    // Block 2,015 is the last of the period, block 2,016 the first of the next one.
    assert_eq!(next_bits(2_014)?, 0x1d00_ffff);
    assert_eq!(next_bits(2_015)?, 0x1c7f_ef3f);
    Ok(())
}
```

The first argument is the time of the header to come. It only matters on the test networks where a block that comes more than twenty minutes after its parent may have the easiest target.

## Two details everyone keeps

- The duration of a period is measured from its first block to its last. That is 2,015 intervals and not 2,016: an old mistake that is now a rule.
- On testnet4 (BIP94), the new target starts from the first block of the period, not from the last.

## The number that everyone shows

`difficulty_of(bits)` gives it: 1 for the first block, 16,307 in January 2011. It is rounded, and no rule reads it: to compare two chains, compare their `ChainWork`.

## A quick look at many headers

`permitted_difficulty_transition` says whether the bits may go from one value to another at a height, without the headers in between. It is not a rule: a valid chain always passes it. It lets you drop early a chain whose difficulty jumps in a way that no valid chain does. On the test networks where a late block may be easy, testnet3, testnet4 and regtest, it says yes to everything.
