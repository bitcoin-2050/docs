<!-- title: Stop antivirus from deleting your Bitcoin data files, in Rust -->
<!-- description: Draw a key once, keep it beside your files and mask everything your Rust program writes, so that an antivirus finds no virus signature in Bitcoin data. -->
# Mask your own files

Draw a key once, keep it beside the files, and use it for each of them. The same call masks and unmasks.

```rust
use std::path::Path;

use bitcoin2050_obfuscation::{ObfuscationKey, read_key_file, read_or_create_key_file};

/// The key of the files in `directory`. It is drawn once, before there is any file.
fn key_of(directory: &Path) -> Result<ObfuscationKey, Box<dyn std::error::Error>> {
    let path = directory.join("xor.dat");
    if let Some(key) = read_key_file(&path)? {
        return Ok(key);
    }
    // Files without their key: with a new one, they would read as noise, and no error would tell.
    if std::fs::read_dir(directory)?.next().is_some() {
        return Err("there are files here, and their key is missing".into());
    }
    Ok(read_or_create_key_file(&path)?)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = std::env::temp_dir().join(format!("mask-your-files-{}", std::process::id()));
    std::fs::create_dir_all(&directory)?;

    let key = key_of(&directory)?;
    let file = directory.join("index.dat");
    std::fs::write(&file, key.applied_to_file(b"bytes that strangers chose".to_vec()))?;

    // Another day.
    let key = key_of(&directory)?;
    let plain = key.applied_to_file(std::fs::read(&file)?);
    assert_eq!(plain, b"bytes that strangers chose");
    std::fs::remove_dir_all(&directory)?;
    Ok(())
}
```

## The key comes first

`read_or_create_key_file` writes the key and syncs it before it returns, so that a power cut does not leave masked files without their key. A key that exists is never replaced, since the files it masks could no longer be read. Programs that start together all get the same key; `create_key_file` refuses instead when there is one.

**Draw a key only for an empty directory.** If a copy forgot `xor.dat`, a program that draws a new key reads all the old files as noise, and nothing says so. If your files are already there in clear, keep `ObfuscationKey::NONE` for them.

## Write in pieces

`key.apply(&mut piece, offset)` masks a piece, with its place in the file. When you append to a file, the offset is its length before you write.
