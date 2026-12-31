<!-- title: Read the middle of a zstd file in Rust: the seekable format -->
<!-- description: Compress a file into frames with a table at its end, then read any part of it in Rust without opening the rest: the seekable format of zstd, with Read and Seek. -->
# Read the middle of a file

An ordinary `.zst` file is opened from its start: to read its last line, you open all that comes before. A seekable file is cut into frames that each open alone, and ends with a table that says where they are. Take it for a large log, a table that you search, or many files in one.

```rust
use std::error::Error;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom, Write};

use bitcoin2050_zstd::CompressionLevel;
use bitcoin2050_zstd::seekable::{Reader, Writer};

/// `line 0000042 of the log` and the end of the line.
const LINE_BYTES: u64 = 24;

fn main() -> Result<(), Box<dyn Error>> {
    let path = std::env::temp_dir().join(format!("zstd-seekable-{}.zst", std::process::id()));
    let mut writer = Writer::new(File::create(&path)?, CompressionLevel::DEFAULT);
    for line in 0..500_000 {
        writeln!(writer, "line {line:07} of the log")?;
    }
    writer.finish()?;

    let mut reader = Reader::new(File::open(&path)?)?;
    assert_eq!(reader.table().content_bytes(), 500_000 * LINE_BYTES);
    reader.seek(SeekFrom::Start(400_000 * LINE_BYTES))?;
    let mut line = [0; 23];
    reader.read_exact(&mut line)?;
    assert_eq!(&line, b"line 0400000 of the log");
    fs::remove_file(&path)?;
    Ok(())
}
```

`Reader` is a `Read` and a `Seek` over the content: the positions are those of the content, not of the compressed file. It holds one frame, and opens another one only when you leave it.

**Call `finish` at the end.** It writes the table. Without it the program `zstd` still opens what is there, and `Reader` refuses the file.

## How long a frame should be

`Writer::new` cuts every 1 MiB. `Writer::with_parameters` takes another length, up to 1 GiB, and the settings of [Choose a level](levels.md).

A short frame gives a part sooner: to read one line, its whole frame is opened. A long one compresses better, for a frame repeats nothing of the others. On the [Silesia corpus](https://sun.aei.polsl.pl/~sdeor/index.php?page=silesia), against one frame a file:

| Frames of | Level 3 | Level 9 |
| --- | ---: | ---: |
| 1 MiB | 2.2 % larger | 4.0 % larger |
| 128 KiB | 8.7 % larger | 11.7 % larger |

## Several files in one

Call `end_frame` after each file, and keep where the next one starts:

```rust
use std::io::{Cursor, Read, Seek, SeekFrom, Write};

use bitcoin2050_zstd::CompressionLevel;
use bitcoin2050_zstd::seekable::{Reader, Writer};

fn main() -> std::io::Result<()> {
    let mut writer = Writer::new(Vec::new(), CompressionLevel::DEFAULT);
    writer.write_all(b"the first file")?;
    writer.end_frame()?;
    let start_of_the_second = writer.position();
    writer.write_all(b"the second")?;
    writer.end_frame()?;
    writer.write_all(b"and the third")?;
    let archive = writer.finish()?;

    let mut reader = Reader::new(Cursor::new(archive))?;
    reader.seek(SeekFrom::Start(start_of_the_second))?;
    let mut second = [0; 10];
    reader.read_exact(&mut second)?;
    assert_eq!(&second, b"the second");
    Ok(())
}
```

The names and the places are yours to keep: the table knows frames, not files.

## Who opens it

- The program `zstd`, and any other: the table is in a frame that the format says to skip, and the whole content comes out.
- The [seekable reader](https://github.com/facebook/zstd/tree/dev/contrib/seekable_format) of the C library opens its parts. `Reader` opens the files that library writes, and compares the checksum of each frame when their table has them.

Whoever compresses the frames by themselves, on several machines for example, takes `SeekTable`: `add_frame` for each one, then `to_checked_bytes` for the end of the file. It needs `alloc` alone.

## A damaged table

The format gives the table no checksum, and one changed bit there moves all that comes after it: you would ask for a line and get another. So a file of `Writer` has one more frame, right before the table: a skippable one, that holds the checksum of the table. The table counts it as a frame of no content, and other programs pass over it. `Reader::new` compares it, and gives `SeekTableError::WrongTableChecksum` when the table is damaged.

A file of another program has nothing of this. Call `check_table` once, when you open it: it compares the table with the size that each frame gives, in some twenty bytes a frame. A frame that does not give its size is opened.

## A file sent by a stranger

The table is compared to the length of the file before anything is kept, and a frame must hold what the table says. `Reader::with_limits` says how much one frame may hold; without it, 1 GiB. An error is an `io::Error`: `table_refusal_of` finds the refusal of a table in it, and `stream::refusal_of` that of a frame. See [Open data from a stranger](strangers.md).
