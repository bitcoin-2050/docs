<!-- title: Decompress untrusted zstd data in Rust without a bomb -->
<!-- description: Open zstd data from a stranger in Rust: limit the output and the window, so that a few bytes cannot fill the memory or the disk, in one call or as a stream. -->
# Open data from a stranger

A few bytes can unpack into gigabytes. Say how much you accept: what goes past it is refused before it is written.

**Not checked here:** who sent the data, and whether what is inside is what you expect. A checksum tells you that the bytes did not change by accident. Whoever changes them on purpose changes it too.

```rust
use bitcoin2050_zstd::error::LimitExceeded;
use bitcoin2050_zstd::{
    CompressionLevel, DecodeError, DecoderLimits, EncoderOptions, compress, decompress,
};

/// The largest picture that we accept, once opened.
const LARGEST_PICTURE_BYTES: u64 = 8 << 20;

fn open_picture(upload: &[u8]) -> Result<Vec<u8>, DecodeError> {
    decompress(upload, &DecoderLimits::for_output(LARGEST_PICTURE_BYTES), None)
}

fn main() {
    let options = EncoderOptions::new(CompressionLevel::DEFAULT);
    let bomb = compress(&vec![0; 50_000_000], &options);
    println!("{} bytes that hide 50 million", bomb.len());

    let too_large = LimitExceeded::Output {
        requested_bytes: 50_000_000,
        limit_bytes: LARGEST_PICTURE_BYTES,
    };
    assert_eq!(open_picture(&bomb), Err(DecodeError::Limit(too_large)));
}
```

The limit is for everything in `upload` together, even if it holds many frames. It is also the most that one call puts in the result: a frame that announces more is refused before any memory is taken for it, and one that announces nothing is opened up to the limit, then refused. Either way, `decompress` gives you nothing of it.

## As a stream

A stream opened with `Decoder::new` accepts any amount, and windows up to 128 MiB, like the `zstd` program. Set both limits:

```rust
use std::io::{self, Read, Write};

use bitcoin2050_zstd::parameters::{
    DecompressionParameter, DecompressionParameters, ParameterError,
};
use bitcoin2050_zstd::stream::{read::Decoder, refusal_of};
use bitcoin2050_zstd::{CompressionLevel, DecodeError, EncoderOptions, compress};

fn limits() -> Result<DecompressionParameters, ParameterError> {
    let mut limits = DecompressionParameters::default();
    // 100 MB on the disk, and 2 to the power of 23, 8 MiB, of window in memory.
    limits.set(DecompressionParameter::MaxOutputBytes(Some(100_000_000)))?;
    limits.set(DecompressionParameter::WindowLogMax(23))?;
    Ok(limits)
}

/// Writes what `upload` holds. After an error, `destination` holds its beginning: throw it away.
fn receive(
    upload: impl Read,
    destination: &mut impl Write,
    limits: &DecompressionParameters,
) -> io::Result<u64> {
    let mut decoder = Decoder::with_parameters(upload, limits, None);
    io::copy(&mut decoder, destination)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = EncoderOptions::new(CompressionLevel::DEFAULT);
    let honest = compress(&vec![1; 3_000_000], &options);
    let bomb = compress(&vec![0; 200_000_000], &options);

    let limits = limits()?;
    assert_eq!(receive(honest.as_slice(), &mut io::sink(), &limits)?, 3_000_000);
    let Err(error) = receive(bomb.as_slice(), &mut io::sink(), &limits) else {
        return Err("the bomb was opened".into());
    };
    assert!(matches!(refusal_of(&error), Some(DecodeError::Limit(_))));
    Ok(())
}
```

With a window of 8 MiB, you open what levels 1 to 19 write. Levels 20 to 22 and `zstd --long` ask for more.

## A limit for the time

The limits bound the memory and the disk. The time follows from what goes in and what comes out: limit the size of the upload too. For a stream that comes slowly on purpose, put a time limit on the connection.
