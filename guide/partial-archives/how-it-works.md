<!-- title: A rule to split the Bitcoin chain between pruned nodes -->
<!-- description: Units of two weeks, classes, the bytes of the announcement, what a lying peer can and cannot obtain, and the errors of bitcoin2050-partial-archives. -->
# How it works

## Units and classes

A unit is 2,016 blocks in a row, a period of difficulty: about two weeks. With `S` classes, unit `u` belongs to class `u mod S`.

So the class of a height is a computation, and two nodes that never met agree on it. Each class is spread over the whole chain: it has old light blocks and recent heavy ones, and none is worth more than another. When the chain grows, nothing moves: a new unit goes to the class whose turn it is.

## How many nodes it takes

With 20 classes, and one drawn at random by each node, this is how often every class is kept by somebody:

| Nodes | All 20 classes are kept |
| ---: | ---: |
| 60 | 36 times out of 100 |
| 100 | 89 times out of 100 |
| 150 | 99 times out of 100 |

The choice of an [extra class](save-a-rare-part.md) fills the holes that nodes can see. It makes a loss less likely, not impossible. Somewhere, somebody must still keep everything.

## The announcement

| Bytes | What they are |
| ---: | --- |
| 1 | the version, 1 |
| 4 | the blocks of a unit |
| 2 | the number of classes, 4,040 at most |
| one bit for each class | the classes served |

It fits in the 512 bytes that BIP434 allows. There is one way to write an announcement, and any other is refused.

## Safety

- **A peer can lie** about what it has. Count what it sends, not what it says.
- **A peer can fetch a block from you, or from another, and pass it on.** Nothing here proves that it keeps anything.
- **Peers can come and go to push you around.** The rule changes its mind slowly, on purpose.
- **What you announce tells who you are.** A rare set of classes makes your node easy to recognise from one address to another.

If bytes make the crate panic, use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/partial-archives), not an issue.

## Errors

`ClassesError`, for the text of an option:

| Error | It means |
| --- | --- |
| `Malformed` | the text is not `20:3` or `40:3,17`; the reason is inside |
| `TooManyClasses` | more than 4,040 classes: an announcement could not name them |
| `NoClassKept` | no class at all |
| `ClassOutOfRange` | classes are numbered from 0: the last of 20 is 19 |
| `DuplicateClass` | the same class twice |

`AnnouncementError`, for the bytes of a peer:

| Error | It means | Do |
| --- | --- | --- |
| `UnknownVersion` | a later version | ignore the announcement, keep the peer |
| `TooLong`, `Truncated`, `BytesAfter`, `BitmapLength` | a wrong size | ignore it |
| `LengthNotAllowed`, `IdentifierLength` | the message itself is not made as BIP434 says | ignore it |
| `ZeroUnit`, `ClassCountOutOfRange`, `ClassBeyondCount` | numbers that make no sense | ignore it |
