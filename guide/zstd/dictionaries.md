<!-- title: Compress small messages with a zstd dictionary in Rust -->
<!-- description: Train a zstd dictionary on a few of your messages in Rust, so that short JSON or records shrink too, share it, and replace it later without losing old data. -->
# Compress small messages

A short message has nothing to repeat, so it hardly shrinks alone. Show the crate some of your messages: it learns what they share, and keeps it in a dictionary, which both sides hold.

```rust
use std::error::Error;

use bitcoin2050_zstd::dictionary::{TrainingMethod, TrainingOptions, TrainingSamples};
use bitcoin2050_zstd::{
    DecodeError, DecoderLimits, Dictionary, EncoderDictionary, EncoderOptions, compress,
    compress_with_dictionary, decompress, train_dictionary,
};

/// None of our messages is longer.
const LARGEST_MESSAGE_BYTES: u64 = 1 << 16;

/// The bytes of a dictionary, to keep in a file and to give to both sides.
fn learn(messages: &[String]) -> Result<Vec<u8>, Box<dyn Error>> {
    let samples: Vec<&[u8]> = messages.iter().map(String::as_bytes).collect();
    let samples = TrainingSamples::new(&samples)?;
    let method = TrainingMethod::fast_cover();
    Ok(train_dictionary(&samples, method, TrainingOptions::new())?.bytes)
}

fn open(packed: &[u8], dictionary: &Dictionary) -> Result<Vec<u8>, DecodeError> {
    let limits = DecoderLimits::for_output(LARGEST_MESSAGE_BYTES);
    decompress(packed, &limits, Some(dictionary))
}

fn main() -> Result<(), Box<dyn Error>> {
    let messages: Vec<String> = (0..500)
        .map(|user| format!(r#"{{"user":{user},"action":"login","status":"accepted"}}"#))
        .collect();
    let learned = learn(&messages)?;

    let message = br#"{"user":812,"action":"logout","status":"accepted"}"#;
    let dictionary = EncoderDictionary::parse(&learned)?;
    let options = EncoderOptions::default();
    let packed = compress_with_dictionary(message, &options, &dictionary);
    assert!(packed.len() < compress(message, &options).len());

    assert_eq!(open(&packed, &Dictionary::parse(&learned)?)?, message);
    Ok(())
}
```

- **Keep the dictionary as long as the messages.** Without it, they are lost.
- **It must be the same on both sides, to the byte.** A frame names its dictionary by a number, so one that has another number is refused. But a damaged copy may keep its number: then only the checksum of the message sees it. Do not leave it out.
- **It holds pieces of the messages you gave.** Do not train on messages that hold secrets if the dictionary goes to others.
- Train on real messages, and judge the result on others. A few hundred are enough to start. The dictionary takes 110 KiB at most, unless you say otherwise in `TrainingOptions`.

## Replace a dictionary

Messages change, and an old dictionary gets worse. Train a new one, and keep the old ones to read with. Each frame takes the one that it names:

```rust
use std::error::Error;

use bitcoin2050_zstd::dictionary::{
    DictionarySet, TrainedDictionary, TrainingMethod, TrainingOptions, TrainingSamples,
    decompress_with_set,
};
use bitcoin2050_zstd::{
    DecodeError, DecoderLimits, Dictionary, EncoderDictionary, EncoderOptions,
    compress_with_dictionary, train_dictionary,
};

fn learn(word: &str) -> Result<TrainedDictionary, Box<dyn Error>> {
    let messages: Vec<String> =
        (0..500).map(|number| format!("{word} {number} was {word} again")).collect();
    let samples: Vec<&[u8]> = messages.iter().map(String::as_bytes).collect();
    let samples = TrainingSamples::new(&samples)?;
    Ok(train_dictionary(&samples, TrainingMethod::fast_cover(), TrainingOptions::new())?)
}

fn pack(message: &str, dictionary: &TrainedDictionary) -> Result<Vec<u8>, Box<dyn Error>> {
    let options = EncoderOptions::default();
    let dictionary = EncoderDictionary::parse(&dictionary.bytes)?;
    Ok(compress_with_dictionary(message.as_bytes(), &options, &dictionary))
}

fn main() -> Result<(), Box<dyn Error>> {
    let (last_year, this_year) = (learn("invoice")?, learn("receipt")?);
    let old = pack("invoice 7 was invoice again", &last_year)?;
    let new = pack("receipt 8 was receipt again", &this_year)?;

    let limits = DecoderLimits::for_output(1 << 16);
    let both = DictionarySet::new(vec![
        Dictionary::parse(&last_year.bytes)?,
        Dictionary::parse(&this_year.bytes)?,
    ])?;
    assert_eq!(decompress_with_set(&old, &limits, &both)?, b"invoice 7 was invoice again");
    assert_eq!(decompress_with_set(&new, &limits, &both)?, b"receipt 8 was receipt again");

    // The old one was thrown away too early.
    let only_new = DictionarySet::new(vec![Dictionary::parse(&this_year.bytes)?])?;
    let refusal = decompress_with_set(&old, &limits, &only_new);
    assert!(matches!(refusal, Err(DecodeError::DictionaryRequired { .. })));
    Ok(())
}
```

## A dictionary without training

Any bytes can serve: `Dictionary::raw_content` takes a typical message as it is. Such a dictionary has no number, so nothing says that a frame needs it, nor which one. `Dictionary::parse` also takes for one any bytes that do not start as a trained dictionary does: it cannot tell you that you gave it the wrong file.
