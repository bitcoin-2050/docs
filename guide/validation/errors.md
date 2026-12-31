<!-- title: Why a Bitcoin block is invalid: every reject reason -->
<!-- description: Every reason a Bitcoin block is refused, such as bad-txnmrklroot or bad-cb-amount, what each means, and the errors that are not verdicts. -->
# Errors

## A verdict, or a fault

| What you get | It means | Do |
| --- | --- | --- |
| `ChainOutcome::first_failure`, `ChainError::InvalidBlock` | this block, as you gave it, is invalid | see whether the block or your copy is at fault, just below |
| `ExecutionError` | no verdict: something failed on your side | see below |
| `ChainError::BlockTimes` | the batch does not follow the last block | give the blocks in order |
| `ChainError::NotTheGenesisBlock`, `ChainError::GenesisRefused` | the first block is not that of this network | check the network, and the first block |
| `ChainError::UnjudgedInputs` | your verifier left scripts without a verdict | do not call the chain valid |
| `ChainError::Execution`, `ChainError::IncompleteBatch` | no verdict: a fault, of your side or of the crate | see `ExecutionError` below |
| `BlockFilesError` | the files do not hold the chain up to the tip | see below |

For the files of a node, `FeedError::refused_block` gives what a program keeps of a refusal: the height, the hash and the reason of the block. It is `None` when no block is to blame.

`validate_block_files` gives `Ok` when the chain is valid **up to `tip`**. If `unlinked_block_count` is not 0, the next block is missing from the files or damaged, and that many others wait after it. To make sure of the end, name the last block: `ChainEnd::Named`.

## The block, or your copy of it

Anyone can put other transactions, or other witnesses, behind a good header. Then the reason speaks of the copy you have, not of the block: ask somebody else for it, and **do not remember its hash as invalid**.

These reasons can come from a bad copy: `bad-txnmrklroot`, `bad-txns-duplicate`, `bad-witness-merkle-match`, `bad-witness-nonce-size`, `unexpected-witness`, `bad-cb-missing`, and bytes that do not decode. To know, call `check_block_mutation` first, as in [Check a block just received](a-received-block.md): it alone tells a bad copy from a bad block. Once it passed, any reason is that of the block itself: refuse it, and all that follow it.

## The reasons

`BlockError::reject_reason` gives the words that nodes use. When a block breaks several rules, two programs may name two different ones.

### The block alone

| Reason | What happened |
| --- | --- |
| `high-hash` | the header does not carry the work it claims |
| `bad-txnmrklroot` | the transactions are not those of the header |
| `bad-txns-duplicate` | transactions are repeated in a way that keeps the Merkle root (CVE-2012-2459) |
| `bad-blk-length` | no transaction, or more than a million bytes without the witnesses |
| `bad-blk-weight` | heavier than 4,000,000 |
| `bad-blk-sigops` | too many signature operations |
| `bad-cb-missing` | the first transaction is not a coinbase |
| `bad-cb-multiple` | there is a second coinbase |
| `bad-cb-length` | the script of the coinbase does not have between 2 and 100 bytes |
| `bad-witness-merkle-match` | the witnesses are not those the block commits to |
| `bad-witness-nonce-size` | the witness of the coinbase is not one item of 32 bytes |
| `unexpected-witness` | there are witnesses, and the block commits to none |

### A transaction alone

| Reason | What happened |
| --- | --- |
| `bad-txns-vin-empty`, `bad-txns-vout-empty` | no input, or no output |
| `bad-txns-vout-negative` | an amount below zero |
| `bad-txns-vout-toolarge`, `bad-txns-txouttotal-toolarge` | more than 21 million bitcoins, in one output or in all |
| `bad-txns-inputs-duplicate` | the same coin spent twice in one transaction (CVE-2018-17144) |
| `bad-txns-prevout-null` | an input names no coin, outside of a coinbase |

### With its coins

| Reason | What happened |
| --- | --- |
| `bad-txns-inputs-missingorspent` | a coin that does not exist, or was spent before |
| `bad-txns-BIP30` | a transaction with the name of another one whose coins are not all spent |
| `bad-txns-premature-spend-of-coinbase` | the coin of a miner spent before 100 blocks |
| `bad-txns-inputvalues-outofrange` | the coins spent add up to more than 21 million bitcoins |
| `bad-txns-in-belowout` | the transaction gives more than it takes |
| `bad-txns-nonfinal` | a relative lock has not passed (BIP68) |
| `block-script-verify-flag-failed` | a script fails: the error inside says why |
| `bad-txns-accumulated-fee-outofrange` | the fees add up to more than 21 million bitcoins |
| `bad-cb-amount` | the miner takes more than the subsidy and the fees |

On a signet, `bad-signet-blksig` says that the block does not carry the signature that its signet asks for.

For a script, `InputRejected` holds the error of [`script`](../script/errors.md). When the files are read by the crate, the reasons of [`consensus`](../consensus/errors.md) can come too.

## When there is no verdict

`ExecutionError` never says that a block is bad.

| Error | Do |
| --- | --- |
| `BlockTimeUnknown` | give the times of the earlier blocks: `with_earlier_block_times` |
| `Store`, `Disconnect`, `InconsistentSpentCoins`, `OrderedThreadPanicked` | the set failed: build it again from what you saved |
| `WorkerPanicked` | a verifier of yours panicked, or the crate has a fault |
| `TooManyWorkers` | ask for 1,024 threads at most |
| `HeightOverflow`, `MissingBlock` | look at the segment you gave |
| any other | a fault of the crate: report it |

`leaves_the_set_unknown` answers the question that matters after a fault: can I still use my coins?

## The block files

| `BlockFilesError` | Do |
| --- | --- |
| `DamagedFile` | the position is in the error: let your node repair its files |
| `GenesisNotFound` | the files are of another network, or the node deleted its old blocks |
| `TipNotFound`, `TipAtOtherHeight` | check the hash and the height of the tip |
| `Delivery`, `HeaderUndecodable` | the files changed while they were read: start again |
| `OutOfPlace`, `OffChainProofOfWork` | a verdict: the block breaks a rule of its place |
| `HeightOverflow`, `ScannerStopped` | a fault that is not yours: report it |
