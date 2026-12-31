<!-- title: Bitcoin header rules and reject reasons, one by one -->
<!-- description: Every rule of a Bitcoin block header with the reject reason nodes give, such as high-hash, bad-diffbits or time-too-old, and what to do about it. -->
# Errors

## Which error, and what to do

| Error | It means | Do |
| --- | --- | --- |
| `HeaderCheckError::Invalid` | the header breaks a rule | refuse it, unless the reason is `time-too-new`: then ask again later |
| `HeaderCheckError::Context` | the crate could not judge | look at the headers you gave |
| `BlockCheckError::Invalid` | the block is not at its place, if its transactions are those of its header | refuse it, once you know that: see [Check the place of a block](place-of-a-block.md) |
| `BlockCheckError::Context` | the crate could not judge the block | give the median time of the blocks before it |

`ContextError` says what is missing: `MissingAncestor` a header that your ancestry does not have, `HeightOverflow` a parent at the last height a number can hold, `RetargetOverflow` a target that no valid chain has, `MissingParentMedianTime` the median time of the blocks before the one you check.

## The rules of a header

In the order they are checked. The reason is the one nodes give.

| Rule | Reason | What it asks |
| --- | --- | --- |
| `CONSENSUS-HEADER-001` | `high-hash` | the target is not negative |
| `CONSENSUS-HEADER-002` | `high-hash` | the target is not zero |
| `CONSENSUS-HEADER-003` | `high-hash` | the target fits in 256 bits |
| `CONSENSUS-HEADER-004` | `high-hash` | the target is not easier than the network allows |
| `CONSENSUS-HEADER-005` | `high-hash` | the hash of the header is not above its target |
| `CONSENSUS-HEADER-006` | `bad-diffbits` | the difficulty is the one expected at this height |
| `CONSENSUS-HEADER-007` | `time-too-old` | the time is after the median of the 11 blocks before |
| `CONSENSUS-HEADER-008` | `time-timewarp-attack` | the first block of a period is at most 600 seconds before its parent (BIP94, testnet4) |
| `CONSENSUS-HEADER-009` | `time-too-new` | the time is at most two hours ahead of your clock |
| `CONSENSUS-HEADER-010` | `bad-version` | version 2 or more, from the height of BIP34 on |
| `CONSENSUS-HEADER-011` | `bad-version` | version 3 or more, from the height of BIP66 on |
| `CONSENSUS-HEADER-012` | `bad-version` | version 4 or more, from the height of BIP65 on |

`bad-version` is followed by the version: `bad-version(0x00000001)`.

## The rules of the place of a block

| Rule | Reason | What it asks |
| --- | --- | --- |
| `CONSENSUS-BLOCK-006` | `bad-txns-nonfinal` | the lock time of every transaction has passed (BIP113) |
| `CONSENSUS-BLOCK-004` | `bad-cb-height` | the coinbase starts with the height of the block (BIP34) |
