<!-- title: Crawl the Bitcoin network in Rust: ask nodes for addresses -->
<!-- description: Ask a Bitcoin node for the addresses of others with getaddr in Rust, read addr and addrv2 messages, Tor included, and map the network one node at a time. -->
# Find other nodes

Each node knows the addresses of thousands of others, and gives some of them to whoever asks. This asks one:

```rust,no_run
use std::net::SocketAddr;
use std::time::Duration;

use bitcoin2050_p2p::client::{ask_for_addresses, call_node};
use bitcoin2050_p2p::message::UserAgent;
use bitcoin2050_p2p::message::addresses::{BIP155_TORV3, NetworkAddress};
use bitcoin2050_p2p::network::Network;
use bitcoin2050_p2p::session::LocalNode;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let patience = Duration::from_secs(10);
    let node: SocketAddr = "127.0.0.1:8333".parse()?;
    let me = LocalNode::client(UserAgent::new(b"/my-map:0.1/".to_vec())?);
    let mut node = call_node(node, Network::Mainnet, &me, patience)?;

    let mut onion_services = 0;
    for known in ask_for_addresses(&mut node, patience)? {
        match &known.address {
            NetworkAddress::Other { network_id: BIP155_TORV3, .. } => onion_services += 1,
            _ => {
                if let Some(address) = known.socket_address() {
                    println!("{address}, last seen at {}", known.time_seconds);
                }
            }
        }
    }
    println!("and {onion_services} onion services of Tor");
    Ok(())
}
```

For a map of the network, call each address that you hear of, ask it the same, and go on. Most lead nowhere: a machine that is off, or behind a router. Use threads, one for each call.

## What to know

- **A node answers once for a connection.** Ask again later, on another one. It gives a thousand addresses at most, and the same ones for about a day.
- **Nothing in the list is checked.** Anyone can write any address, any time and any services in it. An address is worth something when a node has answered there.
- **An empty list is an answer**: the node knows nobody, or does not want to say.
- `last seen` is the word of others too, in seconds since 1970.

## With your own sockets

`AddressMessage::of_frame` reads the `addr` and `addrv2` messages that a transport gives you, and `encode` writes one. In `addr` there is room for IPv4 and IPv6 only; a peer that sent `sendaddrv2` takes `addrv2`, where Tor, I2P and CJDNS have theirs (BIP155).
