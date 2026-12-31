<!-- title: Damage, backups and antivirus: the files of a UTXO store -->
<!-- description: How bitcoin2050-utxo-store finds damage in its files, how to copy them, why they are masked with a key, and why this is not encryption. -->
# Your files

## Damage is an error

Every page and every record has a checksum. A bit that changed on the disk gives an error, with the file and the page, and not a coin that looks absent, nor another amount. This matters more than it seems: a node that believes a coin absent refuses a valid block, and follows a chain of its own.

A store with a damaged page cannot be repaired: put a whole copy back, or make it again, from a snapshot or from the blocks.

## Copy a store

Stop the program, or at least drop the `PageStore`, then copy the whole directory. A copy made while it writes may hold a manifest and files that do not go together.

Take the key file too. Without it, the store does not open: you get `EngineError::ObfuscationKeyMissing`.

## The mask

Anyone can put the signature of a virus in a Bitcoin script. It ends up among your coins, and an antivirus may then remove the file. So the files of a new store are masked by a random key, kept beside them. See [`obfuscation`](../obfuscation/README.md).

**This is not encryption.** Whoever reads the disk reads both. The coins of Bitcoin are public anyway.

## Files from somebody else

What is read from the disk is checked as if a stranger had written it: sizes before memory, checksums, order of the keys. Files made to harm give an error. But a store that somebody else made can hold false coins, in perfect order: compare its hash with the one that nodes know, as [`snapshot`](../snapshot/README.md) does.

## One process at a time

The directory is locked while it is open, and a second opening gives `EngineError::DirectoryLocked`. The lock goes with the process: a crash leaves nothing to remove by hand. Only `ReadOnlyStore`, which writes nothing, is opened by several processes at once, and not while a `PageStore` has the directory.

## Report a fault

A crash that loses what was flushed, or a coin that is wrong, is worth a report. Use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/utxo-store), not an issue.
