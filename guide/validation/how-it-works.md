<!-- title: How to validate Bitcoin blocks in parallel -->
<!-- description: How bitcoin2050-validation runs blocks through four stages on many threads and still gives the verdict of a single one, and how that is tested. -->
# How it works

## Four stages

| Stage | Order | What it does |
| --- | --- | --- |
| Check | any, on any thread | what the block can be judged on alone: work, Merkle root, sizes, coinbase, each transaction, witness commitment, weight |
| Connect | that of the chain | the coins it spends leave the set, those it makes enter it |
| Verify | any, on any thread | the amounts, the maturity of coinbases, the relative locks, every script |
| Confirm | that of the chain | the signature operations, the fees and the reward of the whole block, then it is final |

Most of the time goes into the scripts, and they are in a stage that needs no order. Only the coins need one: a block spends what the block before made.

## Why the answer is that of one thread

A block is confirmed only when every block before it is. If block 12 fails first on the clock, nothing is said until blocks 1 to 11 have their verdict: one of them may be invalid too, and it is that one you must hear of. Then everything connected after the first failure is disconnected.

`validate_sequentially` is the same functions on one thread, one block after the other. The other one changes when and where they run, never what they compute.

## The blocks in flight

`PipelineOptions` sets how many blocks may be handed out past the last one confirmed: 64 by default. It bounds the memory. A large block is cut into slices, by the number of its transactions and by the size of its inputs, so that several threads share it.

## In memory

`PreparedSet` is a set of coins made for this. The keys are hashed and the coins are built in the first stage, on any thread. When the turn of the block comes, there is only a table to look up and values to move. A coin holds its script when it is a usual one: a coin that comes or goes then asks nothing of the allocator.

## The scripts

`ScriptVerifier` judges them with [`script`](../script/README.md): the usual ones directly, the others by running them. It leaves none without a verdict. To put a cache before it, implement `InputVerifier`. A verifier that does not know a kind of script says `NotCovered`: `ChainValidator::finish` then refuses to call the chain valid.

## How it is checked

- **Hundreds of chains** drawn from a seed, with faults of thirteen kinds at drawn places: any number of threads gives the verdict, the first invalid block and the coins of one thread alone.
- **Every rule** reached exactly, then broken by the least that breaks it: one satoshi, one byte, one signature operation, one block.
- **Small chains** with real signatures and real work, made by another library, read back from block files.
- **One broken chain** for each rule that depends on the headers before.
- **Threads that panic**, a set that fails, blocks made to take gigabytes: the verdict or an error, never a hang.
- **A fuzz target** that compares the two ways to run.
