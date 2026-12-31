<!-- title: Read a Bitcoin witness script as miniscript in Rust -->
<!-- description: Decode a P2WSH script or a taproot leaf into miniscript in Rust: who can spend it, when, and what is wrong with it, before you pay or sign. -->
# Read the script of somebody else

A co-signer sends you the script of a wallet that you will share. Before you pay to it, know what it says:

**Not checked here:** that the script is the one of the address. Hash it yourself, and compare.

```rust
use std::error::Error;

use bitcoin2050_miniscript::{Miniscript, ScriptContext};

/// What a witness script asks for, or why not to pay to it.
fn explain(script: &[u8], my_key: &[u8]) -> Result<String, Box<dyn Error>> {
    let read_key = |key: &[u8]| Some(key.to_vec());
    // `pkh` shows the hash of a key only: name here those that you know, by their hashes.
    let key_of_hash = |_hash: &[u8; 20]| None;
    let expression =
        Miniscript::from_script(script, ScriptContext::WitnessV0, read_key, key_of_hash)?;

    let words = expression.map_keys(|key| if key == my_key { "me" } else { "somebody" });
    if let Err(insane) = expression.check() {
        let part = words.expression(insane.place).ok_or("no such part")?;
        return Ok(format!("do not pay: {}, because of {part}", insane.flaw));
    }
    Ok(words.to_string())
}

fn main() -> Result<(), Box<dyn Error>> {
    let (mine, theirs) = ([2; 33], [3; 33]);
    let checked = |key: &[u8]| [&[0x21], key, &[0xac]].concat(); // <key> OP_CHECKSIG

    // OP_IFDUP OP_NOTIF <key> OP_CHECKSIGVERIFY <144> OP_CHECKSEQUENCEVERIFY OP_ENDIF
    let after_a_day = [&[0x73, 0x64, 0x21], &theirs[..], &[0xad, 0x02, 0x90, 0x00, 0xb2, 0x68]];
    let shared = [checked(&mine), after_a_day.concat()].concat();
    let words = explain(&shared, &mine)?;
    assert_eq!(words, "or_d(pk(me),and_v(v:pk(somebody),older(144)))");

    // The same without their key: anybody, after a day.
    let anybody = [checked(&mine), vec![0x73, 0x64, 0x02, 0x90, 0x00, 0xb2, 0x68]].concat();
    let words = explain(&anybody, &mine)?;
    assert!(words.starts_with("do not pay: it can be spent without any signature"));
    Ok(())
}
```

Most scripts are no miniscript, even some that can be spent: `from_script` then says at which byte it stopped. It reads the script from its end, because the last operation is the one that tells what the rest is for.

## Look at each part

`expressions` gives every part, each after those that it is made of. Here are all the waits of an expression:

```rust
use bitcoin2050_miniscript::{Fragment, Miniscript};

/// The relative locks of an expression, as the script writes them.
fn waits<Key>(expression: &Miniscript<Key>) -> Vec<u32> {
    let parts = expression.expressions();
    parts
        .filter(|part| part.fragment() == Fragment::Older)
        .map(|part| part.number())
        .collect()
}
```

The network reads the 16 low bits of a relative lock, and one more that says blocks or time: `older(65536)` waits for nothing at all. `parse` and `check` take it all the same. `misleading_locks` gives the locks that open sooner than they seem to: ask it before you pay.
