<!-- title: Remove the XOR mask from Bitcoin blk.dat files in Rust -->
<!-- description: Read the key of a Bitcoin node in xor.dat and unmask its blk*.dat files in Rust, from the first byte or in the middle of a file, as you read them. -->
# Read a masked file

The key is in `blocks/xor.dat`. An older node has none, and its files are as they are:

```rust
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use bitcoin2050_obfuscation::{ObfuscatedReader, ObfuscationKey, read_key_file};

/// The first four bytes of the first block file of `blocks`, without their mask.
fn first_bytes(blocks: &Path) -> Result<[u8; 4], Box<dyn std::error::Error>> {
    let key = read_key_file(&blocks.join("xor.dat"))?.unwrap_or(ObfuscationKey::NONE);
    let file = BufReader::new(File::open(blocks.join("blk00000.dat"))?);
    let mut plain = ObfuscatedReader::new(file, key);
    let mut start = [0; 4];
    plain.read_exact(&mut start)?;
    Ok(start)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Yours is in the directory of your node: /home/me/.bitcoin/blocks.
    let start = first_bytes(Path::new("blocks"))?;
    // On mainnet, these four bytes come before each block. Others mean a wrong key, or another network.
    assert_eq!(start, [0xf9, 0xbe, 0xb4, 0xd9]);
    Ok(())
}
```

A block file takes up to 128 MB: the reader unmasks it as you read it. If you already have the bytes of a whole file in memory, `key.applied_to_file(bytes)` unmasks them.

## A part of a large file

No need to unmask what comes before. Say where the part starts in its file:

```rust
use std::fs::File;
use std::io::{Read, Result, Seek, SeekFrom};

use bitcoin2050_obfuscation::ObfuscationKey;

/// The 80 bytes at `offset`: a block header, for instance.
fn read_part(file: &mut File, key: ObfuscationKey, offset: u64) -> Result<[u8; 80]> {
    let mut part = [0; 80];
    file.seek(SeekFrom::Start(offset))?;
    file.read_exact(&mut part)?;
    key.apply(&mut part, offset);
    Ok(part)
}
```

The offset is that of the file, not of the block. With another one, you get bytes that look random and no error.

A part that comes alone, from the network or from a pipe, cannot be sought: `ObfuscatedReader::starting_at(source, key, offset)` unmasks it as it comes.

## Which files

The mask of `xor.dat` is for the `blk*.dat` and `rev*.dat` files. The databases of a node have keys of their own, in another place.
