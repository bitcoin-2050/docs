<!-- title: How ZMTP works: greeting, frames, subscriptions, heartbeats -->
<!-- description: What travels on a ZeroMQ connection: the greeting, the READY commands, frames and messages of several parts, subscriptions in 3.0 and 3.1, limits and errors. -->
# How it works

## The connection

Each side sends a greeting of 64 bytes: a signature, its version, and how it wants to protect the connection, here not at all. Then each sends a `READY` command, which names its type of socket. `shake_hands` does both, and refuses a socket that does not talk to yours: a `SUB` only talks to a `PUB` or an `XPUB`.

It speaks version 3.1 ([ZMTP 37](https://rfc.zeromq.org/spec/37/)) and 3.0 ([ZMTP 23](https://rfc.zeromq.org/spec/23/)). The two differ in how a subscriber says what it wants. Give `Peer::version` to `Subscription::encode`, and read both with `Subscription::parse`.

## The frames

Everything after that is a frame: one byte that says what it is, its size, its content. A message is made of one or several frames, and each but the last says that another one follows. A command, such as a heartbeat, is a frame of its own, and may come between two messages, or between two parts of one.

`FrameReader` reads them from a stream. If a read ends by a timeout, the reader loses nothing: the next call goes on where the last one stopped, even in the middle of a frame. On Windows, the timeout of a `TcpStream` may itself lose bytes: take the stream of [`timed-stream`](../timed-stream/README.md) there. `decode_frame` does the same work on bytes that you already have.

It gives whole messages too. `next_message` puts each part in a `Vec` of its own. `next_message_in_place` leaves the parts in the buffer of the reader, and is several times faster on short messages that come without a pause:

```rust
use bitcoin2050_zmtp::{FrameReader, encode_message};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let received = encode_message(&[b"kitchen", b"20.5"]);
    let mut reader = FrameReader::new(received.as_slice(), 1024);
    while let Some(message) = reader.next_message_in_place()? {
        // As many names as you expect parts.
        if let Some([sensor, degrees]) = message.as_array() {
            println!("{}: {}", sensor.escape_ascii(), degrees.escape_ascii());
        }
    }
    Ok(())
}
```

## The name of a socket

libzmq calls it an identity, or a routing id. `shake_hands_as` gives one to your socket, and `Peer::identity` is that of the other side, empty when it has none. A server knows a client again by it when it comes back. Anybody can say any name: it is not a proof.

## Safety

- **You set the largest frame.** One that announces more is refused as soon as its size is read. The memory follows what was received, not what was announced.
- **A message has 64 parts at most** when you ask for whole messages. If you read frame by frame, count them yourself, as the examples do.
- **Set a timeout before `shake_hands`.** The other side may never answer. The timeout is for each read: a stranger who gives one byte at a time still makes it last, so a server open to all also closes those that take too long.
- There is no encryption and no password. Whoever is on the way can read the messages, and change them.

The crate is tested against the bytes that the specification gives, with random messages, and with a fuzzing program that plays the other side.

If some bytes make it panic, hang, or take more memory than your limit, use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/zmtp).

## Errors

`ReadFrameError::Stream` is an error of your stream, or a cut in the middle of a frame. `ReadFrameError::Refused` holds a `ZmtpError`, and is for good: close the connection.

| `ZmtpError` | It means | Do |
| --- | --- | --- |
| `BadSignature` | the other side does not speak ZeroMQ | check the address and the port |
| `UnsupportedVersion` | its ZeroMQ is older than 4.0 | bring it up to date |
| `UnsupportedMechanism` | it asks for a password or for encryption | this crate has neither |
| `IncompatibleSocketType` | its socket does not talk to yours; the error names both | a `SUB` needs a `PUB`: check the type you gave |
| `RefusedByPeer` | it refused you, and says why | the reason is text of its own: escape it before you show it |
| `FrameTooLarge` | a frame above your limit | raise the limit if you expected it |
| `TooManyParts` | a message of more than 64 parts | close the connection, or read frame by frame |
| `IdentityTooLong` | the name of a socket is above 255 bytes | shorten yours |
| `UnknownFlags`, `MalformedCommand`, `UnexpectedCommand` | bytes that make no sense | close the connection |
