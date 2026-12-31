<!-- title: How cluster linearization works: minimum cuts and chunks -->
<!-- description: How the best order of a Bitcoin transaction cluster is found with minimum cuts, what bounds the time, what a hostile cluster gets, and what each error means. -->
# How it works

## The method

For a given fee rate, some transactions are worth more than their weight and some are worth less. Finding the group that gains the most, parents included, is a classic problem of graphs: a minimum cut. The crate cuts the cluster at its own average rate. If a part pays better than the whole, it goes first, and both parts are cut again in the same way. If none does, the whole is of one piece, and is split into the smallest groups that can be mined alone.

At the end, no other order earns more, at any size of block, unless the search was stopped: see [Safety](#safety). The pass that nodes run on each order they keep is then applied, so the result is the one they reach when they search long enough.

Fee rates are never divided. Two of them are compared by multiplying whole numbers, and equal rates are seen as equal.

## How it is tested

- Against a program that tries every possible order, on small clusters.
- Against the orders of nodes, on clusters from their own tests.
- With a fuzzing program: no order that it reads from arbitrary bytes ever beats the one found, and renaming the transactions changes nothing.

## Safety

Anyone can send transactions, so anyone can choose the shape of a cluster. The work is counted, without a clock, and stops at a limit: `DEFAULT_WORK_CAP_NODES`. No cluster of the samples in the tests comes near it. Past it, the cluster gets a simpler order: again and again, the transaction whose parents and itself pay the best together. It is valid, and `quality` says `WorkCapFallback`.

The same cluster always gives the same result, whatever the machine and its load.

You choose the limit with `Linearizer::with_work_cap`. `WorkCap::Unlimited` always finds the best order: do not use it on what comes from the network.

If a cluster gives an order that can be beaten and says `Optimal`, or takes longer than its limit, use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/mempool-cluster).

## Errors

| Error | It means | Do |
| --- | --- | --- |
| `FeeRateError::WeightOutOfRange` | a weight below 1, or above what one transaction can weigh | check the unit: weight, not bytes |
| `FeeRateError::FeeOutOfRange` | a fee that no transaction can pay, often one raised by hand | bring it back into the range, or leave the transaction out |
| `GraphError::PositionOutOfRange` | more than 64 transactions, or a parent at a place above 63 | split, or refuse what makes the cluster too large |
| `GraphError::UnknownParent` | a parent at a place without a transaction | if it is in a block already, leave it out of the parents |
| `GraphError::DependencyCycle`, `SelfDependency` | a transaction depends on itself | the list is wrong: no such transactions exist |
| `GraphError::DuplicatePosition` | two transactions at the same place | the list is wrong |
| `GraphError::NotOneTransaction`, `FillBlockError::NotOneTransaction` | a weight of nothing, which has no rate, or the total of several transactions | give the fee and the weight of each one, from `FeeAndWeight::transaction` |
| `FillBlockError::DependsOnItself`, `DependencyCycle` | a transaction of the list given to `fill_block` depends on itself, or on one that depends on it | the error gives their places in your list |
| `FillBlockError::UnknownParent` | a transaction names a parent that is not in your list | if it is in a block already, leave it out of the parents |
| `FillBlockError::ClusterTooLarge` | more than 64 transactions of your list depend on each other | leave some out: no node keeps so many |
| `FillBlockError::NegativeRoom` | the room given to `fill_block` is below zero | look for the subtraction that went too far |
| `FallbackOrderError`, `LinearizeError::FallbackOrderMismatch` | the order of arrival is not that of these transactions | make it again when the cluster changes |
| `LinearizationError` | an order that you gave puts a child before its parent, forgets one, or names one twice | the error names it |
| `LinearizeError::Internal` | a fault of the crate | report it |
