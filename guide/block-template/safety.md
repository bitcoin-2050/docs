<!-- title: What can stop a Bitcoin miner: templates, coinbase, mempool -->
<!-- description: What makes a Bitcoin miner lose blocks: a mempool with one invalid transaction, an old template, a coinbase that claims too little, and how to avoid each. -->
# What can stop a miner

A miner without a valid template earns nothing. Here is what can happen, from the most common.

## One bad transaction

If the transactions chosen hold one that a block cannot, `build` gives `TemplateError::Invalid` and no template. It should not happen when each transaction is [checked on arrival](waiting-transactions.md). If it does, mine an empty block rather than nothing, and look for the fault:

```rust
use bitcoin2050_block_template::{
    BuiltTemplate, ChunkSource, TemplateBuilder, TemplateChain, TemplateContents, TemplateError,
    TemplateRequest,
};

/// A template with transactions, or without any if one of them is invalid.
fn always_a_template(
    builder: &TemplateBuilder<'_, impl TemplateChain>,
    mempool: &impl ChunkSource,
    request: &TemplateRequest<'_>,
) -> Result<BuiltTemplate, TemplateError> {
    let refusal = match builder.build(mempool, request) {
        Err(refusal @ (TemplateError::Invalid(_) | TemplateError::InconsistentMempool(_))) => refusal,
        outcome => return outcome,
    };
    eprintln!("the mempool is wrong, mining an empty block: {refusal}");
    let mut empty = *request;
    empty.options.contents = TemplateContents::CoinbaseOnly;
    builder.build(mempool, &empty)
}
```

## An old template

A block that does not follow the last one is worth nothing, or nearly. Build again as soon as a block is connected.

## A wrong script in the coinbase

The crate does not know whose script you give. A mistake in it sends the whole reward to nobody, or to anybody. Make it from an address with [`primitives`](../primitives/addresses.md), and mine a block on regtest that you then spend.

## A chain or a cache that lies

The builder believes `TemplateChain`: a coin that is not really unspent makes a block that nodes refuse, with no error here. It believes the `ScriptExecutionCache` too: insert a wtxid only after its scripts passed, under those rules.

It chooses the transactions by the fees and the weights that your entries give. The check that follows computes them again: a wrong one gives no template.

## Report a fault

A template that passes the checks and that nodes refuse is a vulnerability. Do not open an issue: use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/block-template).
