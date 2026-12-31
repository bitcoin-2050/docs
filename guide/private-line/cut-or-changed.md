<!-- title: Detect a cut or tampered connection in Rust: what each end sees -->
<!-- description: What two Rust programs learn when their encrypted line is cut, when somebody changes one bit or plays a message again, and which error each of them gets. -->
# When the line is cut or changed

Somebody on the way can cut the line, and change or keep back what passes. They cannot do it without a trace: a change ends the call, and a cut is told apart from an end.

Here, somebody stands between the two ends, and changes one bit of a message. The line is a Unix socket, on Linux or macOS:

```rust
use std::io::{self, Read, Write};
use std::os::unix::net::UnixStream;
use std::thread;

use bitcoin2050_private_line::{
    CallError, Caller, Door, OwnKey, Person, new_key_files, read_person,
};

const PURPOSE: &str = "orders v1";

/// A line on which somebody changes one bit of one message.
struct Meddled {
    stream: UnixStream,
    /// How many messages pass as they are before that one.
    messages_before: usize,
}

impl Read for Meddled {
    fn read(&mut self, room: &mut [u8]) -> io::Result<usize> {
        self.stream.read(room)
    }
}

impl Write for Meddled {
    /// The crate writes each message at once.
    fn write(&mut self, message: &[u8]) -> io::Result<usize> {
        let mut passes = message.to_vec();
        if self.messages_before == 0
            && let Some(last) = passes.last_mut()
        {
            *last ^= 1;
        }
        self.messages_before = self.messages_before.wrapping_sub(1);
        self.stream.write_all(&passes)?;
        Ok(message.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

/// Gives an order. `Ok` means that it was heard and obeyed.
fn order(line: impl Read + Write, caller: &Caller, shop: &Person) -> Result<(), CallError> {
    let mut line = caller.call_on(line, shop)?;
    line.say("order", b"ten lamps")?;
    line.hear("sold")?;
    line.hang_up()?;
    Ok(())
}

/// Obeys an order. Nothing is done with one that was changed.
fn sell(line: impl Read + Write, door: &Door) -> Result<Vec<u8>, CallError> {
    let mut line = door.let_in_on(line)?;
    let what = line.hear("order")?;
    line.say("sold", b"")?;
    line.hang_up()?;
    Ok(what)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::temp_dir().join(format!("one-bit-{}", std::process::id()));
    std::fs::create_dir_all(&folder)?;
    let ana = new_key_files(folder.join("ana"))?;
    new_key_files(folder.join("shop"))?;
    let own_key = OwnKey::from_file(folder.join("shop.secret"))?;
    let door = Door::new(PURPOSE, own_key, vec![ana])?;
    let caller = Caller::new(PURPOSE, OwnKey::from_file(folder.join("ana.secret"))?);
    let shop = read_person(folder.join("shop.public"))?;

    // The two first messages of Ana open the call, and the third one is her order.
    let (stream, theirs) = UnixStream::pair()?;
    let meddled = Meddled { stream, messages_before: 2 };
    let (ordered, sold) = thread::scope(|scope| {
        let sold = scope.spawn(|| sell(theirs, &door));
        (order(meddled, &caller, &shop), sold.join())
    });
    // The shop knows that it was changed. Ana knows that she has no answer.
    assert_eq!(sold.map_err(|_| "the shop stopped")?, Err(CallError::Changed));
    assert_eq!(ordered, Err(CallError::Cut));

    std::fs::remove_dir_all(&folder)?;
    Ok(())
}
```

## What each end learns

| Somebody | The end that receives it | The other end |
| --- | --- | --- |
| changes something while the call begins | `Changed`, `SomebodyElse`, `NotOurs` or `AnotherVersion` | `HungUpAtTheDoor`, `GoneBeforeTheirName` or `Cut` |
| plays a whole call again | `Changed` | |
| answers in place of the one you call | `SomebodyElse`. They were told nothing | |
| changes, repeats, drops or moves a message of a call | `Changed` | `Cut`, once the first one has hung up |
| cuts the line during a call | `Cut` | `Cut` |
| holds the line, and lets nothing pass | `Silence`, after a minute | the same |
| keeps a message back, and lets it go later | no error: `said_ago` shows its age | no error |

Nothing of a message that was changed is given to your program.

## After a cut

What was said last may be lost, or may have been heard: `may_have_been_heard()` says `true`. [An order that must not be obeyed twice](ask-and-answer.md#an-order-that-must-not-be-obeyed-twice) shows what to do about it. Then call again: a call that was cut does not go on.

A cut happens without any enemy: a program that is stopped, a telephone that changes its network, a box that starts again. The error is the same.

## A slow line, and a dead one

A slow line is no error: what counts is the time since the last byte. After a minute or a little more without one, `hear` gives `CallError::Silence`, and you decide: wait again, or hang up. [Choose how long to wait](how-long-to-wait.md) has the settings.
