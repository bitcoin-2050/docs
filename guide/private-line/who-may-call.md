<!-- title: Allow known clients only: an access list for a Rust server -->
<!-- description: Keep the public keys of those who may call in a folder, a list or a database, remove somebody at once, choose how many calls are open, and stop the server. -->
# Choose who may call

`Door::new` takes the list of those who may call. It is asked at each call, once the caller has proved that the key is theirs. A caller who is refused hears that and no more: not why, and not whether they were ever in the list.

## A folder

`PeopleInFolder` is a folder with a file for each person. Add `ana.public` and Ana comes in, remove it and she does not:

```rust
use std::net::TcpListener;
use std::path::Path;
use std::sync::Arc;
use std::{fs, thread};

use bitcoin2050_private_line::{
    CallError, Caller, Door, OwnKey, PeopleInFolder, new_key_files, read_person, serve,
};

const PURPOSE: &str = "measures v1";

/// Waits for calls, and prints who came in and who did not.
fn open(folder: &Path, may_call: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let own_key = OwnKey::from_file(folder.join("server.secret"))?;
    let door = Arc::new(Door::new(PURPOSE, own_key, PeopleInFolder::new(may_call)?)?);
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?.to_string();
    thread::spawn(move || {
        serve(&listener, &door, |address, caller| match caller {
            Ok(caller) => {
                println!("{address}: {} is here", caller.person().name);
                if let Err(error) = caller.hang_up() {
                    println!("{address}: {error}");
                }
            }
            Err(reason) => println!("{address}: {reason}"),
        })
    });
    Ok(address)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::temp_dir().join(format!("who-may-call-{}", std::process::id()));
    let may_call = folder.join("may-call");
    fs::create_dir_all(&may_call)?;
    new_key_files(folder.join("server"))?;
    new_key_files(folder.join("ana"))?;

    let address = open(&folder, &may_call)?;
    let server = read_person(folder.join("server.public"))?;
    let ana = Caller::new(PURPOSE, OwnKey::from_file(folder.join("ana.secret"))?);

    assert!(matches!(ana.call(&address, &server), Err(CallError::Refused)));
    fs::copy(folder.join("ana.public"), may_call.join("ana.public"))?;
    ana.call(&address, &server)?.hang_up()?;
    fs::remove_file(may_call.join("ana.public"))?;
    assert!(matches!(ana.call(&address, &server), Err(CallError::Refused)));

    fs::remove_dir_all(&folder)?;
    Ok(())
}
```

The name comes from your file, `ana.public`, and never from the caller. The folder is kept in memory: ten thousand people are no trouble for it. A file whose name begins with a point is nobody.

`PeopleInFolder::new` reads every file: one that is no key is an error on the day when you start, and not on the day when somebody is kept out.

## A list, or your database

A `Vec<Person>` is a list too. So is a function:

```rust
use std::collections::HashMap;
use std::sync::{Arc, RwLock};

use bitcoin2050_private_line::{CallError, Door, OwnKey, Person, PublicKey};

/// The names of those who may call, by the bytes of their keys. The rest of the program changes it.
type Members = Arc<RwLock<HashMap<Vec<u8>, String>>>;

fn open(own_key: OwnKey, members: Members) -> Result<Door, CallError> {
    let who_has = move |key: &PublicKey| -> std::io::Result<Option<Person>> {
        let members = members
            .read()
            .map_err(|_| std::io::Error::other("the list of members is lost"))?;
        let name = members.get(key.to_bytes().as_slice());
        Ok(name.map(|name| Person {
            name: name.clone(),
            key: *key,
        }))
    };
    Door::new("members v1", own_key, who_has)
}
```

When the list cannot be read, give an error, and not `None`: the caller is not refused then. They are told nothing, and call again.

## How many at once

`serve` gives a thread to each call, and has these places:

| Places | How many | Change it with |
| --- | ---: | --- |
| calls open at once, those of everybody together | 256 | `most_calls` |
| calls of one person at once | 64 | `most_calls_of_one` |
| callers at the door who have not said who they are | 64 | `most_strangers` |

Who finds no place is not lost: `call` tries again by itself for some seconds. At the door, whoever says nothing gives their place up when somebody needs it. A crowd from one network pushes out its own, and when all of them come from different networks, one is drawn by lot.

`Server` changes these numbers, and stops:

```rust,no_run
use std::net::TcpListener;
use std::sync::Arc;
use std::time::Duration;

use bitcoin2050_private_line::{Door, OwnKey, PeopleInFolder, Server};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let own_key = OwnKey::from_file("server.secret")?;
    let door = Door::new("measures v1", own_key, PeopleInFolder::new("may-call")?)?;
    let server = Server::new(Arc::new(door))
        .most_calls(1_000)
        .most_calls_of_one(4);

    let stop = server.stop_handle();
    std::thread::spawn(move || {
        std::io::stdin().read_line(&mut String::new()).ok(); // whatever tells your program to end
        stop.stop();
    });
    let listener = TcpListener::bind("0.0.0.0:7100")?;
    server.run(&listener, |address, caller| match caller {
        Ok(caller) => {
            println!("{address}: {} is here", caller.person().name);
            caller.hang_up().ok(); // talk with them before this
        }
        Err(reason) => println!("{address}: {reason}"),
    })?;

    // Nobody comes in any more. Those who were in finish.
    while server.calls_open() > 0 {
        std::thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}
```

Each call takes a file of the system too. For more calls, give your program more of them: `ulimit -n 4096` before you start it, or `LimitNOFILE=4096` in its service.

## A call that lasts for hours

A file that is removed stops the next call, and not the one that is open. In a long one, ask `door.still_lets_in(caller.person())` now and then, and hang up when it says no.

## Why somebody was refused

Your function is given the reason: `NotInTheList` with the key that was shown, `NotSigned`, `NoPlaceFor`. Write it in your log, and be quick: as many of these functions run at once as there are places for strangers. Beyond that, `OthersRefused` gives the number of the others.
