<!-- title: Block template errors in Rust, and the reason nodes give -->
<!-- description: Each error of bitcoin2050-block-template: a mempool that lost a transaction, an invalid template, a chain without its headers, a group that is too large. -->
# Errors

## No template: `TemplateError`

| Error | It means | Do |
| --- | --- | --- |
| `Invalid` | a transaction of the mempool cannot be in this block | see the reason, take it out, and [mine an empty block](safety.md) meanwhile |
| `InconsistentMempool` | your graph names a transaction that your mempool does not have | remove from both at the same time |
| `ChainContext` | your chain did not give a header that it should have | it must know the headers of the current period, and the eleven before the tip |
| `Overflow` | a fee or a weight that no transaction can have | your entries are wrong |
| `ClockOutOfRange` | the time given fits in no header | give seconds since 1970, not milliseconds |

## Why it is invalid: `ValidityError`

`reject_reason` gives the word that nodes use, `bad-cb-amount` for instance, or `None` when they have none. Its positions count the coinbase as 0.

| Error | It means |
| --- | --- |
| `NotOnTip` | the template follows another block than the last: it is too old |
| `MissingInput` | a transaction spends a coin that is not there: a block took it, or its parent is missing |
| `Inputs` | a coinbase spent too early, more spent than there is, or a relative lock still closed |
| `Scripts` | a script fails: the transaction was not verified, or under other rules |
| `NonFinal` | a lock time has not passed |
| `MissingCoinbase`, `CoinbaseHeight`, `WitnessNonceSize`, `WitnessCommitment`, `UnexpectedWitness` | your coinbase is not there, or lost its height or its commitment |
| `CoinbaseAmount` | your coinbase claims too much |
| `Weight`, `BlockLength`, `LegacySigopCount`, `SigopCost` | the block is too large: reserve more for your coinbase |
| `MerkleRoot`, `RepeatedTransactions` | the header is not that of these transactions |
| `Header` | the time or the difficulty is not that of the next block |
| `Transaction`, `SecondCoinbase`, `Bip30` | a transaction that no block can hold here |
| `Height`, `WrongEntry`, `WrongField` | the template says something false of itself, even if its block is valid: correct what you changed. From `build`, `WrongEntry` is a transaction of your mempool that pays less than you said |
| `ChainContext` | the chain lacks a header: no verdict |

## Sharing the reward: `PayoutError`

| Error | It means | Do |
| --- | --- | --- |
| `NotTheReward` | the shares do not add up to `coinbase_value` | give what is left of a division to one of them |
| `Coinbase` | no block can hold this coinbase: its script has more than 100 bytes, with the height | shorten what you added to it |
| `CoinbaseHeight` | the script of the coinbase does not start with the height any more | add your bytes after what is there |
| `TooHeavy`, `TooManySigops` | no room is left in the block for so many outputs | build the template with `AssemblerOptions::with_room_for` their scripts |

After an error of `pay`, the template is as it was before.

## Adding a transaction: `TransactionGraphError`

| Error | It means | Do |
| --- | --- | --- |
| `ClusterTooLarge` | the group would be larger than the `limits` that it names | refuse the transaction |
| `AlreadyPresent` | it waits already | nothing |
| `UnknownParent` | a parent that you named is not in the graph | name only those that wait |
| `FeeRate` | a fee or a weight that no transaction has: none at all, or a total | see [`mempool-cluster`](../mempool-cluster/how-it-works.md#errors) |
| `Graph`, `Linearize` | a fault of the crate | report it |

After an error of `add_transaction`, the graph is as it was before.
