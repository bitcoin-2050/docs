<!-- title: Write a Bitcoin blk.dat file in Rust, for tests or tools -->
<!-- description: Frame blocks as a Bitcoin node stores them in Rust, mask them with a key, and read the directory back: useful for tests that need a small chain on disk. -->
# Write block files

A program that reads the files of a node needs some to be tested with. `encode_record` puts a block in the frame a node writes, and the key masks it:

```rust
use std::fs;

use bitcoin2050_block_files::{
    BlockDirectory, NetworkMagic, OBFUSCATION_KEY_FILE_NAME, ObfuscationKey, encode_record,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let magic = NetworkMagic::MAINNET;
    let key = ObfuscationKey::from_bytes([1, 2, 3, 4, 5, 6, 7, 8]);
    let directory = std::env::temp_dir().join(format!("block-files-{}", std::process::id()));
    fs::create_dir_all(&directory)?;

    // The same block twice, for the example.
    let block = fs::read("block.raw")?;
    let mut file = encode_record(magic, &block)?;
    file.extend(encode_record(magic, &block)?);
    // The mask depends on the place of each byte in the file: apply it to the whole file.
    fs::write(directory.join("blk00000.dat"), key.applied_to_file(file))?;
    fs::write(directory.join(OBFUSCATION_KEY_FILE_NAME), key.as_bytes())?;

    let read_back = BlockDirectory::open(&directory, magic)?;
    let scans = read_back.scan_all_files();
    assert_eq!(scans.iter().map(|file| file.scan.blocks.len()).sum::<usize>(), 2);
    fs::remove_dir_all(&directory)?;
    Ok(())
}
```

A block smaller than a header or larger than 4,000,000 bytes is refused: no node would read it back.

Do not write into the directory of a node. It keeps an index of its files, and would not know of your blocks.
