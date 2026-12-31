<!-- title: Bitcoin network parameters in Rust: ports, magic, seeds -->
<!-- description: The parameters of Bitcoin mainnet, testnet3, testnet4, signet and regtest in Rust: ports, message start, DNS seeds, genesis hash and activation heights. -->
# Know a network

`NetworkParameters` holds what the rules read. `ChainParameters` holds what a node needs besides: whom to talk to, and how to recognise the chain.

```rust
use bitcoin2050_consensus::{BlockHeight, ChainParameters, Network, NetworkParameters};

fn main() {
    for chain in [
        ChainParameters::MAINNET,
        ChainParameters::TESTNET3,
        ChainParameters::TESTNET4,
        ChainParameters::SIGNET,
        ChainParameters::REGTEST,
    ] {
        println!("{:?}: port {}", chain.network(), chain.default_port());
        println!("  first block {}", chain.genesis_block_hash());
        println!("  messages start with {:02x?}", chain.message_start());
        println!("  seeds {:?}", chain.dns_seeds());
    }

    // From a network to its rules.
    let rules = NetworkParameters::for_network(Network::Mainnet);
    assert_eq!(rules.bip34_height(), BlockHeight::new(227_931));
    assert_eq!(rules.segwit_height(), BlockHeight::new(481_824));
}
```

## The heights where the rules start

| Rule | Mainnet | Testnet3 | Testnet4 and signet | Regtest |
| --- | ---: | ---: | ---: | ---: |
| `bip34_height` | 227,931 | 21,111 | 1 | 1 |
| `bip66_height` | 363,725 | 330,776 | 1 | 1 |
| `bip65_height` | 388,381 | 581,885 | 1 | 1 |
| `csv_height` | 419,328 | 770,112 | 1 | 1 |
| `segwit_height` | 481,824 | 834,624 | 1 | 0 |

For the rules of the scripts, see [Verify an old block](../script/old-blocks.md).

## What decides nothing

Two values of `ChainParameters` help a node go faster, and never make a block valid or invalid:

- `minimum_chain_work`: a chain with less work than this is not the one of the network;
- `assumed_valid_block`: a block whose scripts were verified by those who chose the value. A node that skips the scripts before it trusts them. To trust nobody, verify every script.

They are those that nodes had when the version of the crate you use was made. A chain grows: they get old, and stay true.

## Testnet3

Nodes still follow it, and a release to come will drop it: for something new, take testnet4. On both, a block that comes more than twenty minutes after the one before may be easy; on testnet3, such a block at the end of a period makes the whole next period easy, and testnet4 was made without that.
