# Examples check

`cargo test` compiles every Rust example of the guide, and runs it in this directory. The files here are those the examples read:

| File | What it is |
| --- | --- |
| `block.raw` | block 170 of the main chain, 490 bytes: the first payment between two people |
| `block-0.raw`, `block-1.raw`, `block-2.raw` | the three first blocks of the main chain |
| `blocks/` | a directory as a node writes it, with four blocks of the main chain: 0, 1, 2 and 170. They are out of order, in two files masked by the key of `xor.dat`, and the second file ends with the zeros of a node that is still writing it. The two `rev` files hold the coins that these blocks spent |
| `utxo.dat` | the coins after block 114 of a private test chain (regtest), as a node wrote them with `dumptxoutset` |
| `chain-blocks.dat` | the blocks 1 to 230 of another one, each behind its size on four bytes |
| `chain-undo.dat` | the undo record that the node wrote for each of these blocks, in the same form |
| `chain-hints.dat` | the hints file of that chain, which the page "Make a hints file" makes again |
