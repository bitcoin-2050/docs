<!-- title: TCP read timeouts in Rust that lose nothing: timed-stream -->
<!-- description: Wait for an answer on a TCP connection, do something else, then wait again without losing a byte, on Linux, macOS and Windows: bitcoin2050-timed-stream. -->
# timed-stream

A program that talks to another one often waits a little, does something else, then waits again. `bitcoin2050-timed-stream` gives a TCP stream whose timeouts allow it: what comes after one is still there, and a `write` that ran out of time has sent nothing.

On Windows, the timeouts of `TcpStream` do not: after one, Microsoft says, "[the connection is in an indeterminate state and should be closed](https://learn.microsoft.com/windows/win32/winsock/sol-socket-socket-options)".

## Install

```sh
cargo add bitcoin2050-timed-stream
```

You need Rust 1.89 or later, on Linux, macOS and Windows. It brings `rustix` on Windows, and nothing elsewhere.

## Wait, and do something else

`TimedTcpStream` reads and writes in the place of a `TcpStream`, which is behind `get_ref` for the rest, its address for instance. Here, a sensor speaks when it likes, and the program looks after the rest every tenth of a second:

```rust
use std::io::{ErrorKind, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;
use std::time::Duration;

use bitcoin2050_timed_stream::TimedTcpStream;

/// Says two temperatures, and leaves.
fn sensor(mut stream: TcpStream) -> std::io::Result<()> {
    for degrees in ["20.5\n", "21.0\n"] {
        thread::sleep(Duration::from_millis(250));
        stream.write_all(degrees.as_bytes())?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let calling = TcpStream::connect(listener.local_addr()?)?;
    let speaks = thread::spawn(move || sensor(calling));

    let mut stream = TimedTcpStream::new(listener.accept()?.0);
    stream.set_read_timeout(Some(Duration::from_millis(100)))?;
    let mut heard: Vec<u8> = Vec::new();
    let mut chunk = [0; 64];
    let mut other_work_done = 0;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break, // it left
            Ok(count) => heard.extend(chunk.iter().take(count)),
            Err(error) if error.kind() == ErrorKind::TimedOut => other_work_done += 1,
            Err(error) => return Err(error.into()),
        }
    }

    assert_eq!(heard, b"20.5\n21.0\n");
    assert!(other_work_done > 0);
    speaks.join().map_err(|_| "the sensor stopped")??;
    Ok(())
}
```

If one thread reads and others write, take `TimedReader`: it only reads, from an `Arc<TcpStream>` that you share.

## When you do not need it

- You close the connection at its first timeout: the ones of `TcpStream` are enough.
- You never set a timeout.
- Your program is `async`: its runtime waits in another way.

## Limits

- It is for TCP. The timeouts of a Unix socket lose nothing.
- One thread reads a connection. With two, one may wait beyond its time for what the other took.

## The rest

- [How it works](how-it-works.md): what a timeout leaves behind, a connection closed from another thread, and the errors.
- The whole interface is on [docs.rs](https://docs.rs/bitcoin2050-timed-stream).
- The code is on [GitHub](https://github.com/bitcoin-2050/timed-stream), under the Apache License 2.0. Its README says what was measured.
