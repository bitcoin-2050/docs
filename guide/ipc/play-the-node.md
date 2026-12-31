<!-- title: Serve the Bitcoin mining interface over a Unix socket, in Rust -->
<!-- description: Play the node's side of the Bitcoin mining IPC interface in Rust: answer calls on a Unix socket, to test a miner without a node or to serve your own chain. -->
# Play the node's side

To test a miner without a node, or to serve a chain of your own, implement `Capability` for each object that a client may ask for. This one answers a single question, "what is the last block?":

```rust
use std::error::Error;
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::thread;

use bitcoin2050_ipc::node_client::{ConnectStyle, NodeConnection};
use bitcoin2050_ipc::rpc::ExceptionInfo;
use bitcoin2050_ipc::rpc::server::{
    Capability, IncomingCall, ResultsBuilder, ServerSettings, method_not_implemented,
    serve_connection,
};
use bitcoin2050_ipc::schema::common::block_ref;
use bitcoin2050_ipc::schema::init::{CONSTRUCT, INIT, MAKE_MINING, construct_struct};
use bitcoin2050_ipc::schema::mining::{GET_TIP, MINING, get_tip_results};
use bitcoin2050_ipc::schema::{InterfaceId, pointer_result};
use bitcoin2050_ipc::wire::WireError;

/// What a client sees first: it asks it for the other objects.
struct Node;

/// The mining interface, on a chain that stopped at one block.
struct Mining {
    height: i32,
    block_hash: [u8; 32],
}

fn failed(error: WireError) -> ExceptionInfo {
    ExceptionInfo::failed(error.to_string())
}

impl Capability for Node {
    fn interface(&self) -> InterfaceId {
        INIT
    }

    fn call(&self, call: &mut IncomingCall<'_>) -> Result<(), ExceptionInfo> {
        let method = call.method();
        let (size, field, object): (_, _, Arc<dyn Capability>) = if method == CONSTRUCT {
            // The first call of every client: it wants to make threads.
            (construct_struct::SIZE, construct_struct::THREAD_MAP, call.thread_map())
        } else if method == MAKE_MINING {
            let mining = Mining { height: 7, block_hash: [9; 32] };
            (pointer_result::SIZE, pointer_result::RESULT, Arc::new(mining))
        } else {
            let reason = method_not_implemented(INIT, method.ordinal);
            return Err(ExceptionInfo::unimplemented(reason));
        };
        let results = call.results();
        let root = results.init_root(size).map_err(failed)?;
        results.set_capability(root, field, object).map_err(failed)
    }
}

impl Capability for Mining {
    fn interface(&self) -> InterfaceId {
        MINING
    }

    fn call(&self, call: &mut IncomingCall<'_>) -> Result<(), ExceptionInfo> {
        let method = call.method();
        if method != GET_TIP {
            let reason = method_not_implemented(MINING, method.ordinal);
            return Err(ExceptionInfo::unimplemented(reason));
        }
        self.write_tip(call.results()).map_err(failed)
    }
}

impl Mining {
    fn write_tip(&self, results: &mut ResultsBuilder) -> Result<(), WireError> {
        let root = results.init_root(get_tip_results::SIZE)?;
        results.set(root, get_tip_results::HAS_RESULT, true)?;
        let tip = results.init_struct(root, get_tip_results::RESULT, block_ref::SIZE)?;
        results.set(tip, block_ref::HEIGHT, self.height)?;
        results.set_data(tip, block_ref::HASH, &self.block_hash)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    // For a real client, take each stream from a UnixListener.
    let (client_side, server_side) = UnixStream::pair()?;
    let server = thread::spawn(move || {
        serve_connection(server_side, Arc::new(Node), ServerSettings::new("test-node"))
    });

    let node = NodeConnection::over(client_side, "miner", ConnectStyle::Libmultiprocess)?;
    let mining = node.make_mining()?;
    assert_eq!(mining.get_tip()?.map(|tip| tip.height), Some(7));
    assert!(mining.is_test_chain().is_err());

    node.close();
    let end = server.join().map_err(|_| "the server stopped")??;
    println!("the client left: {end:?}");
    Ok(())
}
```

The module `schema` has the calls and the fields of each interface. A call that you do not serve must say so, as here: clients read this error to know what a node can do.

A call that waits must stop when the client leaves: look at `IncomingCall::cancellation`, and register what wakes it.

## Who may connect

`serve_connection` serves whoever is on the other end. Put the socket in a directory that only your users can enter, and serve no more connections at once than you can hold. A connection may have 1,024 threads, unless you say less in `ServerSettings`.
