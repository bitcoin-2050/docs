<!-- title: Timeouts for encrypted calls in Rust: slow and dead lines -->
<!-- description: Give an encrypted call a time to begin, sign before the first customer comes, say that a long work goes on, refuse an order that comes late, listen in turns. -->
# Choose how long to wait

Without any setting, these are the times:

| What | How long |
| --- | --- |
| a line that stays without a byte while a call begins | 45 seconds |
| a door that is full, before `call` gives up | some seconds, and nine tries at most |
| a line that stays without a byte once the call is open | a minute, and a quarter of a minute more when the other end had not heard all of your words yet |

A line is silent when no byte passes, however long the message takes. So a slow line works: a call puts 18,853 bytes on the line, both ways together, and 30 more before its first word, and at 300 bytes a second, as over a radio, it opens in a little more than a minute.

## A call that must begin soon

Somebody waits in front of a door, or a customer in front of a till. `within` is the whole time that a call may take to begin, the search of the address included. `prepare` signs the keys of the day before anybody waits:

```rust,no_run
use std::time::Duration;

use bitcoin2050_private_line::{CallError, Caller, OwnKey, Person, read_person};

/// Whether the door has opened. The call has two seconds to begin, and the answer one more.
fn opens(caller: &Caller, address: &str, door: &Person) -> Result<bool, CallError> {
    let mut line = caller.call_and_say(address, door, "open", b"")?;
    line.set_patience(Duration::from_secs(1));
    match line.hear("it is open") {
        Ok(_) => Ok(true),
        Err(CallError::Declined(_)) => Ok(false),
        Err(error) => Err(error),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let own_key = OwnKey::from_file("bell.secret")?;
    let caller = Caller::new("door v1", own_key).within(Duration::from_secs(2));
    caller.prepare()?; // once, when the program starts
    let door = read_person("door.public")?;
    println!("open: {}", opens(&caller, "203.0.113.7:7100", &door)?);
    Ok(())
}
```

Keep the `Caller`, and share it between your threads: it holds the keys of the day. `caller.clone().within(time)` shares them too, and is for one call that has its own time.

If the signature takes the whole time, the error is `CallError::KeysNotReady`, and nobody was called. It goes on meanwhile, and the next call finds it done.

## A long work, and an order that comes late

Whoever needs ten minutes to answer calls `still_here` now and then. The other end goes on waiting, and a short patience is enough for it to know a line that is dead from one where somebody works.

Somebody who holds the line can keep a message back, and let it go later. `said_ago` says how long ago the last message was said, at most, even when the computer that hears it has slept meanwhile. The two clocks need not agree for that.

```rust
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::time::Duration;
use std::{fs, thread};

use bitcoin2050_private_line::{
    CallError, Caller, Door, KnownPeer, OwnKey, Person, new_key_files, read_person, serve,
};

const PURPOSE: &str = "oven v1";
/// An order that is older than this is worth nothing.
const OLDEST_ORDER: Duration = Duration::from_secs(30);

/// The oven: bakes, and says after each part of the work that it goes on.
fn bake(mut baker: KnownPeer) -> Result<(), CallError> {
    let bread = baker.hear("bake")?;
    if baker.said_ago() > OLDEST_ORDER {
        baker.decline("this order comes too late")?;
        return baker.hang_up();
    }
    for _ in 0..5 {
        thread::sleep(Duration::from_millis(100)); // a part of the work
        baker.still_here()?;
    }
    baker.say("ready", &bread)?;
    baker.hang_up()
}

/// The baker: waits for as long as the oven says that it works.
fn order(caller: &Caller, address: SocketAddr, oven: &Person) -> Result<Vec<u8>, CallError> {
    let mut line = caller.call(&address.to_string(), oven)?;
    line.set_patience(Duration::from_secs(5));
    line.say("bake", b"ten loaves")?;
    let bread = line.hear("ready")?;
    line.hang_up()?;
    Ok(bread)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::temp_dir().join(format!("long-work-{}", std::process::id()));
    fs::create_dir_all(&folder)?;
    let baker = new_key_files(folder.join("baker"))?;
    new_key_files(folder.join("oven"))?;

    let own_key = OwnKey::from_file(folder.join("oven.secret"))?;
    let door = Arc::new(Door::new(PURPOSE, own_key, vec![baker])?);
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    thread::spawn(move || {
        serve(&listener, &door, |address, baker| {
            if let Err(error) = baker.and_then(bake) {
                println!("{address}: {error}");
            }
        })
    });

    let caller = Caller::new(PURPOSE, OwnKey::from_file(folder.join("baker.secret"))?);
    let oven = read_person(folder.join("oven.public"))?;
    assert_eq!(order(&caller, address, &oven)?, b"ten loaves");

    fs::remove_dir_all(&folder)?;
    Ok(())
}
```

## After a silence

`CallError::Silence` does not end the call. Call `hear` again: what had begun to come is kept. Whether the other end heard your last words, a silence does not say.

## Listen and speak in turn

A call belongs to one thread. `hear_within` gives it back after the time that you choose: `None` when nothing whole has come, and what has begun to come is kept for the next turn. Without any time, `Duration::ZERO`, it gives what is there already.

```rust
use std::sync::mpsc::Receiver;
use std::time::Duration;

use bitcoin2050_private_line::{CallError, KnownPeer};

/// Says what comes from `orders`, and hears the measures of the other end, until one of the two has finished.
fn talk(mut line: KnownPeer, orders: &Receiver<Vec<u8>>) -> Result<Vec<Vec<u8>>, CallError> {
    let mut measures = Vec::new();
    loop {
        match line.hear_within(Duration::from_millis(100)) {
            Ok(Some((word, bytes))) if word == "measure" => measures.push(bytes),
            Ok(_) => {}
            Err(CallError::HungUp) => return Ok(measures),
            Err(error) => return Err(error),
        }
        for order in orders.try_iter() {
            line.say("order", &order)?;
        }
    }
}
```
