<!-- title: Use the Bitcoin P2P protocol with async Rust or your sockets -->
<!-- description: Drive the Bitcoin P2P protocol from your own sockets in Rust: a transport takes received bytes in any split and gives the messages, encrypted or not. -->
# Handle the connections yourself

`PeerConnection` uses one thread for each peer. With `async`, or thousands of peers, keep your own sockets. A `Transport` never touches the network: it takes the bytes you received, however they were cut, and gives the messages in them. It also keeps the bytes to send until you take them.

Here two of them talk, encrypted, without a socket:

```rust
use bitcoin2050_p2p::message::{NetworkMessage, PingNonce};
use bitcoin2050_p2p::network::Network;
use bitcoin2050_p2p::transport::{Transport, TransportError, TransportEvent};
use bitcoin2050_p2p::v2_transport::HandshakeSecrets;

/// Gives `bytes` to `transport`, and returns the messages they complete.
fn receive(transport: &mut Transport, bytes: &[u8]) -> Result<Vec<NetworkMessage>, TransportError> {
    let mut messages = Vec::new();
    let outcome = transport.receive_bytes(bytes);
    for event in outcome.events {
        match event {
            TransportEvent::Message(frame) => match NetworkMessage::decode(&frame) {
                Ok(message) => messages.push(message),
                Err(error) => println!("{}: {error}", frame.command),
            },
            // A message to forget: the connection goes on.
            TransportEvent::Dropped(reason) => println!("dropped: {reason:?}"),
        }
    }
    // A failure: close the connection. The messages before it are still good.
    match outcome.failure {
        Some(failure) => Err(failure),
        None => Ok(messages),
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let network = Network::Mainnet;
    let mut caller = Transport::new_v2_initiator(network, HandshakeSecrets::generate()?);
    let mut answerer = Transport::new_responder(network, HandshakeSecrets::generate()?);

    // Queued now, sent once the keys are exchanged.
    let ping = NetworkMessage::Ping(PingNonce(7));
    caller.queue_message(&ping.to_frame())?;

    let mut heard = Vec::new();
    while heard.is_empty() {
        // In your program, a socket is between the two.
        heard.extend(receive(&mut answerer, &caller.take_bytes_to_send())?);
        receive(&mut caller, &answerer.take_bytes_to_send())?;
    }
    assert_eq!(heard, [ping]);
    assert_eq!(caller.session_id(), answerer.session_id());
    Ok(())
}
```

## The loop of a connection

1. Write what `take_bytes_to_send` gives, if anything. An encrypted connection has bytes to send before you queue any message.
2. Read what comes, and give it to `receive_bytes`, in any split.
3. Handle the events, then the failure if there is one. After a failure the transport stays failed: close the socket.
4. Start again: receiving may have made new bytes to send.

## Say goodbye, then close

A socket closed while the peer still has something to tell you is cut. On Windows, the peer then loses what it has not read yet, your last message for one. With a `TcpStream`, `connection::close_once_read(&stream)` says that you have finished, passes over what still comes for a second at most, then closes. With another kind of socket, do the same three steps.

## Three ways to start

- `Transport::new_v2_initiator`: you call, and want an encrypted connection.
- `Transport::new_v1`: a connection in clear, on either side.
- `Transport::new_responder`: somebody calls you. The first bytes tell whether the peer speaks v1 or v2, and the transport follows.

The handshake of the messages (`version`, `verack`) is another layer: write it with your sockets, or look at how `session` does it.
