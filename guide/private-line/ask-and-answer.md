<!-- title: Send an order once over an encrypted line, in Rust -->
<!-- description: Ask a question with an encrypted call in Rust, send the first word with the call, say no with a reason, and know if an order was heard before you repeat it. -->
# Ask and answer

There are two ways to begin:

- `call` waits until the other end has said that we are let in. Then you speak.
- `call_and_say` sends the first word with the call, sealed for the other end alone. Far away, this saves one trip there and back.

They differ when something fails. When `call` gives an error, nothing was said. When `call_and_say` does, the first word may have been heard all the same.

## An order that must not be obeyed twice

Here a station tells a pump to restart. The line is cut before the answer comes: did the pump restart? Nobody at the station knows. The error says whether there is a doubt, with `may_have_been_heard()`. The pump keeps the numbers of the orders that it obeyed, so that one that comes twice is obeyed once.

```rust
use std::collections::HashSet;
use std::net::TcpListener;
use std::sync::{Arc, Mutex, PoisonError};
use std::{fs, thread};

use bitcoin2050_private_line::{
    CallError, Caller, Door, KnownPeer, OwnKey, Person, new_key_files, read_person, serve,
};

const PURPOSE: &str = "pump v1";

/// The station: gives the order, and waits for the answer.
fn restart(
    station: &Caller,
    address: &str,
    pump: &Person,
    number: &[u8],
) -> Result<Vec<u8>, CallError> {
    let mut line = station.call_and_say(address, pump, "restart", number)?;
    let answer = line.hear("done")?;
    line.hang_up().ok(); // the answer is here: a cut takes nothing away any more
    Ok(answer)
}

/// The same, once more when nobody can have heard the first one.
fn restart_or_try_again(
    station: &Caller,
    address: &str,
    pump: &Person,
    number: &[u8],
) -> Result<Vec<u8>, CallError> {
    match restart(station, address, pump, number) {
        Err(error) if !error.may_have_been_heard() => restart(station, address, pump, number),
        outcome => outcome,
    }
}

/// The pump: obeys each order once, however many times it comes.
fn obey(mut station: KnownPeer, obeyed: &Mutex<HashSet<Vec<u8>>>) -> Result<(), CallError> {
    let number = station.hear("restart")?;
    let is_new = obeyed
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(number);
    let answer: &[u8] = if is_new { b"now" } else { b"before" };
    station.say("done", answer)?;
    station.hang_up()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::temp_dir().join(format!("one-order-{}", std::process::id()));
    fs::create_dir_all(&folder)?;
    let station = new_key_files(folder.join("station"))?;
    new_key_files(folder.join("pump"))?;

    let own_key = OwnKey::from_file(folder.join("pump.secret"))?;
    let door = Arc::new(Door::new(PURPOSE, own_key, vec![station])?);
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?.to_string();
    let obeyed = Mutex::new(HashSet::new());
    thread::spawn(move || {
        serve(&listener, &door, move |address, station| {
            if let Err(error) = station.and_then(|station| obey(station, &obeyed)) {
                println!("{address}: {error}");
            }
        })
    });

    let station = Caller::new(PURPOSE, OwnKey::from_file(folder.join("station.secret"))?);
    let pump = read_person(folder.join("pump.public"))?;
    assert_eq!(restart_or_try_again(&station, &address, &pump, b"order 41")?, b"now");
    // Somebody was not sure, and says it again.
    assert_eq!(restart(&station, &address, &pump, b"order 41")?, b"before");

    fs::remove_dir_all(&folder)?;
    Ok(())
}
```

In a real pump, write these numbers on the disk before you obey: a program that starts again has forgotten what was in its memory.

## When there is a doubt

`may_have_been_heard()` gives `false` when nobody has heard the last thing that you said: say it again. It gives `true` when nobody knows, or when the other end did hear it. Then:

- ask what happened, with a question that may come twice: "is the pump running?";
- or say the order again with the same number, when the other end keeps the numbers as above.

It speaks of the last thing said alone. [Errors](errors.md) gives its answer for each error.

## Say no

`decline` answers with a reason instead of the word that the other end waits for. Its `hear` gives `CallError::Declined` with your words, and the call goes on: it may ask something else.

These words come from the other end as they are. The error shows them without what would move the cursor or erase the screen. Do the same when you print the bytes of a message.

## The end

Say goodbye with `hang_up`, on both sides. Each waits for the goodbye of the other, which says how many messages were heard before it.

| `hang_up` gives | It means |
| --- | --- |
| `Ok` | the other program has heard everything |
| `NotAllHeard` | it had not heard your last messages, and the error counts them. A program that is slow may still hear them later |
| `Cut`, `Silence` or another error | nobody knows whether it has heard them |

What the other end was saying when you hang up is not kept: `hear` it before, if it counts. After a `decline`, the other end may leave without a word, and `hang_up` gives `Ok` if you have said nothing else.

## Large things

A message has one mebibyte at most. Cut a file in pieces, one message for each, and say how many there are, or say a last word: an end is then told apart from a cut.

Both ends may speak at the same time. When each has more than four million bytes to say, `hear` something between two `say`: what comes meanwhile must go somewhere.
