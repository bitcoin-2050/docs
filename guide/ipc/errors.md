<!-- title: Errors of the Bitcoin node IPC client in Rust -->
<!-- description: What each error of bitcoin2050-ipc means: no node at the socket, a connection that closed, a call that the node refuses or does not know, no answer in time. -->
# Errors

```rust
use std::path::Path;

use bitcoin2050_ipc::node_client::{NodeConnection};
use bitcoin2050_ipc::rpc::client::ClientError;

fn main() {
    let nowhere = Path::new("/tmp/no-node-here.sock");
    let outcome = NodeConnection::connect(nowhere, "miner");
    assert!(matches!(outcome, Err(ClientError::Socket(_))));
}
```

| `ClientError` | It means | Do |
| --- | --- | --- |
| `Socket` | no node listens there, or you may not open the socket | check the path, that the node serves it, and your rights |
| `Disconnected` | the node stopped, or closed the connection | connect again, and ask for a new template: the old ones are gone |
| `Remote` | the node answered with an error, here in its own words | see below |
| `TimedOut` | no answer in the time you gave, with `connect_within`, `set_patience` or `PendingCall::wait_for`; or nothing said hello in half a minute | the node may be frozen: connect again a little later |
| `Wire` | a message that does not read, or a call that cannot be written: too large, or naming an object of another connection | the text says which |
| `Protocol` | an answer that does not follow the rules, or a hole where an object should be | the same |

`Remote` holds an `ExceptionInfo`. If its kind is `Unimplemented`, the node does not know this call: it is older or newer than what you ask for.

## Answers that are no error

- `create_new_block` gives `None` when the node stops, or when it was interrupted.
- `wait_next` gives `None` when the time is over, and the template you have is still the best. It does too when the node stops, or after `interrupt_wait`.
- `submit_solution`, `submit_block` and `check_block` give a `Verdict`: read its `result`. When it is `false`, `reason` says why, in the word that nodes use.
- `RpcClient::execute` gives the JSON of a refused command as it gives that of an accepted one.
