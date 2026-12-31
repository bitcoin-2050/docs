<!-- title: Store the state of a stateful signature key safely in Rust -->
<!-- description: Sign with short SHRINCS signatures in Rust: reserve a leaf, write the new state to disk so that no power cut can lose it, sign once, and keep other signers out. -->
# Sign with a state

A key also has a number of short signatures. Each one uses up a leaf of the key, and a counter says which leaf comes next.

## Before you sign

**If the same leaf ever signs two messages, anyone can forge your signature.** So the order counts: take a leaf, store the new counter so that a power cut does not lose it, and only then sign. If something fails in between, one signature is lost, and nothing worse.

Never put an old counter back: not from a backup, not from the image of a disk, not from a virtual machine that you restart. Never copy it to a second machine.

This program does it on Linux and macOS. Windows does not open a directory as this one does: there, take [the example of the repository](https://github.com/bitcoin-2050/shrincs-rs/tree/main/examples/stateful_signer), which works on the three.

```rust
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use bitcoin2050_shrincs::{
    FxmssStructure, STATE_RECORD_SIZE_BYTES, SecretKey, Signature, StateRecord, TreeShape,
    generate_keys, sign_stateful, verify,
};

/// The state of one key, in a directory of its own that no other signer can use meanwhile. Threads
/// share it in a `Mutex`.
struct Signer {
    directory: PathBuf,
    /// Held until the signer is dropped, or the program ends.
    _lock: File,
}

impl Signer {
    /// The first state of a new key. Refused if there is one already: a counter never starts again.
    fn create(directory: &Path, secret_key: &SecretKey) -> Result<Signer, Box<dyn Error>> {
        let signer = Signer::open(directory)?;
        if signer.state_path().exists() {
            return Err("this directory has a state already".into());
        }
        signer.store(&StateRecord::new(secret_key)?)?;
        Ok(signer)
    }

    fn open(directory: &Path) -> io::Result<Signer> {
        let lock = File::create(directory.join("lock"))?;
        lock.lock()?;
        Ok(Signer { directory: directory.to_owned(), _lock: lock })
    }

    fn state_path(&self) -> PathBuf {
        self.directory.join("state")
    }

    /// After a power cut, the file holds the old state or the new one, and never less.
    fn store(&self, record: &StateRecord) -> io::Result<()> {
        let new_path = self.directory.join("state.new");
        let mut file = File::create(&new_path)?;
        file.write_all(&record.to_bytes())?;
        file.sync_all()?;
        fs::rename(&new_path, self.state_path())?;
        File::open(&self.directory)?.sync_all()
    }

    /// `&mut`, although nothing in the signer changes: two threads would read the same counter.
    fn sign(
        &mut self,
        message: &[u8],
        secret_key: &SecretKey,
    ) -> Result<Signature, Box<dyn Error>> {
        let bytes = fs::read(self.state_path())?;
        let bytes = <[u8; STATE_RECORD_SIZE_BYTES]>::try_from(bytes)
            .map_err(|_| "the state has not the size of a state")?;
        let mut record = StateRecord::from_bytes(bytes);

        // 1. Take a leaf. 2. Store the state. 3. Only now, sign.
        let reservation = record.reserve(secret_key)?;
        self.store(&record)?;
        Ok(sign_stateful(message, b"", secret_key, reservation)?)
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    // A seed that anyone can guess: only for an example. See "Sign and verify" for a real one.
    let secret_key = generate_keys(&[7; 48], FxmssStructure::new(TreeShape::Unbalanced, 31)?);
    let public_key = secret_key.public_key().to_bytes();
    let directory = std::env::temp_dir().join(format!("shrincs-state-{}", std::process::id()));
    fs::create_dir_all(&directory)?;

    let mut signer = Signer::create(&directory, &secret_key)?;
    for message in [&b"the first"[..], b"the second"] {
        let signature = signer.sign(message, &secret_key)?;
        verify(message, signature.as_bytes(), b"", &public_key)?;
        println!("signed on {} bytes", signature.as_bytes().len());
    }
    drop(signer);
    fs::remove_dir_all(&directory)?;
    Ok(())
}
```

- **Two threads never sign at once.** The lock keeps other signers out, and not the threads that share this one: that is why `sign` takes `&mut self`. The compiler then refuses to share a `Signer`, unless you put it in a `Mutex`. Do not change it to `&self`.
- Keep the directory on a disk of the machine: a lock on a network drive may keep nobody out.
- **After an error, do not try to repair the state.** Sign [without a state](sign.md): the same key can, and the signature is as good.
- **A reservation signs once.** It cannot be cloned, and `sign_stateful` takes it away from you: the compiler refuses a second signature.
- **The state shows damage, not forgery.** Whoever can write your file can put an older counter with a right checksum. Protect it like the key.
- Once all the short signatures are used, `reserve` says `StateError::Exhausted`. The key still signs without a state.
- Before it gives a short signature, the crate verifies it, with your message and the public key. If the key changed or the computation went wrong, you get `SignError::InconsistentSecretKey` and no signature.

The key itself is not stored here: keep it encrypted. **Never make a new state for a key that has signed**, one that you find in a backup without its state for instance: it would start again at its first leaf. Such a key signs without a state only.

## Sign often

Each short signature makes the whole tree of the key again, which takes milliseconds. A program that signs often keeps the tree, with the `Signer` of the crate, `bitcoin2050_shrincs::Signer`: its `sign_stateful` takes the same reservation, gives the same bytes, and takes microseconds. The tree is not secret. If it changes in memory, the signature does not lead to the root of the key: you do not get it, and its leaf is lost. The tree of a balanced key deeper than 16 is not kept. The [README of the crate](https://github.com/bitcoin-2050/shrincs-rs) has the example.
