<!-- title: Encrypt any stream in Rust: Unix socket, serial line, tunnel -->
<!-- description: Put an encrypted call over whatever reads and writes in Rust, a Unix socket, a serial line or a tunnel, give it a timeout, and get the stream back after. -->
# Call over a stream of your own

`call` and `serve` open TCP connections. With `call_on` and `let_in_on`, the line is yours: whatever has `Read` and `Write` will do, a Unix socket, a serial line, a tunnel, a proxy. This example joins two ends with a Unix socket, on Linux or macOS:

```rust
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::thread;
use std::time::Duration;

use bitcoin2050_private_line::{
    CallError, Caller, Door, OwnKey, Person, new_key_files, read_person,
};

const PURPOSE: &str = "greetings v1";

/// The side that calls. The stream comes back after the goodbye.
fn greet<Stream: Read + Write>(
    stream: Stream,
    caller: &Caller,
    server: &Person,
) -> Result<(Vec<u8>, Stream), CallError> {
    let mut line = caller.call_on(stream, server)?;
    line.say("my name is", b"Ana")?;
    let answer = line.hear("hello")?;
    Ok((answer, line.hang_up()?))
}

/// The side that is called.
fn answer(stream: impl Read + Write, door: &Door) -> Result<(), CallError> {
    let mut line = door.let_in_on(stream)?;
    let name = line.hear("my name is")?;
    line.say("hello", &name)?;
    line.hang_up()?;
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::temp_dir().join(format!("own-stream-{}", std::process::id()));
    std::fs::create_dir_all(&folder)?;
    let ana = new_key_files(folder.join("ana"))?;
    new_key_files(folder.join("server"))?;
    let own_key = OwnKey::from_file(folder.join("server.secret"))?;
    let door = Door::new(PURPOSE, own_key, vec![ana])?;
    let caller = Caller::new(PURPOSE, OwnKey::from_file(folder.join("ana.secret"))?);
    let server = read_person(folder.join("server.public"))?;

    let (ours, theirs) = UnixStream::pair()?;
    for stream in [&ours, &theirs] {
        stream.set_read_timeout(Some(Duration::from_secs(45)))?;
        stream.set_write_timeout(Some(Duration::from_secs(45)))?;
    }
    let answers = thread::spawn(move || answer(theirs, &door));
    let (hello, _ours) = greet(ours, &caller, &server)?;
    assert_eq!(hello, b"Ana");
    answers.join().map_err(|_| "the server stopped")??;

    std::fs::remove_dir_all(&folder)?;
    Ok(())
}
```

## Give the stream a timeout

A call on your stream waits as long as the stream does. Without a timeout, somebody who says nothing keeps you. When the time is over in the middle of a `hear`, the error is `CallError::Silence` and nothing is lost: call it again. For a TCP stream of yours, take the one of [`timed-stream`](../timed-stream/README.md), whose timeouts allow it on Windows too. A `say` that was stopped in the middle ends the line.

`within`, `set_patience` and `hear_within` are for the calls over TCP. Here, change the timeouts of the stream: `line.stream()` lends it to you. Do not read from it or write to it yourself while the call is open: the line would end.

## When somebody is not let in

`let_in_on` takes the stream, and a line that is closed at once may take away what was on its way: the caller would read a cut, and not that they are refused. Give it `&mut stream`, and you still have the stream after a refusal.

## A stack that is large enough

The keys of a call need 512 KiB of stack, at both ends. The threads that Rust makes have two mebibytes. If you make them smaller, leave that much.
