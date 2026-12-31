<!-- title: Encrypted client and server in Rust, without a certificate -->
<!-- description: A whole Rust program where a till asks a warehouse over an encrypted call: make the two keys, open the door, call, ask, hear the answer, and hang up. -->
# Make a first call

The till of a shop asks the warehouse how many lamps are left. Both ends are in this program, so that it runs as it is:

```rust
use std::net::TcpListener;
use std::sync::Arc;
use std::{fs, thread};

use bitcoin2050_private_line::{
    CallError, Caller, Door, KnownPeer, OwnKey, PeopleInFolder, Person, new_key_files, read_person,
    serve,
};

/// The name of the program. Both ends give the same.
const PURPOSE: &str = "stock v1";

/// The warehouse: answers the question of a till that was let in.
fn answer(mut till: KnownPeer) -> Result<(), CallError> {
    let thing = till.hear("how many")?;
    if thing == b"lamps" {
        till.say("count", b"12")?;
    } else {
        till.decline("there is no such thing here")?;
    }
    till.hang_up()
}

/// The till: asks how many of a thing are left.
fn ask(
    caller: &Caller,
    address: &str,
    warehouse: &Person,
    thing: &str,
) -> Result<Vec<u8>, CallError> {
    let mut line = caller.call(address, warehouse)?;
    line.say("how many", thing.as_bytes())?;
    let count = line.hear("count")?;
    line.hang_up()?;
    Ok(count)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::temp_dir().join(format!("first-call-{}", std::process::id()));
    let may_call = folder.join("may-call");
    fs::create_dir_all(&may_call)?;

    // Once: a key for each. The secret one stays on the computer that made it, and the other end gets the public one.
    new_key_files(folder.join("warehouse"))?;
    new_key_files(folder.join("till"))?;
    fs::copy(folder.join("till.public"), may_call.join("till.public"))?;

    // The warehouse.
    let own_key = OwnKey::from_file(folder.join("warehouse.secret"))?;
    let door = Arc::new(Door::new(PURPOSE, own_key, PeopleInFolder::new(may_call)?)?);
    let listener = TcpListener::bind("127.0.0.1:0")?; // 0.0.0.0:7100 for real
    let address = listener.local_addr()?.to_string();
    thread::spawn(move || {
        serve(&listener, &door, |address, till| {
            // Somebody of the folder, or why they were not let in.
            if let Err(error) = till.and_then(answer) {
                println!("{address}: {error}");
            }
        })
    });

    // The till.
    let caller = Caller::new(PURPOSE, OwnKey::from_file(folder.join("till.secret"))?);
    let warehouse = read_person(folder.join("warehouse.public"))?;
    assert_eq!(ask(&caller, &address, &warehouse, "lamps")?, b"12");
    let refusal = ask(&caller, &address, &warehouse, "chairs");
    assert!(matches!(refusal, Err(CallError::Declined(_))));

    fs::remove_dir_all(&folder)?;
    Ok(())
}
```

Run it with `cargo run --release`. Without `--release`, the libraries are compiled without optimisation, and the keys and the signatures of this first run take many seconds. Two lines in your `Cargo.toml` give them back their speed while you write your program:

```toml
[profile.dev.package."*"]
opt-level = 3
```

## What the two ends say

- **A message is a word and bytes.** You choose the words: `how many`, `count`. `hear("count")` waits for this one, and another one is an error that gives both.
- **Nobody else hears the question.** `call` returns when both ends know who is there. Until then, nothing of what you ask has left, and who calls is sealed for the warehouse alone.
- **`hang_up` waits for the goodbye of the other end.** When it gives `Ok`, the other program has heard everything that you said.
- **The name `stock v1` is the same at both ends.** Keys made for one program are worth nothing in another. Put nothing private in it: whoever has the public key of the server can check a name that they think of.

## On two computers

The crate has this program with a command for each step, [`stock`](https://github.com/bitcoin-2050/private-line/blob/main/examples/stock.rs):

```sh,no_run
cargo install bitcoin2050-private-line --example stock --features fast-signatures
```

Install it on both, then type, in this order:

| On | Type | What it does |
| --- | --- | --- |
| the warehouse | `stock new-keys warehouse` | makes `warehouse.secret`, which stays there, and `warehouse.public`, to copy to the till |
| the till | `stock new-keys till` | the same: put `till.public` in a folder `may-call` of the warehouse |
| the warehouse | `stock warehouse 0.0.0.0:7100 warehouse.secret may-call` | waits for the calls of those who are in this folder |
| the till | `stock ask 203.0.113.7:7100 till.secret warehouse.public lamps` | asks, and prints `12`. `203.0.113.7` is the address of the warehouse |

The warehouse needs an address that the till can reach. Behind a router, send the port 7100 to its computer: the settings call it port forwarding.

Next: [make the keys and keep them](keys.md).
