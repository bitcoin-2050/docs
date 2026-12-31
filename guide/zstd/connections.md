<!-- title: Compress a TCP connection with zstd in Rust, with flush -->
<!-- description: Send zstd-compressed messages over a socket in Rust: one stream for all of them, a flush for each, and a limit on what the other side can make you hold. -->
# Compress a connection

Messages that follow each other look alike. Put them all in one compressed stream, and each one uses the ones before. `flush` makes what you wrote leave at once:

```rust
use std::error::Error;
use std::io::{self, BufRead, Read, Write};
use std::thread;

use bitcoin2050_zstd::CompressionLevel;
use bitcoin2050_zstd::stream::{read::Decoder, write::Encoder};

/// The longest message that we accept, its end of line included.
const LONGEST_MESSAGE_BYTES: u64 = 4096;

fn send(encoder: &mut Encoder<impl Write>, message: &str) -> io::Result<()> {
    writeln!(encoder, "{message}")?;
    // Without it, the message waits until there are enough others.
    encoder.flush()
}

/// The next message, or `None` once the other side has finished.
fn receive(decoder: &mut Decoder<'_, impl Read>) -> io::Result<Option<String>> {
    let mut line = String::new();
    let count = decoder.by_ref().take(LONGEST_MESSAGE_BYTES).read_line(&mut line)?;
    if count == 0 {
        return Ok(None);
    }
    let Some(message) = line.strip_suffix('\n') else {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "message too long, or cut"));
    };
    Ok(Some(message.to_owned()))
}

fn main() -> Result<(), Box<dyn Error>> {
    // A pipe. For a connection, give the two halves of a TcpStream.
    let (from_client, to_server) = io::pipe()?;
    let client = thread::spawn(move || -> io::Result<()> {
        let mut encoder = Encoder::new(to_server, CompressionLevel::DEFAULT);
        send(&mut encoder, "hello")?;
        send(&mut encoder, "how are you?")?;
        encoder.finish()?;
        Ok(())
    });

    let mut decoder = Decoder::new(from_client);
    assert_eq!(receive(&mut decoder)?.as_deref(), Some("hello"));
    assert_eq!(receive(&mut decoder)?.as_deref(), Some("how are you?"));
    assert_eq!(receive(&mut decoder)?, None);
    client.join().map_err(|_| "the client stopped")??;
    Ok(())
}
```

- **Limit each message, not the whole stream.** A connection may last for weeks, so `MaxOutputBytes` would end it. Here `take` bounds what one message can hold.
- **Limit the window** with `WindowLogMax`, as in [Open data from a stranger](strangers.md): each connection may keep that much.
- **`finish` says goodbye.** A connection that stops without it gives an error, `Truncated`, or `NoFrame` if nothing came at all: that is how you tell an end from a cut.
- Each `flush` ends a block and costs a few bytes. If several messages are ready, write them all, then flush once.
- Do not compress a secret in the same stream as text that a stranger chooses: see [Hostile and damaged data](safety.md).

## Without a reader or a writer

If you handle the bytes yourself, in an event loop for instance, `stream::raw` takes slices and says what it used. `stream::slices` does the same with errors of its own, for a program [without the standard library](features.md):

```rust
use std::io;

use bitcoin2050_zstd::CompressionLevel;
use bitcoin2050_zstd::stream::{encode_all, raw::Decoder};

/// Opens the bytes that just arrived, and adds what they give to `opened`.
fn arrived(decoder: &mut Decoder<'_>, mut bytes: &[u8], opened: &mut Vec<u8>) -> io::Result<()> {
    let mut room = [0; 4096];
    loop {
        let status = decoder.run(bytes, &mut room)?;
        opened.extend(room.iter().take(status.bytes_written));
        bytes = bytes.get(status.bytes_read..).unwrap_or_default();
        // Room is left and all is taken: it waits for more.
        if bytes.is_empty() && status.bytes_written < room.len() {
            return Ok(());
        }
    }
}

fn main() -> io::Result<()> {
    let text = "a message. ".repeat(2_000);
    let packed = encode_all(text.as_bytes(), CompressionLevel::DEFAULT)?;

    let mut decoder = Decoder::new();
    let mut opened = Vec::new();
    for bytes in packed.chunks(7) {
        arrived(&mut decoder, bytes, &mut opened)?;
    }
    assert_eq!(opened, text.as_bytes());
    // Refused if the last frame is not whole.
    decoder.finish(&mut [])?;
    Ok(())
}
```
