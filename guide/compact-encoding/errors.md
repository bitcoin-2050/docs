<!-- title: LEB128, amount and script decoding errors in Rust, explained -->
<!-- description: Truncated, Overlong, CountAboveStreamBytes and the other errors of bitcoin2050-compact-encoding: what each one says of your data, and what to do about it. -->
# Errors

Each function has a small error of its own, which says exactly what can go wrong there.

| Error | Variant | It means |
| --- | --- | --- |
| `Leb128Error` | `Truncated` | the bytes end inside the number |
| | `Overlong` | the number is written longer than needed |
| | `Overflow` | it does not fit in 64 bits |
| `VarIntError` | `Truncated` | the bytes end inside the number |
| | `AboveLargest` | it is above what you said the field can hold |
| `AmountError` | `AboveMaxMoney` | you compress more than 21 million coins |
| | `CompressedAboveMaxMoney` | what you read is the compression of no amount |
| `OutputScriptError` | `UnknownCode` | no template has this code |
| | `Truncated`, `Length` | the bytes end inside the script, or its length does not read |
| | `TemplateKeptWhole` | a script of a template is written whole: `write_output_script` never does that |
| `PayloadSizeMismatch` | | you rebuild a script from a hash or a key of the wrong size |
| `NodeScriptError` | `KeyNotOnCurve` | half of a public key that no key has |
| | `PayloadSizeMismatch` | you gave bytes of the wrong size for the form |
| `ContainerError` | `UnknownFormatVersion` | another version than yours, or something else |
| | any other | the lengths do not fit the bytes: cut, damaged, or you ask for another number of streams than was written |

## In a stream: `StreamReadError`

| Variant | It means |
| --- | --- |
| `Truncated` | the stream ends before the value |
| `Leb128` | a number does not read |
| `CountAboveStreamBytes` | a list announced longer than the bytes left |
| `ValueTooLarge` | a number too large for the type you read it into |
| `UnconsumedBytes` | `expect_end` found something left |

All of them name the stream.

When you read what you wrote yourself, an error means that the bytes were damaged, or that you read with another version of your format. When the bytes come from somebody else, refuse them.
