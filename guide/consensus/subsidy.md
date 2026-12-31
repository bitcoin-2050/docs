<!-- title: Bitcoin block subsidy and halvings in Rust -->
<!-- description: The new bitcoins a block may create at any height, in Rust, with the halvings of mainnet, the test networks and regtest, and the total supply. -->
# Know what a block may create

A miner may claim the fees of the block and some new coins, the subsidy. It is halved every 210,000 blocks:

```rust
use bitcoin2050_consensus::{BlockHeight, NetworkParameters, block_subsidy_sats};

fn main() {
    let subsidy_at = |height| {
        block_subsidy_sats(BlockHeight::new(height), &NetworkParameters::MAINNET)
    };
    assert_eq!(subsidy_at(0), 5_000_000_000);
    assert_eq!(subsidy_at(209_999), 5_000_000_000);
    assert_eq!(subsidy_at(210_000), 2_500_000_000);
    assert_eq!(subsidy_at(840_000), 312_500_000);

    // The most that miners may ever claim, a little less than 21 million. Some claimed less.
    let halving = NetworkParameters::MAINNET.subsidy_halving_interval_blocks().get();
    let total: u64 = (0..64)
        .map(|period| u64::from(halving) * subsidy_at(period * halving))
        .sum();
    assert_eq!(total, 2_099_999_997_690_000);
}
```

The amounts are in satoshis. The test networks have the same schedule as mainnet, but for regtest, which halves every 150 blocks.

## The rule it serves

The outputs of the coinbase may not give more than the subsidy plus the fees of the block. This crate gives the first number. The fees need the coins that the block spends: [`validation`](../validation/README.md) adds them up.
