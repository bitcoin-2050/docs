<!-- title: Write a ZeroMQ publisher in Rust without libzmq -->
<!-- description: Publish messages to ZeroMQ subscribers in pure Rust: accept connections, follow what each subscriber asks for, and never let a slow one hold the others. -->
# Publish your own messages

A `SUB` socket of ZeroMQ 4.0 or later can read this program, in any language. Each subscriber has its own thread and its own queue, so that a slow one holds nobody:

```rust,no_run
use std::error::Error;
use std::io::{self, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, SyncSender, TryRecvError, TrySendError, sync_channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;
use std::time::Duration;

use bitcoin2050_timed_stream::TimedTcpStream;
use bitcoin2050_zmtp::{
    FrameReader, Ping, ReadFrameError, SocketType, Subscription, encode_message, shake_hands,
};

/// A subscriber only sends prefixes: none of ours is longer.
const LONGEST_REQUEST_BYTES: usize = 256;
const MOST_PREFIXES: usize = 100;
const MOST_WAITING_MESSAGES: usize = 1_000;
const PATIENCE: Duration = Duration::from_secs(10);
const PAUSE_AFTER_A_FAILURE: Duration = Duration::from_millis(100);
/// How long a message may wait while its thread listens to the subscriber.
const LISTENING_TIME: Duration = Duration::from_millis(20);

struct Message {
    topic: Vec<u8>,
    content: Vec<u8>,
}

/// Sends to one subscriber the messages that it asks for, until it leaves.
fn serve(stream: TcpStream, messages: &Receiver<Arc<Message>>) -> Result<(), Box<dyn Error>> {
    // It is read again after each timeout: those of a `TcpStream` may lose bytes on Windows.
    let mut stream = TimedTcpStream::new(stream);
    stream.set_read_timeout(Some(PATIENCE))?;
    stream.set_write_timeout(Some(PATIENCE));
    shake_hands(&mut stream, SocketType::Pub)?;

    stream.set_read_timeout(Some(LISTENING_TIME))?;
    let mut reader = FrameReader::new(stream, LONGEST_REQUEST_BYTES);
    let mut prefixes = Vec::new();
    loop {
        let (ping, request) = match reader.next_frame() {
            Ok(Some(frame)) => {
                let ping = Ping::parse(frame.kind, frame.body)?;
                (ping, Subscription::parse(frame.kind, frame.body)?)
            }
            Ok(None) => return Ok(()),
            // It asks for nothing more now. The reader will go on where it stopped.
            Err(ReadFrameError::Stream(error)) if is_timeout(&error) => (None, None),
            Err(error) => return Err(error.into()),
        };
        if let Some(ping) = ping {
            reader.stream_mut().write_all(&ping.pong())?;
        }
        match request {
            Some(Subscription::Subscribe(_)) if prefixes.len() == MOST_PREFIXES => {
                return Err("a subscriber that asks for too much".into());
            }
            Some(Subscription::Subscribe(prefix)) => prefixes.push(prefix),
            Some(Subscription::Cancel(prefix)) => {
                if let Some(place) = prefixes.iter().position(|known| *known == prefix) {
                    prefixes.remove(place);
                }
            }
            None => {}
        }
        loop {
            let message = match messages.try_recv() {
                Ok(message) => message,
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => return Ok(()),
            };
            if prefixes.iter().any(|prefix| message.topic.starts_with(prefix)) {
                let bytes = encode_message(&[&message.topic, &message.content]);
                reader.stream_mut().write_all(&bytes)?;
            }
        }
    }
}

fn is_timeout(error: &io::Error) -> bool {
    matches!(error.kind(), io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut)
}

/// The queue of each subscriber.
#[derive(Clone, Default)]
struct Publisher(Arc<Mutex<Vec<SyncSender<Arc<Message>>>>>);

impl Publisher {
    fn accept(&self, stream: TcpStream) {
        let (queue, messages) = sync_channel(MOST_WAITING_MESSAGES);
        self.0.lock().unwrap_or_else(PoisonError::into_inner).push(queue);
        thread::spawn(move || {
            if let Err(error) = serve(stream, &messages) {
                eprintln!("a subscriber left: {error}");
            }
        });
    }

    /// Gives the message to every queue. A full one misses it; one that nobody reads any more goes.
    fn publish(&self, topic: &[u8], content: &[u8]) {
        let message = Arc::new(Message { topic: topic.to_vec(), content: content.to_vec() });
        let mut queues = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        queues.retain(|queue| {
            !matches!(queue.try_send(Arc::clone(&message)), Err(TrySendError::Disconnected(_)))
        });
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:5556")?;
    let publisher = Publisher::default();
    let weather = publisher.clone();
    thread::spawn(move || {
        loop {
            weather.publish(b"weather", b"rain");
            thread::sleep(Duration::from_secs(1));
        }
    });
    for stream in listener.incoming() {
        match stream {
            Ok(stream) => publisher.accept(stream),
            // One that left before its turn, or too many files open: the others must not suffer.
            Err(error) => {
                eprintln!("a connection failed: {error}");
                thread::sleep(PAUSE_AFTER_A_FAILURE);
            }
        }
    }
    Ok(())
}
```

- **Messages get lost, and nobody is told.** A subscriber that connects late misses what came before, and a slow one misses what does not fit in its queue. If this matters, add a counter as a third part, as Bitcoin nodes do.
- **A subscriber decides by the start of the topic.** Do not name a topic with the beginning of another one, or `block` will also receive `blockchain`.
- Limit the number of subscribers if the port is open to others than you.
