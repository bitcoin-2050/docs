<!-- title: Child pays for parent: order a cluster of Bitcoin transactions -->
<!-- description: Find in Rust the best mining order of Bitcoin transactions that spend each other: which ones go together, what each one really pays, how to fill a block. -->
# Find the best order

The first transaction pays too little. The second spends it, and pays a lot. The third depends on nobody's fee but its own:

**Not checked here:** the transactions. The crate believes the fees, the weights and the parents that you give.

```rust
use std::error::Error;

use bitcoin2050_mempool_cluster::{
    Chunk, DependencyGraph, FallbackOrder, FeeAndWeight, LinearizationQuality, linearize,
};

/// A waiting transaction. `parents` are the places in the list of those it spends.
struct Waiting {
    fee_sats: i64,
    weight_units: i64,
    parents: Vec<usize>,
}

/// The groups to mine, the best paid first.
fn best_groups(waiting: &[Waiting]) -> Result<Vec<Chunk>, Box<dyn Error>> {
    let mut list = Vec::new();
    for each in waiting {
        let pays = FeeAndWeight::transaction(each.fee_sats, each.weight_units)?;
        list.push((pays, each.parents.as_slice()));
    }
    let cluster = DependencyGraph::of_list(&list)?;

    let best = linearize(&cluster, &FallbackOrder::by_position())?;
    if best.quality != LinearizationQuality::Optimal {
        println!("a costly cluster: this order is good, and maybe not the best");
    }
    Ok(best.chunks)
}

fn main() -> Result<(), Box<dyn Error>> {
    let groups = best_groups(&[
        Waiting { fee_sats: 200, weight_units: 800, parents: vec![] },
        Waiting { fee_sats: 9_000, weight_units: 600, parents: vec![0] },
        Waiting { fee_sats: 1_000, weight_units: 500, parents: vec![1] },
    ])?;

    for group in &groups {
        let places: Vec<usize> =
            group.transactions.iter().map(|position| position.index()).collect();
        println!("{places:?}: {}", group.fee_and_weight);
    }
    // The first two together, then the third.
    let fees: Vec<i64> = groups.iter().map(|group| group.fee_and_weight.fee_sats()).collect();
    assert_eq!(fees, [9_200, 1_000]);
    Ok(())
}
```

A **chunk** is a group to take whole or leave whole. Chunks come best paid first. So:

- to build a block, take chunks from the start;
- to free some memory, drop chunks from the end;
- what a transaction really pays is the rate of its chunk: here, the first one pays 9,200 satoshis for 1,400 weight units, not 200 for 800.

`ClusterLinearization::mempool_order` gives the transactions one by one, parents first.

Weights are in weight units. If you have virtual bytes, four units make one.

## Fill a block

`fill_block` takes all the transactions that wait, however many, and finds the clusters by itself:

```rust
use bitcoin2050_mempool_cluster::{FeeAndWeight, FillBlockError, fill_block};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let waiting: [(FeeAndWeight, &[usize]); 3] = [
        (FeeAndWeight::transaction(200, 800)?, &[]),
        (FeeAndWeight::transaction(9_000, 600)?, &[0]),
        (FeeAndWeight::transaction(1_000, 500)?, &[]),
    ];

    // Room for 1,500 weight units: the two that go together, and nothing more. That of a real block is
    // 3,992,000: the 4,000,000 of the network, less 8,000 for the header and the coinbase.
    let block = fill_block(&waiting, 1_500)?;
    assert_eq!(block.transactions, [0, 1]);
    assert_eq!((block.fee_sats, block.weight_units), (9_200, 1_400));

    let unknown_parent = fill_block(&[(FeeAndWeight::transaction(200, 800)?, &[7])], 1_500);
    assert_eq!(unknown_parent, Err(FillBlockError::UnknownParent { child: 0, parent: 7 }));
    Ok(())
}
```

At each step it takes the best paid of the chunks that are left. A chunk that does not fit is skipped with the ones after it in the same cluster, for they may depend on it. To do it yourself, `compare_fee_rates` compares two rates exactly, without a division.

Building a block again and again, as transactions come and go, is the work of [`block-template`](../block-template/README.md): it keeps the order ready.

## Many clusters

A `Linearizer` keeps its memory from one cluster to the next. Order again only the clusters that change.

## The same order as nodes

When two orders pay the same, nodes choose by the txids, the smallest first, compared byte by byte as they are stored and not as they are shown. To choose as they do, give the transactions in that order: `FallbackOrder::by_position` then follows it. The order itself pays the same.
