<!-- title: Subscribe to new Bitcoin blocks over ZeroMQ (hashblock) in Rust -->
<!-- description: Receive the hashblock messages of a Bitcoin node in Rust without libzmq: the topic, the hash, the counter that tells when one was lost, and heartbeats. -->
# Hear about each new block

Start the node with `-zmqpubhashblock=tcp://127.0.0.1:28332`. Once its first download is over, it sends a message of three parts each time its last block changes: the topic `hashblock`, the hash, and a counter.

**Not checked here:** the block. The message is news from your node, over a connection without a password. Ask the node for the block, and act on that.

```rust,no_run
use std::error::Error;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use bitcoin2050_primitives::{BlockHash, Hash256};
use bitcoin2050_zmtp::{FrameKind, FrameReader, Ping, SocketType, Subscription, shake_hands};

const TOPIC: &[u8] = b"hashblock";
/// Nothing that a node sends on this topic is longer.
const LONGEST_PART_BYTES: usize = 64;
const MOST_PARTS: usize = 3;

/// The parts of the next message. `None` when the node leaves.
fn next_message<Stream: Read + Write>(
    reader: &mut FrameReader<Stream>,
) -> Result<Option<Vec<Vec<u8>>>, Box<dyn Error>> {
    let mut parts = Vec::new();
    while let Some(frame) = reader.next_frame()? {
        if frame.kind == FrameKind::Command {
            // "Are you still there?" Without an answer, the other side leaves.
            if let Some(ping) = Ping::parse(frame.kind, frame.body)? {
                reader.stream_mut().write_all(&ping.pong())?;
            }
            continue;
        }
        if parts.len() == MOST_PARTS {
            return Err("a message of too many parts".into());
        }
        parts.push(frame.body.to_vec());
        if frame.kind == FrameKind::LastMessagePart {
            return Ok(Some(parts));
        }
    }
    Ok(None)
}

/// The hash and the counter of an announcement. `None` for any other message.
fn announcement(parts: &[Vec<u8>]) -> Option<(BlockHash, u32)> {
    let [topic, hash, counter] = parts else {
        return None;
    };
    if topic != TOPIC {
        return None;
    }
    // Nodes send the hash in the order in which it is written.
    let mut bytes = <[u8; 32]>::try_from(hash.as_slice()).ok()?;
    bytes.reverse();
    let counter = u32::from_le_bytes(counter.as_slice().try_into().ok()?);
    Some((BlockHash::from_hash(Hash256::from_bytes(bytes)), counter))
}

/// Calls `see` with each new last block, and the number of messages lost just before it.
fn listen(
    mut stream: impl Read + Write,
    mut see: impl FnMut(BlockHash, u32),
) -> Result<(), Box<dyn Error>> {
    let node = shake_hands(&mut stream, SocketType::Sub)?;
    stream.write_all(&Subscription::Subscribe(TOPIC.to_vec()).encode(node.version))?;

    let mut reader = FrameReader::new(stream, LONGEST_PART_BYTES);
    let mut expected = None;
    while let Some(parts) = next_message(&mut reader)? {
        let Some((block, counter)) = announcement(&parts) else {
            continue;
        };
        let lost = expected.map_or(0, |expected| counter.wrapping_sub(expected));
        expected = Some(counter.wrapping_add(1));
        see(block, lost);
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let stream = TcpStream::connect("127.0.0.1:28332")?;
    // Two hours without a block are rare: more likely, the connection is dead. A wrong port, too, says nothing.
    stream.set_read_timeout(Some(Duration::from_secs(7_200)))?;
    listen(stream, |block, lost| println!("{block}, after {lost} lost messages"))
}
```

`FrameReader::next_message_answering_pings` does the work of the first function here, for messages of 64 parts at most: it gives a whole message, all its parts together, and answers "are you still there?" meanwhile.

## A message is a hint

Messages get lost: while you are not connected, or when you read too slowly, since a node keeps 1,000 messages for each subscriber, unless it was told another number, and drops the others. And when the chain changes branch, or when several blocks come at once, only the last one is announced.

So never count on one message for each block. At each announcement, and each time you connect, ask the node for the chain between the last block that you know and its last one. Then the counter only tells you that you were too slow.

## The other topics

| Option of the node | Topic | Second part |
| --- | --- | --- |
| `-zmqpubhashblock` | `hashblock` | the hash of the block |
| `-zmqpubrawblock` | `rawblock` | the whole block: allow 4,000,000 bytes |
| `-zmqpubhashtx` | `hashtx` | a txid |
| `-zmqpubrawtx` | `rawtx` | the whole transaction |
| `-zmqpubsequence` | `sequence` | a hash, then a letter: `C` and `D` for a block that comes or goes, `A` and `R` for a transaction that starts to wait, or stops without a block, then its number on eight bytes |

You subscribe to a prefix: `hash` takes the first and the third of this table, and an empty one takes everything. Read a block with [`primitives`](../primitives/README.md).
