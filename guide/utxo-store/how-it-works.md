<!-- title: How a Bitcoin UTXO store works on disk: pages, journal, merges -->
<!-- description: Young coins in memory and in a journal, old ones in sorted pages of 4 KiB, a table of shared scripts, and the order of writes that survives a crash. -->
# How it works

## Young coins and old ones

Most coins are spent soon after they are made. So the store keeps two sets:

- **The young ones**, less than 1,000 blocks old unless you say otherwise, are in memory. Each block is also written at the end of a journal, which is read again when the store opens.
- **The old ones** are in pages of about 4 KiB, sorted by key, in files of about 64 MiB called segments.

A lookup tries the memory first. Then a filter tells, for most transactions that are not there, that no page needs to be read. Otherwise one page is.

## What a page holds

A page is packed: the amounts in a short form, the usual scripts reduced to their hash or their key, and the scripts that many coins share as a reference to a table. Each page has a checksum.

The short forms are those of [`compact-encoding`](../compact-encoding/README.md).

## Rounds of maintenance

Every 144 blocks, unless you say otherwise, a thread writes the young coins that got old into the pages, and drops those that were spent. It rewrites one segment at a time, so the extra room it needs is that of a segment, not that of the whole set.

With the policy `SortedRuns`, what leaves the memory is first written as a sorted run, and the runs are merged into the segments in the background.

## Why a crash loses nothing that was promised

A small file, the manifest, names all the others. Nothing is ever changed in place:

1. a new file is written, and synced;
2. a new manifest that names it is written beside the old one, synced, then renamed over it;
3. only then is the old file deleted.

At any moment, the manifest on the disk names files that are complete. When the store opens, it reads the manifest, replays the journal up to its last whole block, and deletes the files that nobody names.

## How it is checked

- **A set in memory**, plainly correct, is compared with the store after each block of drawn chains, undone blocks included.
- **A stop before each step** of every write, then an opening: the store is at a block that was applied, coin for coin.
- **Processes killed** at random moments, with `kill -9`, while they write.
- **A journal cut** at every one of its bytes, and damaged ones.
- **Files of the first version**, which still open.
- **Fuzz targets** for each format read from the disk.
