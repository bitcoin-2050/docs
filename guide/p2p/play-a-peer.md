<!-- title: Write a fake Bitcoin peer in Rust to test your node or wallet -->
<!-- description: Accept a Bitcoin P2P connection in Rust and answer it: play an honest or a misbehaving peer on the loopback to test a node, a wallet or a crawler. -->
# Play the other side

The crate can also answer the call. That is what you need to test a program without a node, or to see what it does with a peer that lies. Here both sides are in one program, on the loopback. The peer has only the first block of regtest, and says so:

```rust
use std::net::TcpListener;
use std::thread;
use std::time::Duration;

use bitcoin2050_p2p::connection::{ConnectionError, ConnectionSettings, PeerConnection};
use bitcoin2050_p2p::header_chain::HeaderChain;
use bitcoin2050_p2p::message::UserAgent;
use bitcoin2050_p2p::network::Network;
use bitcoin2050_p2p::session::{
    LocalNode, SessionError, answer_routine_message, complete_handshake, sync_headers,
};
use bitcoin2050_p2p::transport::TransportKind;
use bitcoin2050_p2p::v2_transport::Role;

const PATIENCE: Duration = Duration::from_secs(10);

/// Answers one caller, until it leaves.
fn play_a_peer(listener: &TcpListener, settings: &ConnectionSettings) -> Result<(), SessionError> {
    let mut caller = PeerConnection::accept(listener, settings).map_err(SessionError::Connection)?;
    let its_name = UserAgent::new(b"/a-test:1.0/".to_vec()).map_err(SessionError::OwnMessage)?;
    complete_handshake(&mut caller, &LocalNode::client(its_name), Role::Responder, PATIENCE)?;
    loop {
        match caller.receive() {
            // Lie here, if you want to: answer something else, or nothing.
            Ok(message) => answer_routine_message(&mut caller, message)?,
            Err(ConnectionError::PeerClosed) => return Ok(()),
            Err(error) => return Err(SessionError::Connection(error)),
        };
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let settings = ConnectionSettings::new(Network::Regtest, PATIENCE);
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    let peer = thread::spawn(move || play_a_peer(&listener, &settings));

    // The program under test.
    let mut node = PeerConnection::connect(address, &settings, TransportKind::V2Encrypted)?;
    let me = LocalNode::client(UserAgent::new(b"/under-test:0.1/".to_vec())?);
    let hello = complete_handshake(&mut node, &me, Role::Initiator, PATIENCE)?;
    assert_eq!(hello.their_version.user_agent.as_bytes(), b"/a-test:1.0/");
    let mut chain = HeaderChain::new(Network::Regtest);
    sync_headers(&mut node, &mut chain, PATIENCE)?;
    assert_eq!(chain.tip_height(), 0);

    node.shutdown()?;
    peer.join().map_err(|_| "the peer panicked")??;
    Ok(())
}
```

`accept` waits for one caller, and follows the transport it speaks, encrypted or not.

## Serve something

`answer_routine_message` answers a `getheaders` with an empty list, as a peer that has nothing. To serve a chain, take `NetworkMessage::GetHeaders` before it, find the first hash of the locator that you know, and send the headers after it in a `HeadersMessage`, 2,000 at most. For a `getdata`, send `NetworkMessage::Block`.

`LocalNode` has public fields: set `services` and `start_height` to what you really serve. Other programs decide from them what to ask you.
