<!-- title: Write a Bitcoin spending condition in miniscript with Rust -->
<!-- description: From or_d(pk(A),and_v(v:pk(B),older(4320))) to a P2WSH script and its witness in Rust, with the largest size of the spending known before anybody pays. -->
# Write a condition and spend it

Alice spends when she wants. If she loses her key, Bob can, once the output is 4,320 blocks old, about a month.

**Not checked here:** the signatures. The library asks for them and puts them in their place; whether they are right is for [`script`](../script/README.md) to say.

```rust
use std::error::Error;

use bitcoin2050_miniscript::{Miniscript, Satisfier, ScriptContext};

type Key = [u8; 33];

/// What Bob has.
struct Bob {
    key: Key,
    signature: Vec<u8>,
    blocks_waited: u32,
}

/// Locks in time have this bit (BIP68). Bob counts in blocks.
const LOCK_IN_TIME: u32 = 1 << 22;

impl Satisfier<Key> for Bob {
    fn sign(&self, key: &Key) -> Option<Vec<u8>> {
        (*key == self.key).then(|| self.signature.clone())
    }

    fn is_older_open(&self, lock: u32) -> bool {
        lock & LOCK_IN_TIME == 0 && lock <= self.blocks_waited
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let (alice, bob_key) = ([2; 33], [3; 33]);
    let read_key = |name: &str| match name {
        "alice" => Some(alice),
        "bob" => Some(bob_key),
        _ => None,
    };
    let text = "or_d(pk(alice),and_v(v:pk(bob),older(4320)))";
    let expression = Miniscript::parse(text, ScriptContext::WitnessV0, read_key)?;

    // Its SHA-256 is what the address holds. Only `pkh` asks for the hash of a key: here is none.
    let script = expression.to_script(|_key| [0; 20])?;
    assert_eq!(script.len(), 77);

    // Known before anybody pays: the fee of a spending is no surprise.
    let costs = expression.costs().ok_or("nobody can spend it")?;
    assert_eq!((costs.witness_elements, costs.witness_bytes), (2, 74));

    let mut bob = Bob { key: bob_key, signature: vec![0x30; 71], blocks_waited: 4_000 };
    assert!(expression.satisfy(&bob).is_err()); // too early
    bob.blocks_waited = 4_320;
    let mut witness = expression.satisfy(&bob)?;
    // An empty element where Alice would have signed.
    assert_eq!(witness, [vec![0x30; 71], Vec::new()]);
    witness.push(script); // the script ends the witness of a P2WSH output
    Ok(())
}
```

The sequence of the input must say the wait, 4,320 here, or the network refuses the transaction. For `after(n)`, it is the lock time of the transaction.

## What is refused

`Miniscript::parse` refuses an expression that would lose money, and says in which part it is wrong:

| `Flaw` | It means |
| --- | --- |
| `NoSignature` | whoever comes first can spend it: `or_d(pk(alice),older(4320))` |
| `Malleable` | somebody else can change the witness on its way to a block |
| `MixedLocks` | a way to spend waits for a number of blocks and for a date at once |
| `RepeatedKey` | the same key is there twice: a signature for one is good for the other |
| `TooCostly` | a spending may need more operations, or more elements, than there may be |
| `Invalid` | the parts do not fit together: a letter such as `v:` or `s:` is missing |
| `OnlyAPart`, `Unspendable` | it is not whole, or nothing satisfies it |
| `NotRelayed` | with `ScriptContext::Bare`, the script is the output itself, and nodes relay few of these |

One mistake is not refused: `older(65536)` seems to wait more than a year, and waits for nothing. Ask [`misleading_locks`](read-a-script.md#look-at-each-part).

To show somebody what is wrong with their text, read it with `Miniscript::parse_unchecked`, then ask `check`: `expression(insane.place)` is the part to show.

## In a taproot output

Take `ScriptContext::Tapscript` for a leaf. The keys have 32 bytes, and `multi_a` replaces `multi`. A leaf may be much larger, and each one that is not used stays hidden: put each way to spend in a leaf of its own.
