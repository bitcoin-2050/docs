<!-- title: Call Bitcoin node RPC commands over a Unix socket, in Rust -->
<!-- description: Send any JSON-RPC command to a Bitcoin node through its Unix socket in Rust, without HTTP and without a password, and tell an error from an answer. -->
# Call an RPC command

The same socket takes every command of the node, in the JSON of its RPC server. There is no HTTP around it:

```rust,no_run
use std::error::Error;
use std::path::Path;

use bitcoin2050_ipc::node_client::NodeConnection;
use bitcoin2050_ipc::rpc::client::ClientError;

/// The JSON that the node answers to a command without parameters.
fn call(node: &NodeConnection, method: &str) -> Result<String, ClientError> {
    let request = format!(r#"{{"jsonrpc":"2.0","id":1,"method":"{method}","params":[]}}"#);
    node.make_rpc()?.execute(&request, "/", "")
}

fn main() -> Result<(), Box<dyn Error>> {
    let socket = std::env::args().nth(1).ok_or("give the path of the socket")?;
    let node = NodeConnection::connect(Path::new(&socket), "tool")?;
    println!("{}", call(&node, "getblockcount")?);
    Ok(())
}
```

Give it the path of the socket: [here is where it is](get-a-block.md#where-the-socket-is).

- **The answer is text.** Read it with the JSON library you like: the crate has none.
- **A command that fails is not a `ClientError`.** The node answers, and its JSON holds an `error`. A `ClientError` means that no answer came.
- The second argument is the address in the URL, `/wallet/<name>` for a wallet. The third is a user name: a node may give rights to it, or ignore it.
- **Never put text from a stranger in `method` or in the parameters as it is.** Make the JSON with a library: a quote is enough to change the command.

For blocks to mine, prefer the calls of [the mining interface](get-a-block.md): they are made for it, and can wait.
