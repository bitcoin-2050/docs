<!-- title: Recover blocks from a damaged Bitcoin blk.dat file in Rust -->
<!-- description: Find where a blk*.dat file of a Bitcoin node is damaged, keep every block before the damage, and tell it from a file the node is still writing. -->
# Read a damaged file

A disk fails, a copy stops halfway. You keep every block before the damage, and learn where it is. This program says how each file ends, then does it again as if only the first half of each had been copied:

```rust
use std::path::Path;

use bitcoin2050_block_files::{BlockDirectory, FileEnd, NetworkMagic, scan_file};

/// Says how each block file of `blocks` ends, and returns the number of damaged ones.
fn report(blocks: &Path) -> Result<usize, Box<dyn std::error::Error>> {
    let directory = BlockDirectory::open(blocks, NetworkMagic::MAINNET)?;
    let mut damaged_count = 0;
    for file in directory.scan_all_files() {
        print!("{}: {} blocks, ", file.file_number, file.scan.blocks.len());
        match file.scan.end {
            FileEnd::Complete => println!("complete"),
            FileEnd::PreallocatedTail { offset_bytes } => println!("room left from {offset_bytes}"),
            FileEnd::Leftover { offset_bytes } => println!("an older block behind {offset_bytes}"),
            FileEnd::Damaged(error) => {
                println!("damaged: {error}");
                damaged_count += 1;
            }
        }
    }
    Ok(damaged_count)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(report(Path::new("blocks"))?, 0);

    // One file, as if only its first half had been copied.
    let directory = BlockDirectory::open(Path::new("blocks"), NetworkMagic::MAINNET)?;
    for &file_number in directory.file_numbers() {
        let bytes = std::fs::read(directory.file_path(file_number))?;
        let (half, _) = bytes.split_at(bytes.len() / 2);
        let scan = scan_file(half, file_number, directory.key(), directory.magic());
        println!("half of {file_number}: {} blocks, then {:?}", scan.blocks.len(), scan.end);
    }
    Ok(())
}
```

Always look at the end of a file: a program that only takes `scan.blocks` says nothing of what is missing.

## Four ways for a file to end

- `Complete`: the last block ends where the file ends.
- `PreallocatedTail`: only zeros follow. A node reserves room ahead in the file it is writing. This is no damage. After a power cut, zeros may also stand in the place of the last blocks, which the node has forgotten too.
- `Leftover`: older blocks, that the node wrote over after it was stopped at once. This is no damage either: no block of the chain is missing before them. The proof is in the files. On the main network, the node most often wrote the same blocks again since, and the scan finds the same bytes in them. On a test network of your own, it made others: the undo file, where the node writes the coins of each block of its chain, holds none of a block that would follow the last one. `scan_all_files` reads it when it has a doubt.
- `Damaged`: with the file, the position of the block, and what is wrong with it.

One damaged file does not stop the scan of the others.

## What a scan does not see

It reads the frame and the header of each block, and checks neither the header nor the rest. The file is then said to be complete.

- **A bit that changed in a transaction** shows later: `decode` may fail. If it does not, compare what `integrity()` says of the decoded block with `BlockIntegrity::Whole`, of [`primitives`](../primitives/hashes.md). The Merkle root alone lets a damaged signature through: it does not cover the witnesses.
- **A bit that changed in a header** gives the block another hash. The block after it no longer finds its parent, and [the order](go-through-the-chain.md) comes in two pieces, as if a block were missing. `NodeChain::open` looks for it, and `check_proof_of_work` of [`consensus`](../consensus/README.md) finds it too: a header that changed has lost its work.

`BlockReader::read_block` checks that the header is still the one that was scanned, in case the file changed in between.

## If your key is wrong

A file masked with another key gives `WrongMagic` at its first byte, as a file of another network does. The key is in `xor.dat`, in the same directory: this crate cannot read a copy of the `blk` files without it. The error asks for that file when it is not there.
