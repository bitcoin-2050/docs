<!-- title: Validate Bitcoin blocks from strangers safely -->
<!-- description: What a hostile Bitcoin block cannot do to bitcoin2050-validation, how much memory it may take, and the faults that are not verdicts. -->
# Blocks from strangers

## What a block cannot do

- **Stop the program.** A block that is not one gives a verdict. A thread that panics is caught, and gives an error, unless you build with `panic = "abort"`: nothing is caught then.
- **Leave the set half changed.** A block is applied whole or not at all. After an invalid block, the set holds exactly the blocks before it.
- **Hide behind another.** The first invalid block in the order of the chain is the one you hear of, whatever the threads do.

## How much memory

- The blocks in flight: 64 by default, and as many confirmed ones waiting to be freed. Lower `PipelineOptions::window_blocks` on a small machine.
- The coins they spend: a block can be made to spend coins that take 250 times its own size, 244 MB. When you keep the undo records of many blocks, bound them with `UndoRetention::KeepUpTo`.
- The set itself, when it is in memory: it grows with the chain.

## What you must watch

- **The rules left to you.** Without them, a stranger can give you a chain that is cheap to make: see [Apply the rules left to you](what-is-left.md).
- **A bad copy is not a bad block**: see [Check a block just received](a-received-block.md).
- **An error is not a verdict.** `ExecutionError` says that something went wrong on your side. Never call a block invalid for it, and never call it valid either.
- **What you say was checked is believed.** `with_validated_headers`, `with_receipt_checks` and `HeaderCheck::AlreadyValidated` skip rules. Use them only for what you really checked.

## Report a fault

A block that this crate judges otherwise than the network, or that makes it hang, is a vulnerability. Do not open an issue: use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/validation).
