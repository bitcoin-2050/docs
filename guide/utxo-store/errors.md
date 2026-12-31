<!-- title: UTXO store errors in Rust: missing coin, damage, locked -->
<!-- description: The errors of bitcoin2050-utxo-store: which one means an invalid block, which one stops the store, what a damaged or locked directory gives, and what to do. -->
# Errors

## Applying and undoing: `ApplyError`

| Error | It means | The store |
| --- | --- | --- |
| `MissingCoin` | the block spends a coin that is not there: it is invalid, **if the store stands at the block just before** | is unchanged, and goes on |
| `DuplicateCoin` | the block makes a coin that is already there (BIP30): it is invalid | is unchanged, and goes on |
| `AmountAboveMaxMoney` | an amount above 21 million coins: nobody validated the block | is unchanged, and goes on |
| `UndoMismatch` | the set does not hold what this block left, or the coins given back are not one for each output that it spent | is unchanged, and goes on |
| `NotTheLastBlock` | the block to undo is not the last one applied; both are named | is unchanged, and goes on |
| `Storage` | the disk failed, or a page is damaged | stops, if it was applying or undoing |

The store does not compare heights. If your program skipped a block, a good one gives `MissingCoin` too: look at `last_commit()` before you call a block invalid.

After `Storage`, every call answers with the first failure. Drop the store and open it again: it goes back to its last state on the disk. A lookup that fails stops nothing: only its answer is missing.

## Opening: `EngineError`

| Error | It means | Do |
| --- | --- | --- |
| `NoManifest` | no store was ever finished there | if a load was interrupted, delete the directory and load again; see [Open it again](open-again.md) |
| `ManifestMissing` | the directory has the files of a store, and not `MANIFEST`: a copy missed it | put a whole copy back; do not make a new store there |
| `DirectoryNotEmpty` | you make a store where there are files | choose another directory, or delete what an interrupted load left |
| `DirectoryLocked` | another process has it open | stop it |
| `ObfuscationKeyMissing` | the files are there, their key is not | find the key file, or make the store again |
| `ObfuscationKey` | the key file is there, and is not a key or cannot be read | take the one of your copy: see [its errors](../obfuscation/how-it-works.md#errors) |
| `JournalDamaged` | the disk changed what was written for good, or a file of the journal is missing or cut short, after a bad copy for instance: `last_readable` is the last block that can be read | with the blocks after it, open again with `damaged_journal: DamagedJournal::GoBack`, and apply them; without them, make the store again |
| `NoWayBack` | you asked for `GoBack`, and the pages were written again since the last block that can be read: nothing holds that state any more | make the store again |
| `RunsWithoutTheirPolicy` | the store holds runs | open it with `YoungZonePolicy::SortedRuns` |
| `FileSystem` | the system refused | the message says what, and on which file: room, rights, a disk that fails |
| `Segment`, `SegmentFileSize`, `PageRecord`, `PageContent`, `PageOutOfOrder`, `DeletionPage`, `Manifest`, `TableFile`, `FileAboveBound`, `CheckpointUnitMissing` | the files are damaged, or a later version of the crate wrote them: the message says which | put a whole copy back, or make the store again |

`error.is_damage()` tells the two kinds apart: `true` when the files are no longer those of a whole store, `false` when they are as they were and something else is wrong. A program says "bring your copy back" for the first alone.

## Loading

| Error | It means | Do |
| --- | --- | --- |
| `KeysOutOfOrder` | the coins are not sorted, or one is given twice | sort by txid, then by index |
| `CoinNeverSpendable` | a coin that no script can spend, such as an `OP_RETURN` | leave it out: see `is_unspendable` |
| `Table` | the table of scripts cannot hold a script | see the error inside |

## Writing a run

| Error | It means | Do |
| --- | --- | --- |
| `RunWriteWithoutItsPolicy` | the store keeps no runs | open it with `YoungZonePolicy::SortedRuns` |
| `RunSourceNotReady` | your `wait_until_ready` said no | the message holds your reason; open the store again, it stands at its last write |
| `InconsistentMerge` | a run removes a coin that the store never had | your cache is wrong: make the store again |

`Stopped`, `MaintenanceVanished`, `MaintenanceOutOfStep` and `DeletingNamedFile` say that the store stopped to protect its files. Open it again. If they come back, it is a fault of the crate: report it.
