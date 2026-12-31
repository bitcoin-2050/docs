<!-- title: Answer getblocktemplate in Rust: the JSON miners read (BIP22) -->
<!-- description: Write the result of getblocktemplate in Rust from a Bitcoin block template: BIP22, BIP23 and BIP145 fields, long polling, version bits and signet. -->
# Answer getblocktemplate

Mining software asks a node for `getblocktemplate`, and reads a JSON object ([BIP22](https://github.com/bitcoin/bips/blob/master/bip-0022.mediawiki), [BIP23](https://github.com/bitcoin/bips/blob/master/bip-0023.mediawiki), [BIP145](https://github.com/bitcoin/bips/blob/master/bip-0145.mediawiki)). This writes it:

```rust
use bitcoin2050_block_template::json::JsonWriter;
use bitcoin2050_block_template::template_json::{
    ChainTemplateFields, ResponseContext, write_template_result,
};
use bitcoin2050_block_template::versionbits::gbt_status;
use bitcoin2050_block_template::{BlockTemplate, TemplateChain, TemplateError};
use bitcoin2050_consensus::BlockHeight;

/// The value of `result` for a client that named `client_rules`, or `None` if it does not know segwit:
/// it would make blocks that nodes refuse.
fn answer(
    chain: &impl TemplateChain,
    template: &BlockTemplate,
    client_rules: &[&str],
    mempool_changes: u64,
) -> Result<Option<Vec<u8>>, TemplateError> {
    if !client_rules.contains(&"segwit") {
        return Ok(None);
    }
    let context = ResponseContext {
        gbt_status: &gbt_status(chain, BlockHeight::new(chain.tip().height))?,
        client_rules,
        transactions_updated: mempool_changes,
        current_time: i64::from(template.header.time),
    };
    let mut json = JsonWriter::with_capacity(1 << 20);
    write_template_result(&mut json, template, &context, ChainTemplateFields::default());
    Ok(Some(json.into_bytes()))
}
```

The server around it, the envelope of the answer and `submitblock` are yours.

- **Long polling.** `longpollid` is the hash of the last block and `transactions_updated`. When a client sends one back, answer once either has changed.
- **The time.** `current_time` is that of the header. For a template that you have kept for a while, give the clock instead: a time before the earliest that nodes accept is written as that one. On a testnet, where a late block is easier to mine, the bits of the header go with its time: change both together, or build again.
- **An old template.** Call `gbt_status` on the chain of the template. If a block arrived in between, build again: do not mix the two.
- **A signet.** Give its challenge in `ChainTemplateFields`. The client must then know the rule `signet`.
- **Soft forks that miners signal** come from `TemplateChain::deployments`. By default there are none.

`JsonWriter` writes these few kinds of values without building a tree first. It is there for this answer, and you can use it for the rest of yours.
