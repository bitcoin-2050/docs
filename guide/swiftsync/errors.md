<!-- title: SwiftSync errors in Rust: a bad hint, a bad coin or a bad chain -->
<!-- description: The errors of bitcoin2050-swiftsync for hints files, spent coin messages, undo records and blocks: what each means, and why none proves a block invalid. -->
# Errors

## No error here says that a block is invalid

The coins and the hints come from outside. When something does not fit, they may be the ones that lie. Ask another peer, take another hints file, or check the chain in the usual way: only that gives a verdict.

## On a block: `StepFault`

| Error | It means |
| --- | --- |
| `SpentCoinsDoNotFit` | there is not one coin for each input: the answer is of another block, or cut |
| `HintsDoNotFit` | the hints name an output that the block does not have |
| `CoinFromTheFuture` | a coin given says it comes from a later block |
| `SpentBeforeCreation` | a coin given says it comes from this block, and no transaction before makes it |
| `HeightBeyondCode` | a height that no chain has |
| `ChangesOfAnotherHeight` | the `changes` that you gave are those of a block at another height: look at your loop |
| `FirstTransactionSpends` | the first transaction of the block is no coinbase: check the block |

And at the end, sums that are not equal, or a repeated coinbase: something was wrong, without telling where.

## A hints file: `HintsfileError`

| Error | It means | Do |
| --- | --- | --- |
| `ForAnotherHeight` | the file is for another block than yours | take the one for your height |
| `UnknownMagic`, `UnsupportedVersion` | no hints file, or a format to come | check where it comes from |
| `Decode`, `Indices`, `TrailingBytes` | cut or damaged; the position is in the error | get it again |
| `BlockNotHinted` | you ask for height 0, or after the end of the file | ask for a height between 1 and `target_height` |
| `BlockCountMismatch` | you write more or fewer blocks than announced | look at your loop |

A hints file has no checksum. One bit changed on the way is often read as another list, without an error: the sums then differ at the end, and nothing passes.

`GenerationError` adds `BlockOutOfOrder` when the blocks are not given one after the other, and `Set` when your store cannot be read.

## A message: `SpentCoinsError`

Every variant means that no honest peer sends this, with the position of the fault: a script written whole when it has a short form, an amount above 21 million coins, more coins than a block can spend, inputs out of order. Hang up.

## An undo record: `UndoDecodeError`

| Error | It means |
| --- | --- |
| `EndsEarly`, `Decode` | the record is cut, or something follows it: check the size in the frame |
| any other | a value that no node writes: the file is damaged, or the mask was not removed |

## The salt

`SaltError`: the system gave no randomness. Do not go on with another salt.
