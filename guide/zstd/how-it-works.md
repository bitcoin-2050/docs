<!-- title: How zstd works: blocks, matches, windows and entropy codes -->
<!-- description: What a zstd frame holds, where the bytes are saved, what a level changes, and how bitcoin2050-zstd is tested against the C library in both directions. -->
# How it works

## A frame

| Part | What it says |
| --- | --- |
| the magic number | this is zstd |
| the header | the window, and maybe the size of the content and the number of a dictionary |
| the blocks | the content, 128 KiB at most in each |
| the checksum | 32 bits of the XXH64 of the content, unless it was left out |

The format is [RFC 8878](https://www.rfc-editor.org/rfc/rfc8878). The crate is written from it, and some of its searches follow the design of the C library, as its `NOTICE` says.

## Where the bytes are saved

Twice in each block:

1. **What was already seen is not written again.** "Copy 40 bytes from 1,200 bytes back" takes less room than the 40 bytes. Data without repetition gains nothing here.
2. **What is left is written with short codes for what is frequent**: Huffman codes for the plain bytes, and a finer kind, FSE, for the lengths and the distances.

A block that does not get smaller is kept as it is, so the result is never much larger than the content: `frame_info::compress_bound` gives the most it can take.

## What a level changes

The search. The low levels look at one place for each few bytes. The middle ones compare several candidates, and wait to see whether the next byte starts a longer copy. For large inputs, from 13 on the cheapest way to write a whole stretch is computed, not guessed, and from 16 on the search goes through a tree. The highest levels also look [further back](levels.md).

All of them write the same format, so whoever opens it never needs to know the level.

## The same result everywhere

The same call, with the same content and the same level, gives the same bytes on every machine. A test compares them at every level with fingerprints kept in the repository. A later version of the crate may write other bytes, valid too: compare contents, not compressed files.

## How it is tested

- The C library opens what this crate writes, at every level, as streams and with dictionaries. This crate opens what the C library writes.
- The examples of the RFC and of the documentation of zstd are read as they should.
- Twenty-seven fuzzing programs throw arbitrary and damaged data at the crate. Most of those that open data compare each answer with that of the `zstd` program, or with another path of the crate: a stream must give exactly what one call gives.

A few damaged frames that the `zstd` program still opens are refused here, because the format forbids them.
