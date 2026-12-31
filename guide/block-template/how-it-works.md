<!-- title: How a Bitcoin block template is made: selection and checks -->
<!-- description: How transactions are chosen for a Bitcoin block template, the limits they must fit in, every rule checked before a miner starts, and how the crate is tested. -->
# How it works

## Choosing the transactions

`TransactionGraph` keeps transactions that depend on each other in groups. Each time one changes, [`mempool-cluster`](../mempool-cluster/README.md) puts it in order and cuts it into chunks: transactions to take together or leave together. All the chunks of the mempool are kept in one list, the best paid first.

A template walks down that list, and takes each chunk that fits:

- in weight and in signature checks, both strictly below the limits of a block;
- with every lock time passed.

A chunk left out shuts out the following ones of its group, for they may spend its outputs. The walk ends at the lowest fee rate you accept, or when the block is nearly full and a thousand chunks in a row did not fit.

Two programs that use this crate, with the same transactions, have them in the same order: when rates are equal, the weights then the txids decide.

A group has 64 transactions and 101,000 virtual bytes at most, as in nodes. `add_transaction` refuses one that would make it larger, and leaves the graph as it was.

## Making the block

The coinbase writes the height, claims the subsidy and the fees, and commits to the witnesses. Its lock time is the height before, so that it cannot be the same as an older coinbase. The header takes the time of your clock, or the earliest allowed if your clock is late, and the difficulty that follows from the chain.

## Checking it

`build` then checks the result as nodes check a block that they receive, all but the Merkle root, the proof of work, and the signature that a signet asks for. Nothing that the template says of itself is believed: txids, weights, fees and height are computed again. It looks at sizes, each transaction, signature operations, the header in its place, lock times, the witness commitment, coins, maturity, amounts, scripts, and what the coinbase claims. Scripts that the `ScriptExecutionCache` has seen pass under the same rules are not run again. This is what makes the check quick enough to be done each time.

The cache is limited in memory, 16 MiB unless told otherwise. When it is full, the oldest leave, and their scripts are simply run again.

## How it is tested

- A hundred and fifty blocks are mined from templates, one on the other from the first block of regtest, then validated as any chain is by [`validation`](../validation/README.md).
- Each rule of a block is broken by the least that breaks it, and must be refused for the reason that nodes give.
- The JSON is read back by another library, down to the bytes of each transaction.
- A fuzzing program adds and removes transactions at random, and looks for a child placed before its parent.
