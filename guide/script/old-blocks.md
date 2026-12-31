<!-- title: Bitcoin script rules by block height: BIP16, BIP66, taproot -->
<!-- description: Which Bitcoin script rules apply to which block: P2SH, BIP66, BIP65, BIP112, segwit and taproot by height and network, with ScriptFlags::for_block. -->
# Verify an old block

A block follows the rules of its time. A signature that was valid in 2014 may be refused today, and the block that holds it is still valid. Ask for the rules of a block with its network, its height and its hash:

```rust
use bitcoin2050_consensus::{BlockHeight, Network};
use bitcoin2050_primitives::BlockHash;
use bitcoin2050_script::{ScriptFlags, ScriptRule};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let any_hash = BlockHash::default();
    let rules_at = |height| {
        ScriptFlags::for_block(Network::Mainnet, BlockHeight::new(height), &any_hash)
    };

    // Signatures are strict DER from block 363,725 on.
    assert!(!rules_at(363_724).enforces(ScriptRule::StrictDer));
    assert!(rules_at(363_725).enforces(ScriptRule::StrictDer));

    // A recent block has every rule.
    assert_eq!(rules_at(900_000), ScriptFlags::POST_TAPROOT);

    // This one spent a coin against the rules of P2SH, before they were rules.
    let exception: BlockHash =
        "00000000000002dc756eebf4f49723ed8d30cc28a5f108eb94b1ba88ac4f9c22".parse()?;
    let rules = ScriptFlags::for_block(Network::Mainnet, BlockHeight::new(1), &exception);
    assert!(!rules.enforces(ScriptRule::PayToScriptHash));
    Ok(())
}
```

## The height where each rule starts

| Rule | Mainnet | Testnet3 | Testnet4, signet and regtest |
| --- | ---: | ---: | ---: |
| P2SH (BIP16) | always | always | always |
| Strict DER (BIP66) | 363,725 | 330,776 | 1 |
| `OP_CHECKLOCKTIMEVERIFY` (BIP65) | 388,381 | 581,885 | 1 |
| `OP_CHECKSEQUENCEVERIFY` (BIP112) | 419,328 | 770,112 | 1 |
| Witness programs (BIP141, BIP143) | always | always | always |
| Empty dummy of multisig (BIP147) | 481,824 | 834,624 | 1, and 0 on regtest |
| Taproot (BIP341, BIP342) | always | always | always |

"Always" may look wrong: P2SH, segwit and taproot came years after the first block. They were added in a way that older blocks respect too, but for a few. It is simpler to apply them from the start, and to name these few.

## The blocks with rules of their own

Two blocks of mainnet and one of testnet3 broke one of these rules before it was one. Only their hash tells them, which is why `for_block` asks for it:

| Network | Block | Without |
| --- | --- | --- |
| Mainnet | `00000000000002dc756eebf4f49723ed8d30cc28a5f108eb94b1ba88ac4f9c22` | P2SH, witness, taproot |
| Mainnet | `0000000000000000000f14c35b2d841e986ab5441de8c585d5ffe55ea1e395ad` | taproot |
| Testnet3 | `00000000dd30457c001f4095d208cc1296b0eed002427aa599874af7a432b105` | P2SH, witness, taproot |

## Rules of your choice

`ScriptFlags::from_rules` takes a list. It refuses witness programs without P2SH, for a witness program can be inside a P2SH output: `ScriptFlagsError::WitnessWithoutPayToScriptHash`.
