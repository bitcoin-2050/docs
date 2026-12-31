<!-- title: From a block template to a mined Bitcoin block, in Rust -->
<!-- description: Turn a Bitcoin block template into a block in Rust: a coinbase that pays you, an extra nonce, the Merkle root and the proof of work, checked before you send it. -->
# Mine it

A template has a coinbase that pays the script of your request. Its Merkle root and its nonce are zero: whoever mines fills them. To change the coinbase, keep three things:

- **the height**, at the start of its script;
- **the output that commits to the witnesses**: without it, the block is refused as soon as it holds a segwit transaction;
- **the amount**: `coinbase_value` is the most you can claim, subsidy and fees together. What you do not claim is lost for ever.

**Not checked here:** the new coinbase. Put it back in the template and call `TemplateBuilder::check`, as below, before a miner works on it.

```rust
use std::error::Error;

use bitcoin2050_block_template::{BlockTemplate, TemplateBuilder, TemplateChain};
use bitcoin2050_consensus::{NetworkParameters, UnixTimeSeconds, check_proof_of_work};
use bitcoin2050_primitives::Block;

/// The template with a coinbase that pays `script`, and holds `extra_nonce` to give more blocks to
/// try than the nonce of the header can.
fn paying(
    builder: &TemplateBuilder<'_, impl TemplateChain>,
    template: &BlockTemplate,
    script: &[u8],
    extra_nonce: u64,
    now: UnixTimeSeconds,
) -> Result<BlockTemplate, Box<dyn Error>> {
    let mut changed = template.clone();
    let input = changed.coinbase.inputs.first_mut().ok_or("a coinbase has an input")?;
    // After the height: a push of eight bytes.
    input.script_sig.push(8);
    input.script_sig.extend_from_slice(&extra_nonce.to_le_bytes());
    let reward = changed.coinbase.outputs.first_mut().ok_or("a coinbase has an output")?;
    reward.script_pubkey = script.into();

    builder.check(&changed, now)?;
    Ok(changed)
}

/// The block, once a nonce gives it a hash low enough. `None` if none does: change the extra nonce.
fn mine(template: &BlockTemplate, network: &NetworkParameters) -> Option<Block> {
    let mut block = template.to_block(); // with its Merkle root
    for nonce in 0..=u32::MAX {
        block.header.nonce = nonce;
        if check_proof_of_work(&block.header, network).is_ok() {
            return Some(block);
        }
    }
    None
}
```

To pay several addresses, do not write the outputs yourself: ask for their room with `AssemblerOptions::with_room_for` before you build the template, then call `template.pay` with the share of each. It refuses shares that do not add up to the reward, and a block that would be too heavy.

On regtest, two nonces are enough on average. On the main network this loop would find nothing: machines made for it do the same work, with a header that your software prepares.

## The time

You may move the time of the header forward while you mine, up to two hours after the clock of the nodes, and never before `minimum_time`. On the test networks where the difficulty depends on the time, ask for a new template.

## Before you send it

Judge the whole block as if a stranger had sent it: see [Check a block just received](../validation/a-received-block.md). If it is refused there, you know why. The others refuse it as well, and may close the connection.
