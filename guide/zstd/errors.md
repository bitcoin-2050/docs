<!-- title: zstd errors in Rust: truncated, checksum, unknown magic number -->
<!-- description: Each error of bitcoin2050-zstd and what to do: not zstd data, cut or damaged frames, limits, missing dictionaries, bad levels, and errors inside io::Error. -->
# Errors

What each error means, and what to do about it. Each one is a sentence too:

```rust
use bitcoin2050_zstd::{DecoderLimits, decompress};

fn main() {
    let limits = DecoderLimits::for_output(1 << 20);
    if let Err(error) = decompress(b"hello world", &limits, None) {
        assert_eq!(
            error.to_string(),
            "this is no zstd frame: unknown magic number 0x6c6c6568"
        );
    }
}
```

## Opening: `DecodeError`

| Error | It means | Do |
| --- | --- | --- |
| `NoFrame` | there was nothing to open | an empty file is not an empty content: see where it came from |
| `UnknownMagicNumber` | this is not zstd, or something follows the last frame | check what the file is, and where it ends |
| `Truncated` | the end is missing | get it again |
| `ChecksumMismatch` | the content changed | get it again |
| `Limit(Output)` | it holds more than you accept | refuse it, or raise the limit |
| `Limit(Window)` | it looks further back than you accept | raise the limit if you have the memory |
| `DictionaryRequired` | it needs a dictionary: here is its number | find that dictionary |
| `DictionaryMismatch` | it needs another one than yours | the same |
| `DestinationTooSmall` | your buffer is too short: here is the size it needs, or the least it needs if the frame does not announce its size | give a larger one, if you accept that size |
| `ContentSizeMismatch`, `BlockTooLarge`, `ReservedBitSet`, `ReservedContentSize`, `ReservedBlockType`, `EmptyCompressedBlock`, `Literals`, `Sequences`, `Execution` | the frame is damaged, or was made to harm | get it again |
| `StreamRoomExceeded` | a fault of the crate | report it |

## In a stream

A reader or a writer gives an `io::Error`, as the standard library asks. `refusal_of` finds the `DecodeError` inside, and `pledge_refusal_of` the `PledgeError`. With several threads, `thread_panic_of` finds that one of them stopped, which is a fault of the crate: report it. If the three give `None`, look at your file or your connection.

Once a stream has refused its data, every later call gives the same error.

## Compressing

`compress` cannot fail. What can be wrong is what you ask for:

| Error | It means |
| --- | --- |
| `LevelOutOfRange` | no such level: they go from -131072 to 22 |
| `ParameterError` | a setting is out of its range: the message gives the range |
| `ParameterError::FrameInProgress` | a setting came after the first byte of a frame |
| `BufferTooSmall` | your buffer is too short: here is the size it needs |
| `PledgeError` | you gave more or fewer bytes than you had said |

## Dictionaries

| Error | It means | Do |
| --- | --- | --- |
| `TrainingError::NoSamples`, `NoDmer`, `ContentTooShort` | too few messages, or too short to learn from | give more of them |
| `TrainingError::DictionaryTooSmall` | the size you asked for has no room for its tables | ask for more: the error says how much |
| `TrainingError::ParameterOutOfRange` | a setting is out of its range | see the range in the error |
| `TrainingError::TrainingSetTooLarge` | more than 2 GiB of messages | give a part of them |
| `TrainingError::Format` | the tables of the dictionary cannot be made from these messages | give more of them, more varied |
| `DictionaryError` | the dictionary is damaged | get it again |
| `DictionarySetError` | two dictionaries have the same number, or one has none | keep them apart |

## Files that open in the middle: `SeekTableError`

| Error | It means | Do |
| --- | --- | --- |
| `NoTable` | the file does not end with a table | it is not seekable, or its end is missing: `zstd -d` may still open it |
| `ReservedBits` | the table is of a later format | update the crate |
| `TooManyFrames`, `TableLargerThanFile`, `WrongHeader`, `DamagedCheckFrame`, `FramesDoNotFillTheFile` | the table is damaged, or something was added to the file | get it again |
| `WrongTableChecksum` | the table is damaged, and the frames may be good | get the file again. `zstd -d` still opens the whole content |
| `WrongContentSize`, `WrongChecksum` | a frame does not hold what the table says | get it again: the other frames still open |
| `NoSuchFrame` | there are fewer frames than the number you asked for | see `SeekTable::frame_count` |
| `FrameContentOutOfRange` | you asked for frames of no byte, or of more than 1 GiB | choose another length |
