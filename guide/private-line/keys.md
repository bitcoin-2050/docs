<!-- title: Key files for encrypted Rust programs: make and check them -->
<!-- description: Make a secret and a public key file in Rust, check by telephone the one that came by mail, know which files to keep out of your copies, and replace a lost key. -->
# Make the keys and keep them

Each program has two files:

- `till.secret` never leaves the computer that made it. Whoever has it is the till.
- `till.public` is for the other end, by mail or on a USB key. It only serves to recognize the till.

```rust
use std::path::Path;

use bitcoin2050_private_line::{
    CallError, KeyFileProblem, OwnKey, Person, fingerprint, new_key_files, read_person,
};

/// Makes the keys of this program the first time, and finds them the next ones.
fn own_key(folder: &Path, name: &str) -> Result<OwnKey, CallError> {
    match new_key_files(folder.join(name)) {
        Ok(_) => {}
        Err(CallError::KeyFile(error)) if error.problem == KeyFileProblem::AlreadyThere => {}
        Err(error) => return Err(error),
    }
    Ok(OwnKey::from_file(folder.join(format!("{name}.secret")))?)
}

/// The key that came by mail, if it is the one whose digits its owner has read to you by telephone.
fn checked(path: &Path, digits: &str) -> Result<Person, Box<dyn std::error::Error>> {
    let person = read_person(path)?;
    if fingerprint(&person.key) != digits {
        return Err(format!("{} is the key of somebody else", path.display()).into());
    }
    Ok(person)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::temp_dir().join(format!("two-keys-{}", std::process::id()));
    std::fs::create_dir_all(&folder)?;

    // On the computer of the till.
    let till = own_key(&folder, "till")?;
    let digits = fingerprint(till.public_key());
    println!("read this to the warehouse: {digits}");
    assert_eq!(own_key(&folder, "till")?.public_key(), till.public_key());

    // On that of the warehouse, with the file that came by mail.
    let received = checked(&folder.join("till.public"), &digits)?;
    assert_eq!(received.name, "till");

    std::fs::remove_dir_all(&folder)?;
    Ok(())
}
```

`new_key_files` never writes over a key. Was the program stopped in the middle, or the power cut? Ask it again: it goes on from what is there.

## Check a public key that came by mail

Somebody who can change your mail can put their key in place of the one you expect. So the owner of the key reads its `fingerprint` to you by telephone, eight groups of four characters:

```text
1037 4683 069b 71d9 2755 4b52 26d3 8fb2
```

This also finds a letter that changed by accident. Nothing in the file shows it: it is the key of nobody, and the calls fail, with `CallError::SomebodyElse` or `CallError::Refused`.

## The folder of a secret key

`till.secret` can be read by its owner alone, and a key that others can read does not sign.

On macOS and Windows, a folder can open to others everything that is made in it. `new_key_files` writes no secret there, and gives `KeyFileProblem::OthersReadTheFolder`. A folder in your home is yours alone. For `C:\stock`, say it once in a Command Prompt, before the keys:

```text
icacls C:\stock /inheritance:r /grant:r "%USERNAME%:(OI)(CI)F" "SYSTEM:(OI)(CI)F"
```

On macOS, `chmod -N` takes such a right away.

## The keys of the day

A program that calls signs new keys for the day, and keeps them beside its secret key, in `till.day-….secret`. So a program that runs for one call does not sign each time. `Caller::file_of_the_day` says where this file is.

- **Keep it out of your copies**, as the secret key: whoever has it calls in your place that day, and finds which calls of that day were yours.
- The files of past days go away when the key signs again. When no program uses the key any more, remove them with it.
- A damaged one is made again.

A program that answers keeps its keys of the day in memory alone.

## A key that is lost or stolen

Make another one, with another name. Give the new public file to the other ends, and remove the old one there: from then on, whoever has the old key is refused. [Keys, thieves and listeners](safety.md) says what they could do until that moment.

## A key without a file

`OwnKey::in_memory` takes a key that you keep yourself, in a vault for secrets for example. Nothing is written anywhere then, not even the keys of the day: the program signs each time it starts. [The crate of SHRINCS](../shrincs-rs/sign.md) makes such a key, out of 48 bytes that nobody can guess.
