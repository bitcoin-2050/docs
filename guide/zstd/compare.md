<!-- title: zstd crates for Rust: mzstd, zrip, ruzstd and C compared -->
<!-- description: Five ways to have zstd in a Rust program: bitcoin2050-zstd, mzstd, zrip, ruzstd and the C library. Speed and size at every level, and what each one does. -->
# Beside the other zstd crates

This page puts four other crates that bring zstd to a Rust program beside this one. `mzstd`, `zrip` and `ruzstd` are written in Rust, and the crate `zstd` builds the C library. Two more, `zstd-native` and `zstd-highway`, are measured [on x86-64](#on-x86-64).

## What each one does

| | **This crate** | `mzstd` | `zrip` | `ruzstd` | C library |
| --- | --- | --- | --- | --- | --- |
| Levels it writes | -131072 to 22 | -131072 to 22 | -7 to 4 | one, close to 1 | -131072 to 22 |
| Streams | reader, writer, buffers | reader, writer, buffers | reader, writer, buffers | reader to open; one call compresses | reader, writer, buffers |
| Dictionaries | open, compress, train | open, compress | open, compress, train | open, train (content alone) | open, compress, train |
| Several threads for one file | yes | yes, on threads you start | no | no | yes |
| Long distances | yes | yes | yes | no | yes |
| A file against its older version | yes | in part, as a dictionary | no | no | yes |
| Opening alone, without the compressor | yes | yes | yes | no | no |
| Limits set on a stream | window, output | window, input, output | window, output | window | window |
| `unsafe` code | one line, that asks for the functions made for your processor | none of its own, some in its dependencies | none of its own, some in a dependency you can leave out | some of its own | written in C |
| Dependencies | none | `fearless_simd`, `borrowed-buf`, `branches`, `thiserror` | `fearless_simd` | `twox-hash` | the library in C, and a C compiler |
| WebAssembly | yes | yes | yes | yes | yes, with a C compiler for it |
| Without the standard library | yes | yes | yes | yes | yes, with `zstd-safe` |
| The same bytes as the C library | no | yes | no | no | yes |
| Reading the middle of a file | yes | yes | no | no | yes, with `zstd-safe` |
| Several files in one, with their names | no | yes | no | no | no |
| Formats from before zstd 0.8 | no | no | no | no | yes |
| Rust | 1.89 | 1.89 | 1.89 | 1.87 | 1.64 |
| License | Apache-2.0 | MIT or Apache-2.0 | MIT | MIT | BSD-3-Clause |

What a crate leaves out may not matter to you. Here is what to look at:

- **You want little `unsafe` code, or few crates to review.** This crate has no dependency, and one `unsafe` line, that takes the functions made for your processor on x86-64. Those are safe code. `mzstd` and `zrip` have no `unsafe` code of their own, and use the vector instructions of the processor through `fearless_simd`, which has some. `zrip` builds without it, with `default-features = false`: then it has none at all, and is the one to take if this is what you ask.
- **You want the very bytes of the C library.** Take `mzstd`: its frames are the same. Those of this crate are its own, and every zstd program opens them.
- **You send many short messages with a dictionary.** This crate, `zrip` and the C library train one from your messages. `mzstd` uses one that you have. See [Compress small messages](dictionaries.md).
- **You compress large files.** This crate and the C library take a number of threads and do the rest. `mzstd` gives you tasks to run on threads of your own. See [Compress a large file faster, or smaller](large-files.md).
- **You read very old files.** Only the C library reads the formats from before zstd 0.8.

## Speed and size, level by level

| | **This crate** | `mzstd` | `zrip` | `ruzstd` | C library |
| --- | ---: | ---: | ---: | ---: | ---: |
| Compress, level 1, pieces of 16 KB | **566 MB/s**<br>80.7 MB | 509 MB/s, **1.11×**<br>80.9 MB | 593 MB/s, **0.95×**<br>86.0 MB | 118 MB/s, **4.7×**<br>98.1 MB | 547 MB/s, **1.03×**<br>80.9 MB |
| Compress, level 3, pieces of 16 KB | **473 MB/s**<br>79.2 MB | 385 MB/s, **1.2×**<br>79.2 MB | 444 MB/s, **1.06×**<br>84.4 MB |  | 444 MB/s, **1.06×**<br>79.2 MB |
| Compress, level 5, pieces of 16 KB | **255 MB/s**<br>76.9 MB | 159 MB/s, **1.6×**<br>76.5 MB |  |  | 179 MB/s, **1.4×**<br>76.5 MB |
| Compress, level 6, pieces of 16 KB | **222 MB/s**<br>76.6 MB | 121 MB/s, **1.8×**<br>75.9 MB |  |  | 136 MB/s, **1.6×**<br>75.9 MB |
| Compress, level 1, pieces of 64 KB | **711 MB/s**<br>76.1 MB | 589 MB/s, **1.2×**<br>76.7 MB | 780 MB/s, **0.91×**<br>82.4 MB | 133 MB/s, **5.3×**<br>92.3 MB | 701 MB/s, **as fast**<br>76.7 MB |
| Compress, level 2, pieces of 64 KB | **699 MB/s**<br>75.7 MB | 535 MB/s, **1.3×**<br>74.8 MB | 716 MB/s, **0.97×**<br>78.3 MB |  | 598 MB/s, **1.16×**<br>74.8 MB |
| Compress, level 3, pieces of 64 KB | **543 MB/s**<br>73.4 MB | 483 MB/s, **1.12×**<br>73.5 MB | 484 MB/s, **1.12×**<br>75.9 MB |  | 522 MB/s, **1.04×**<br>73.5 MB |
| Compress, level 5, pieces of 64 KB | **295 MB/s**<br>70.4 MB | 214 MB/s, **1.3×**<br>71.1 MB |  |  | 223 MB/s, **1.3×**<br>71.1 MB |
| Compress, level 6, pieces of 64 KB | **197 MB/s**<br>69.4 MB | 148 MB/s, **1.3×**<br>69.7 MB |  |  | 163 MB/s, **1.2×**<br>69.7 MB |
| Compress, level -7 | **1,339 MB/s**<br>108.3 MB | 1,025 MB/s, **1.3×**<br>109.4 MB | 1,390 MB/s, **0.96×**<br>111.1 MB |  | 1,125 MB/s, **1.19×**<br>109.4 MB |
| Compress, level -6 | **1,257 MB/s**<br>104.6 MB | 994 MB/s, **1.2×**<br>106.5 MB | 1,291 MB/s, **0.97×**<br>98.0 MB |  | 1,094 MB/s, **1.14×**<br>106.5 MB |
| Compress, level -5 | **1,228 MB/s**<br>102.2 MB | 953 MB/s, **1.2×**<br>103.0 MB | 1,240 MB/s, **as fast**<br>95.5 MB |  | 1,047 MB/s, **1.17×**<br>103.0 MB |
| Compress, level -4 | **1,138 MB/s**<br>98.3 MB | 896 MB/s, **1.2×**<br>98.8 MB | 1,128 MB/s, **as fast**<br>91.0 MB |  | 991 MB/s, **1.14×**<br>98.8 MB |
| Compress, level -3 | **1,048 MB/s**<br>93.8 MB | 864 MB/s, **1.2×**<br>94.6 MB | 1,021 MB/s, **1.02×**<br>86.9 MB |  | 955 MB/s, **1.09×**<br>94.6 MB |
| Compress, level -2 | **978 MB/s**<br>90.0 MB | 823 MB/s, **1.18×**<br>90.4 MB | 881 MB/s, **1.10×**<br>82.3 MB |  | 916 MB/s, **1.06×**<br>90.4 MB |
| Compress, level -1 | **911 MB/s**<br>87.6 MB | 775 MB/s, **1.17×**<br>86.9 MB | 851 MB/s, **1.07×**<br>80.6 MB |  | 868 MB/s, **1.04×**<br>86.9 MB |
| Compress, level 1 | **768 MB/s**<br>73.0 MB | 680 MB/s, **1.13×**<br>73.2 MB | 759 MB/s, **as fast**<br>75.1 MB | 140 MB/s, **5.4×**<br>90.8 MB | 752 MB/s, **1.02×**<br>73.2 MB |
| Compress, level 2 | **675 MB/s**<br>71.0 MB | 515 MB/s, **1.3×**<br>69.3 MB | 678 MB/s, **as fast**<br>73.0 MB |  | 553 MB/s, **1.2×**<br>69.3 MB |
| Compress, level 3 | **464 MB/s**<br>65.4 MB | 408 MB/s, **1.13×**<br>66.1 MB | 417 MB/s, **1.11×**<br>67.2 MB |  | 428 MB/s, **1.08×**<br>66.1 MB |
| Compress, level 4 | **437 MB/s**<br>63.9 MB | 397 MB/s, **1.09×**<br>65.0 MB | 379 MB/s, **1.15×**<br>65.4 MB |  | 417 MB/s, **1.04×**<br>65.0 MB |
| Compress, level 5 | **268 MB/s**<br>62.0 MB | 227 MB/s, **1.18×**<br>62.8 MB |  |  | 233 MB/s, **1.14×**<br>62.8 MB |
| Compress, level 6 | **216 MB/s**<br>60.8 MB | 164 MB/s, **1.3×**<br>61.2 MB |  |  | 169 MB/s, **1.2×**<br>61.2 MB |
| Compress, level 7 | **162 MB/s**<br>60.0 MB | 141 MB/s, **1.14×**<br>60.3 MB |  |  | 148 MB/s, **1.09×**<br>60.3 MB |
| Compress, level 8 | **122 MB/s**<br>59.3 MB | 107 MB/s, **1.13×**<br>59.7 MB |  |  | 115 MB/s, **1.06×**<br>59.7 MB |
| Compress, level 9 | **122 MB/s**<br>59.1 MB | 105 MB/s, **1.15×**<br>59.1 MB |  |  | 113 MB/s, **1.08×**<br>59.1 MB |
| Compress, level 10 | **92 MB/s**<br>58.1 MB | 79 MB/s, **1.15×**<br>58.4 MB |  |  | 86 MB/s, **1.06×**<br>58.4 MB |
| Compress, level 11 | **72 MB/s**<br>57.8 MB | 59 MB/s, **1.2×**<br>58.0 MB |  |  | 58 MB/s, **1.2×**<br>58.0 MB |
| Compress, level 12 | **67 MB/s**<br>57.5 MB | 56 MB/s, **1.2×**<br>57.9 MB |  |  | 55 MB/s, **1.2×**<br>57.9 MB |
| Compress, level 13 | **29 MB/s**<br>57.3 MB | 23 MB/s, **1.2×**<br>57.7 MB |  |  | 22 MB/s, **1.3×**<br>57.7 MB |
| Compress, level 16 | **11.7 MB/s**<br>54.5 MB | 10.7 MB/s, **1.09×**<br>55.3 MB |  |  | 9.1 MB/s, **1.2×**<br>55.3 MB |
| Compress, level 17 | **9.1 MB/s**<br>53.5 MB | 7.9 MB/s, **1.15×**<br>54.2 MB |  |  | 7.3 MB/s, **1.2×**<br>54.2 MB |
| Compress, level 19 | **6.3 MB/s**<br>52.9 MB | 5.3 MB/s, **1.19×**<br>52.9 MB |  |  | 4.8 MB/s, **1.3×**<br>52.9 MB |
| Compress, level 22 | **4.7 MB/s**<br>52.3 MB | 4.0 MB/s, **1.16×**<br>52.4 MB |  |  | 3.7 MB/s, **1.2×**<br>52.4 MB |
| Decompress, level 1, pieces of 16 KB | **1,661 MB/s** | 1,434 MB/s, **1.15×** | 1,387 MB/s, **1.19×** | 361 MB/s, **4.6×** | 1,393 MB/s, **1.19×** |
| Decompress, level 3, pieces of 16 KB | **1,547 MB/s** | 1,350 MB/s, **1.14×** | 1,293 MB/s, **1.19×** | 360 MB/s, **4.2×** | 1,299 MB/s, **1.19×** |
| Decompress, level 5, pieces of 16 KB | **1,601 MB/s** | 1,398 MB/s, **1.14×** | 1,349 MB/s, **1.18×** | 364 MB/s, **4.3×** | 1,348 MB/s, **1.18×** |
| Decompress, level 6, pieces of 16 KB | **1,644 MB/s** | 1,440 MB/s, **1.14×** | 1,389 MB/s, **1.18×** | 367 MB/s, **4.4×** | 1,389 MB/s, **1.18×** |
| Decompress, level 1, pieces of 64 KB | **2,070 MB/s** | 1,869 MB/s, **1.10×** | 1,720 MB/s, **1.2×** | 410 MB/s, **5.0×** | 1,764 MB/s, **1.17×** |
| Decompress, level 2, pieces of 64 KB | **1,934 MB/s** | 1,727 MB/s, **1.12×** | 1,569 MB/s, **1.2×** | 407 MB/s, **4.7×** | 1,610 MB/s, **1.2×** |
| Decompress, level 3, pieces of 64 KB | **2,049 MB/s** | 1,824 MB/s, **1.12×** | 1,674 MB/s, **1.2×** | 426 MB/s, **4.8×** | 1,709 MB/s, **1.19×** |
| Decompress, level 5, pieces of 64 KB | **1,877 MB/s** | 1,662 MB/s, **1.12×** | 1,485 MB/s, **1.2×** | 419 MB/s, **4.4×** | 1,522 MB/s, **1.2×** |
| Decompress, level 6, pieces of 64 KB | **1,975 MB/s** | 1,778 MB/s, **1.11×** | 1,614 MB/s, **1.2×** | 432 MB/s, **4.5×** | 1,639 MB/s, **1.2×** |
| Decompress, level -7 | **4,306 MB/s** | 3,740 MB/s, **1.15×** | 3,509 MB/s, **1.2×** | 1,011 MB/s, **4.2×** | 3,416 MB/s, **1.2×** |
| Decompress, level -6 | **4,198 MB/s** | 3,713 MB/s, **1.13×** | 3,392 MB/s, **1.2×** | 987 MB/s, **4.2×** | 3,327 MB/s, **1.2×** |
| Decompress, level -5 | **4,050 MB/s** | 3,542 MB/s, **1.14×** | 3,227 MB/s, **1.2×** | 940 MB/s, **4.3×** | 3,195 MB/s, **1.2×** |
| Decompress, level -4 | **3,899 MB/s** | 3,407 MB/s, **1.14×** | 3,078 MB/s, **1.2×** | 902 MB/s, **4.3×** | 3,082 MB/s, **1.2×** |
| Decompress, level -3 | **3,746 MB/s** | 3,254 MB/s, **1.15×** | 2,905 MB/s, **1.2×** | 856 MB/s, **4.3×** | 2,953 MB/s, **1.2×** |
| Decompress, level -2 | **3,612 MB/s** | 3,153 MB/s, **1.14×** | 2,781 MB/s, **1.2×** | 834 MB/s, **4.3×** | 2,856 MB/s, **1.2×** |
| Decompress, level -1 | **3,460 MB/s** | 3,038 MB/s, **1.13×** | 2,651 MB/s, **1.3×** | 788 MB/s, **4.3×** | 2,745 MB/s, **1.2×** |
| Decompress, level 1 | **2,406 MB/s** | 2,145 MB/s, **1.12×** | 1,978 MB/s, **1.2×** | 458 MB/s, **5.2×** | 2,011 MB/s, **1.19×** |
| Decompress, level 2 | **2,288 MB/s** | 2,028 MB/s, **1.12×** | 1,825 MB/s, **1.2×** | 486 MB/s, **4.7×** | 1,865 MB/s, **1.2×** |
| Decompress, level 3 | **2,206 MB/s** | 1,974 MB/s, **1.11×** | 1,776 MB/s, **1.2×** | 513 MB/s, **4.3×** | 1,808 MB/s, **1.2×** |
| Decompress, level 4 | **2,195 MB/s** | 1,990 MB/s, **1.10×** | 1,775 MB/s, **1.2×** | 538 MB/s, **4.0×** | 1,817 MB/s, **1.2×** |
| Decompress, level 5 | **2,167 MB/s** | 1,997 MB/s, **1.08×** | 1,766 MB/s, **1.2×** | 536 MB/s, **4.0×** | 1,814 MB/s, **1.19×** |
| Decompress, level 6 | **2,285 MB/s** | 2,083 MB/s, **1.09×** | 1,882 MB/s, **1.2×** | 543 MB/s, **4.2×** | 1,922 MB/s, **1.18×** |
| Decompress, level 7 | **2,329 MB/s** | 2,160 MB/s, **1.07×** | 1,935 MB/s, **1.2×** | 561 MB/s, **4.1×** | 1,970 MB/s, **1.18×** |
| Decompress, level 8 | **2,366 MB/s** | 2,216 MB/s, **1.06×** | 1,980 MB/s, **1.19×** | 550 MB/s, **4.3×** | 2,013 MB/s, **1.17×** |
| Decompress, level 9 | **2,331 MB/s** | 2,181 MB/s, **1.06×** | 1,967 MB/s, **1.18×** | 554 MB/s, **4.2×** | 2,015 MB/s, **1.15×** |
| Decompress, level 10 | **2,404 MB/s** | 2,287 MB/s, **1.05×** | 2,052 MB/s, **1.17×** | 578 MB/s, **4.1×** | 2,067 MB/s, **1.16×** |
| Decompress, level 11 | **2,440 MB/s** | 2,317 MB/s, **1.05×** | 2,092 MB/s, **1.16×** | 580 MB/s, **4.2×** | 2,114 MB/s, **1.15×** |
| Decompress, level 12 | **2,454 MB/s** | 2,348 MB/s, **1.04×** | 2,101 MB/s, **1.16×** | 585 MB/s, **4.1×** | 2,102 MB/s, **1.16×** |
| Decompress, level 13 | **2,415 MB/s** | 2,298 MB/s, **1.05×** | 2,068 MB/s, **1.16×** | 575 MB/s, **4.2×** | 2,090 MB/s, **1.15×** |
| Decompress, level 16 | **2,360 MB/s** | 2,184 MB/s, **1.08×** | 1,987 MB/s, **1.18×** | 611 MB/s, **3.8×** | 1,988 MB/s, **1.18×** |
| Decompress, level 17 | **2,307 MB/s** | 2,088 MB/s, **1.10×** | 1,944 MB/s, **1.18×** | 620 MB/s, **3.7×** | 1,955 MB/s, **1.17×** |
| Decompress, level 19 | **2,294 MB/s** | 2,047 MB/s, **1.12×** | 1,828 MB/s, **1.2×** | 623 MB/s, **3.6×** | 1,877 MB/s, **1.2×** |
| Decompress, level 22 | **2,084 MB/s** | 2,007 MB/s, **1.03×** | 1,766 MB/s, **1.18×** | 626 MB/s, **3.3×** | 1,893 MB/s, **1.10×** |

The twelve files of the [Silesia corpus](https://sun.aei.polsl.pl/~sdeor/index.php?page=silesia), 212 MB, on one thread of a 64-bit ARM processor: `mzstd` 0.2.19, `zrip` 0.8.38, `ruzstd` 0.9.1, and zstd 1.6.0 through the crate `zstd` 0.13.6. How to read it:

- The multiplier says how many times faster this crate is. Up to 2 % apart, the two are called as fast.
- Under a speed of compression comes the size of the compressed files.
- Under 1, the other one is faster.
- An empty cell is a level that the crate does not write.
- Each one goes from a buffer to a buffer, keeps its memory from one file to the next, and writes no checksum.
- All of them open the same frames, those of the C library.
- In pieces of 64 or 16 KB, each piece is compressed and opened on its own.
- Levels 14, 15 and 18 are not measured.

`zrip` compresses faster at levels -7 and -6, at level 1 when the files are cut into pieces, and at level 2 in pieces of 64 KB. From level 1 up, its files are 2 to 8 % larger than those of this crate. At levels -6 to -1 they are 6 to 9 % smaller.

On this corpus, the files of this crate are no larger than those of the C library, with three exceptions: up to 2.4 % larger at level 2, 0.7 % at level -1, and less than 1 % in pieces of 16 KB. A log that says the same lines again and again is smaller than its own up to level 12, up to 20 % larger at levels 13 to 15, and about the same from 16 on: choose 9 or 12 for logs, or 19. Other files go both ways too: sources and programs are up to 15 % larger at level 2, and texts of few letters up to 15 % smaller at levels 11 and 12.

### On x86-64

**There, this crate is not ahead.** The same work, on one thread of a 64-bit x86 processor with AVX2 and BMI2: under 1×, the other one is faster.

| | **This crate** | `zstd-native` | `zstd-highway` | C library |
| --- | ---: | ---: | ---: | ---: |
| Compress, level 1 | **347 MB/s**<br>73.0 MB | 425 MB/s, **0.82×**<br>73.2 MB | 704 MB/s, **0.49×**<br>70.8 MB | 415 MB/s, **0.84×**<br>73.2 MB |
| Compress, level 3 | **204 MB/s**<br>65.4 MB | 260 MB/s, **0.78×**<br>66.1 MB | 484 MB/s, **0.42×**<br>65.3 MB | 239 MB/s, **0.85×**<br>66.1 MB |
| Decompress, level 1 | **1,174 MB/s** | 1,302 MB/s, **0.90×** | 2,145 MB/s, **0.55×** | 1,206 MB/s, **0.97×** |
| Decompress, level 3 | **995 MB/s** | 1,102 MB/s, **0.90×** | 1,912 MB/s, **0.52×** | 966 MB/s, **1.03×** |

The three others read and write memory without a check, where the compiler checks every access here: that is a choice, and a part of the gap. The [README of the crate](https://github.com/bitcoin-2050/zstd#on-x86-64) has the short messages too.

## Small messages

| | **This crate** | `mzstd` | `zrip` | `ruzstd` | C library |
| --- | ---: | ---: | ---: | ---: | ---: |
| Compress, level 1, messages of 300 bytes | **215 MB/s**<br>213 bytes | 111 MB/s, **1.9×**<br>216 bytes | 144 MB/s, **1.4×**<br>218 bytes | 23 MB/s, **9.4×**<br>257 bytes | 104 MB/s, **2.0×**<br>216 bytes |
| Compress, level 3, messages of 300 bytes | **205 MB/s**<br>212 bytes | 103 MB/s, **1.9×**<br>215 bytes | 129 MB/s, **1.5×**<br>216 bytes |  | 101 MB/s, **2.0×**<br>215 bytes |
| Compress, level 1, messages of 1,000 bytes | **312 MB/s**<br>593 bytes | 225 MB/s, **1.3×**<br>595 bytes | 286 MB/s, **1.09×**<br>618 bytes | 51 MB/s, **6.1×**<br>745 bytes | 237 MB/s, **1.3×**<br>595 bytes |
| Compress, level 3, messages of 1,000 bytes | **293 MB/s**<br>585 bytes | 192 MB/s, **1.5×**<br>588 bytes | 233 MB/s, **1.2×**<br>606 bytes |  | 218 MB/s, **1.3×**<br>588 bytes |
| Compress, level 1, messages of 4,000 bytes | **453 MB/s**<br>2,017 bytes | 386 MB/s, **1.17×**<br>2,022 bytes | 465 MB/s, **0.97×**<br>2,152 bytes | 73 MB/s, **6.2×**<br>2,350 bytes | 424 MB/s, **1.06×**<br>2,022 bytes |
| Compress, level 3, messages of 4,000 bytes | **376 MB/s**<br>1,977 bytes | 302 MB/s, **1.2×**<br>1,983 bytes | 380 MB/s, **as fast**<br>2,135 bytes |  | 354 MB/s, **1.06×**<br>1,983 bytes |
| Compress, level 1, messages of 16,000 bytes | **540 MB/s**<br>7,180 bytes | 486 MB/s, **1.11×**<br>7,193 bytes | 607 MB/s, **0.88×**<br>7,787 bytes | 105 MB/s, **5.1×**<br>8,567 bytes | 528 MB/s, **1.02×**<br>7,193 bytes |
| Compress, level 3, messages of 16,000 bytes | **442 MB/s**<br>7,035 bytes | 354 MB/s, **1.2×**<br>7,023 bytes | 451 MB/s, **0.97×**<br>7,647 bytes |  | 407 MB/s, **1.08×**<br>7,023 bytes |
| Compress, level 1, messages of 300 bytes, with a dictionary | **548 MB/s**<br>164 bytes | 315 MB/s, **1.7×**<br>165 bytes | 556 MB/s, **as fast**<br>170 bytes |  | 420 MB/s, **1.3×**<br>165 bytes |
| Compress, level 3, messages of 300 bytes, with a dictionary | **362 MB/s**<br>147 bytes | 253 MB/s, **1.4×**<br>153 bytes | 322 MB/s, **1.12×**<br>148 bytes |  | 302 MB/s, **1.2×**<br>153 bytes |
| Compress, level 1, messages of 1,000 bytes, with a dictionary | **632 MB/s**<br>486 bytes | 438 MB/s, **1.4×**<br>486 bytes | 642 MB/s, **as fast**<br>506 bytes |  | 546 MB/s, **1.15×**<br>486 bytes |
| Compress, level 3, messages of 1,000 bytes, with a dictionary | **374 MB/s**<br>431 bytes | 306 MB/s, **1.2×**<br>448 bytes | 321 MB/s, **1.16×**<br>436 bytes |  | 321 MB/s, **1.16×**<br>448 bytes |
| Compress, level 1, messages of 4,000 bytes, with a dictionary | **505 MB/s**<br>1,769 bytes | 349 MB/s, **1.4×**<br>1,797 bytes | 443 MB/s, **1.13×**<br>1,847 bytes |  | 408 MB/s, **1.2×**<br>1,797 bytes |
| Compress, level 3, messages of 4,000 bytes, with a dictionary | **341 MB/s**<br>1,594 bytes | 256 MB/s, **1.3×**<br>1,659 bytes | 262 MB/s, **1.3×**<br>1,620 bytes |  | 261 MB/s, **1.3×**<br>1,659 bytes |
| Compress, level 1, messages of 16,000 bytes, with a dictionary | **568 MB/s**<br>6,729 bytes | 436 MB/s, **1.3×**<br>6,818 bytes | 561 MB/s, **as fast**<br>7,033 bytes |  | 533 MB/s, **1.06×**<br>6,818 bytes |
| Compress, level 3, messages of 16,000 bytes, with a dictionary | **358 MB/s**<br>6,144 bytes | 260 MB/s, **1.3×**<br>6,337 bytes | 282 MB/s, **1.2×**<br>6,231 bytes |  | 265 MB/s, **1.3×**<br>6,337 bytes |
| Decompress, level 1, messages of 300 bytes | **451 MB/s** | 292 MB/s, **1.5×** | 412 MB/s, **1.09×** | 170 MB/s, **2.6×** | 317 MB/s, **1.4×** |
| Decompress, level 3, messages of 300 bytes | **457 MB/s** | 301 MB/s, **1.5×** | 416 MB/s, **1.09×** | 172 MB/s, **2.6×** | 323 MB/s, **1.4×** |
| Decompress, level 1, messages of 1,000 bytes | **778 MB/s** | 578 MB/s, **1.3×** | 745 MB/s, **1.04×** | 220 MB/s, **3.5×** | 648 MB/s, **1.2×** |
| Decompress, level 3, messages of 1,000 bytes | **724 MB/s** | 549 MB/s, **1.3×** | 683 MB/s, **1.05×** | 216 MB/s, **3.3×** | 615 MB/s, **1.17×** |
| Decompress, level 1, messages of 4,000 bytes | **1,140 MB/s** | 956 MB/s, **1.19×** | 1,050 MB/s, **1.08×** | 270 MB/s, **4.2×** | 1,002 MB/s, **1.13×** |
| Decompress, level 3, messages of 4,000 bytes | **1,098 MB/s** | 924 MB/s, **1.18×** | 988 MB/s, **1.11×** | 266 MB/s, **4.1×** | 955 MB/s, **1.14×** |
| Decompress, level 1, messages of 16,000 bytes | **1,637 MB/s** | 1,368 MB/s, **1.19×** | 1,375 MB/s, **1.19×** | 335 MB/s, **4.8×** | 1,327 MB/s, **1.2×** |
| Decompress, level 3, messages of 16,000 bytes | **1,502 MB/s** | 1,277 MB/s, **1.17×** | 1,245 MB/s, **1.2×** | 337 MB/s, **4.4×** | 1,225 MB/s, **1.2×** |
| Decompress, level 1, messages of 300 bytes, with a dictionary | **930 MB/s** | 647 MB/s, **1.4×** | 807 MB/s, **1.15×** | 137 MB/s, **6.8×** | 713 MB/s, **1.3×** |
| Decompress, level 3, messages of 300 bytes, with a dictionary | **1,053 MB/s** | 802 MB/s, **1.3×** | 965 MB/s, **1.09×** | 141 MB/s, **7.4×** | 811 MB/s, **1.2×** |
| Decompress, level 1, messages of 1,000 bytes, with a dictionary | **1,055 MB/s** | 672 MB/s, **1.5×** | 862 MB/s, **1.2×** | 239 MB/s, **4.4×** | 717 MB/s, **1.4×** |
| Decompress, level 3, messages of 1,000 bytes, with a dictionary | **1,145 MB/s** | 774 MB/s, **1.4×** | 969 MB/s, **1.18×** | 243 MB/s, **4.7×** | 776 MB/s, **1.4×** |
| Decompress, level 1, messages of 4,000 bytes, with a dictionary | **1,601 MB/s** | 1,024 MB/s, **1.5×** | 1,319 MB/s, **1.2×** | 288 MB/s, **5.5×** | 1,019 MB/s, **1.5×** |
| Decompress, level 3, messages of 4,000 bytes, with a dictionary | **1,641 MB/s** | 1,022 MB/s, **1.6×** | 1,341 MB/s, **1.2×** | 298 MB/s, **5.5×** | 933 MB/s, **1.7×** |
| Decompress, level 1, messages of 16,000 bytes, with a dictionary | **1,509 MB/s** | 1,253 MB/s, **1.2×** | 1,478 MB/s, **1.02×** | 340 MB/s, **4.4×** | 1,217 MB/s, **1.2×** |
| Decompress, level 3, messages of 16,000 bytes, with a dictionary | **1,315 MB/s** | 1,075 MB/s, **1.2×** | 1,372 MB/s, **0.95×** | 338 MB/s, **3.8×** | 1,020 MB/s, **1.2×** |

A hundred messages come from each file of the same corpus, spread over it, and each one is compressed and opened alone. The dictionary is of 112 KB at most, trained on the rest of the file. Each crate prepares it once, before the first message. Under a speed of compression comes the size of a compressed message, on average. `ruzstd` opens with a dictionary, and does not compress with one.

`zrip` compresses messages of 4,000 bytes or more faster at level 1, and those of 16,000 bytes at level 3; they are 7 to 9 % larger. With a dictionary, it opens messages of 16,000 bytes faster, at level 3. It also compresses some short messages faster at levels 2 and -1, which are not in this table.

## Measure your own files

From one processor to another, and from one kind of data to another, the figures change. From the repository of the crate:

```sh
SILESIA=<folder> cargo bench --bench comparison -- 1 3 9 19
SILESIA=<folder> cargo bench --bench small_messages -- 300 1000 4000
```
