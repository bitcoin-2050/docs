<!-- title: How a Bitcoin script verifier works: bitcoin2050-script -->
<!-- description: How bitcoin2050-script judges an input: a direct way for the usual forms, an interpreter for the rest, shared hashes, and how the crate is tested. -->
# How it works

## Two ways to one verdict

Nearly every input of the chain has one of a few forms, and its verdict depends on a few hashes and signatures. `verify_input` makes those checks directly, without running a script:

- P2PK, P2PKH, P2WPKH, and P2WPKH inside P2SH;
- multisig, alone, in P2SH, in P2WSH, and in P2WSH inside P2SH;
- the key path of taproot;
- its script path, for five usual leaves: one key, several keys that all sign, a threshold of keys, one key and an envelope of data that never runs, one key and data that stays on the stack;
- pay-to-anchor, which needs no signature.

Everything else is run by the interpreter. So is an input that looks like one of these forms but leaves its usual shape in any way, or whose block does not enforce the rule that gives the form its meaning.

The verdict and the error are the same either way. The tests ask both ways for every input, and they must agree.

## The order of a full run

1. The scriptSig runs.
2. The script of the output runs on the stack that is left. It must end with true.
3. If the output is a witness program, the scriptSig must be empty, and the witness is judged.
4. If the output is P2SH, the scriptSig must only push data. The last push is the redeem script: it runs in its turn, and may itself be a witness program.
5. The last rules look at what is left on the stack, and at a witness that nothing asked for.

The two first scripts share a stack but are never put together as one script. That was a bug of the first versions of Bitcoin (CVE-2010-5141).

## The limits

| Limit | Value | In tapscript |
| --- | ---: | --- |
| Size of a script | 10,000 bytes | none |
| Size of an element pushed | 520 bytes | the same |
| Elements on both stacks | 1,000 | the same |
| Operations counted | 201 | none, but signatures have a budget |
| Keys of a multisig | 20 | the operation does not exist |

## What is hashed once

- **For a transaction**: the hashes of its inputs, its outputs and the coins it spends, that BIP143 and BIP341 share between the inputs. `TransactionDigests` makes them at first use. Without that, the work would grow with the square of the number of inputs.
- **For an input**: the message of an old signature covers the whole transaction. A script with a hundred signatures would hash it a hundred times. The state of the hash just before its last four bytes is kept, one for each of the six ways to choose what is signed. It serves for this input alone: the next old input hashes the transaction again.

`SignatureHash::compressions` and `VerificationWork` count the blocks of SHA-256 that were hashed. The count is the same on every machine: use it to compare two transactions, or to set a limit.

## The curve

ECDSA, BIP340 signatures and the taproot tweak are checked by libsecp256k1, in C. The rest is in Rust, with no `unsafe` code. An ECDSA signature is read as the network has always read it, not as strictly as libsecp256k1 does by default: the chain holds signatures with a high S, and others in loose DER, which are valid in the blocks of their time.

## How it is checked

- The test vectors that nodes check their scripts against, with the exact error where the vector names one: 1,237 scripts, 500 signature hashes, 205 transactions, and 2,244 spends that are mostly taproot. Nine more transactions break a rule that is not about scripts, and are not judged here. Then the vectors of BIP143, BIP340 and BIP341.
- The same verdict as the C++ library that nodes run, on drawn spends and hostile scripts, under the rules of every block of mainnet. Do it again: `cargo test --manifest-path comparison/Cargo.toml`.
- A fuzz target that takes any input under any rules, and asks four things: the judge never stops, it gives the same verdict twice, removing a rule never makes a valid input invalid, and both ways agree.
