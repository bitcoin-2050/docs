<!-- title: How a TCP read or write gives up in time and loses nothing -->
<!-- description: What a TCP timeout leaves behind for a read and for a write, how to close a connection from another thread, and what each error of timed-stream means. -->
# How it works

## A read that gives up

`TimedReader::read_within` takes the longest time to wait. On Windows, it asks the system whether something came, and reads only then. Elsewhere, it uses the timeout of the socket. In both cases, it answers `TimedOut` when the whole time has passed, and never before.

`TimedTcpStream` reads in the same way, with the time of `set_read_timeout`.

## A write that gives up

The socket does not block: each attempt says how many bytes the system took, and the next one comes after a pause of ten milliseconds at most. So a `write` that fails for lack of time has sent nothing: write the same bytes again, or close.

The time starts again when the other side took 16 KiB, or all there was. A slow line is waited for, and somebody who takes a byte now and then does not hold you.

## Close from another thread

The thread that reads has to know that you left. Say it first, then close:

```rust
use std::io::ErrorKind;
use std::net::{Shutdown, TcpListener, TcpStream};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use bitcoin2050_timed_stream::TimedReader;

const LONGEST_SILENCE: Duration = Duration::from_secs(3_600);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let _the_other_side = TcpStream::connect(listener.local_addr()?)?;
    let stream = Arc::new(listener.accept()?.0);
    let is_left = Arc::new(AtomicBool::new(false));

    let mut reader = TimedReader::new(Arc::clone(&stream));
    let looks = Arc::clone(&is_left);
    let reading = thread::spawn(move || {
        let mut chunk = [0; 512];
        reader.read_unless_left(&mut chunk, LONGEST_SILENCE, || looks.load(Ordering::Acquire))
    });

    is_left.store(true, Ordering::Release);
    stream.shutdown(Shutdown::Both)?;

    let outcome = reading.join().map_err(|_| "the reader stopped")?;
    assert_eq!(outcome.map_err(|error| error.kind()), Err(ErrorKind::ConnectionAborted));
    Ok(())
}
```

It ends at once, or within a quarter of a second on Windows.

## Safety

- **A timeout is for each read.** Somebody who sends a byte now and then never meets it. To limit a whole exchange, count the time yourself, and give each read what is left of it.
- **`write_all` does not say how far it went.** After it fails, close the connection. To go on, call `write`, which does.
- There is no `unsafe` in the crate.

If it loses a byte, or waits beyond its time, use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/timed-stream).

## Errors

They are those of the standard library, `std::io::Error`. Look at their `kind()`:

| `ErrorKind` | It means | Do |
| --- | --- | --- |
| `TimedOut` | nothing came, or nothing left, in the time you gave | go on, ask again, or close |
| `ConnectionAborted` | you left the connection from another thread, or the system ended it | stop reading |
| `ConnectionReset` | the other side cut the line | connect again |
| `InvalidInput` | a read timeout of zero | give `None` to wait without end |
