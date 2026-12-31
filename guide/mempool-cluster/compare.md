<!-- title: Is a Bitcoin fee replacement worth it? Compare fee-rate diagrams -->
<!-- description: Compare two versions of a cluster of Bitcoin transactions in Rust with fee-rate diagrams: is a miner better off with the replacement, at every block size? -->
# Compare two versions

Somebody replaces a transaction by another. Is the miner better off? The total fee is not enough to say: the new version may pay more in all, and less in the first bytes, which are the ones sure to be mined. A fee-rate diagram says what a version earns for each size of block. Compare the two:

**Not checked here:** the rest of what nodes ask before they accept a replacement, such as fees that are not lower in total, and that pay for sending it again (rules 3 and 4 of [BIP125](https://github.com/bitcoin/bips/blob/master/bip-0125.mediawiki)).

```rust
use std::error::Error;

use bitcoin2050_mempool_cluster::{
    DependencyGraph, DiagramComparison, FallbackOrder, FeeAndWeight, FeeRateDiagram, linearize,
};

fn earnings(cluster: &DependencyGraph) -> Result<FeeRateDiagram, Box<dyn Error>> {
    let best = linearize(cluster, &FallbackOrder::by_position())?;
    Ok(FeeRateDiagram::of_linearization(cluster, &best.mempool_order)?)
}

/// Whether the miner earns at least as much at every size, and more at some.
fn is_better(before: &DependencyGraph, after: &DependencyGraph) -> Result<bool, Box<dyn Error>> {
    Ok(earnings(after)?.compare(&earnings(before)?) == DiagramComparison::Better)
}

fn main() -> Result<(), Box<dyn Error>> {
    let before = DependencyGraph::of_list(&[(FeeAndWeight::transaction(5_000, 600)?, &[])])?;

    let pays_more = DependencyGraph::of_list(&[(FeeAndWeight::transaction(6_000, 600)?, &[])])?;
    assert!(is_better(&before, &pays_more)?);

    // More in total, and less for each byte: a small block earns less with it.
    let larger = DependencyGraph::of_list(&[(FeeAndWeight::transaction(6_000, 2_400)?, &[])])?;
    assert!(!is_better(&before, &larger)?);
    assert_eq!(earnings(&larger)?.compare(&earnings(&before)?), DiagramComparison::Incomparable);
    Ok(())
}
```

| `DiagramComparison` | It means |
| --- | --- |
| `Better` | at least as much everywhere, and more somewhere |
| `Worse` | the opposite |
| `Equal` | the same everywhere |
| `Incomparable` | more for some sizes, less for others |

## When several clusters change

A replacement can remove transactions from several clusters. Then compare all that is touched: put the chunks of the clusters before in one list, those after in another, each sorted with the best rate first, and make the two diagrams with `FeeRateDiagram::from_chunk_fee_rates`. It takes what 64 transactions can weigh and pay in total, and refuses more.
