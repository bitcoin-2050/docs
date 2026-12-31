<!-- title: SHRINCS key safety in Rust: state rollback, faults, zeroing -->
<!-- description: How a SHRINCS key can be lost in a Rust program: a state restored from a backup, faults in the processor, copies in memory, stack size, what the crate wipes. -->
# Keep the key and its state safe

From the most dangerous.

## The counter goes back

Then a leaf signs twice, and anyone can forge. A backup put back does it, a virtual machine started again from an earlier moment, a key copied to a second machine, two programs without a lock, or somebody who writes an old state in your file.

Do not put the state in a backup. If you lose it, or doubt it, never make another one for the same key: sign [without a state](sign.md) from then on.

## The computation goes wrong

It can happen by accident, or because somebody disturbs the processor.

- **With a state**, the crate verifies each signature before it gives it, with your message and the public key, and gives nothing if it is wrong. The leaf is spent all the same.
- **Without a state**, it computes the signature twice, and answers `SignError::ComputationFault` if the two differ. One fault can be enough to forge, and a signature made with it still verifies. An attacker would have to make the same fault twice.

## The key has changed

The signer gives a signature that is good for the public key that the key holds, or none: it answers `SignError::InconsistentSecretKey`, with a state or without.

Check the key all the same when you read it back or receive it, with `is_consistent_with` and the structure of your keys: another one is refused at once, where its check could take hours. A key with one wrong byte could hold another public key than the one that you gave out. It would also look like another key, get a new state, and sign again with the leaves that the true one has used.

The check sees any change but one: in the sixteen bytes that signatures draw their randomness from. The public key and the leaves used are then the same, and the signatures are good. `StateRecord::new` and `Signer::new` make the same check by themselves.

## Copies of the secret

- The two secret seeds of a `SecretKey` are on the heap, and wiped when it is dropped. Moving a key copies a pointer, and never the seeds.
- The crate overwrites the registers of the processor, and the 176 KiB of stack that its work can use. **Give 256 KiB of stack to a thread that signs**: a thread of Rust has 2 MiB unless told otherwise.
- `SecretKey::write_to` writes the key straight where you will keep it, and leaves no other copy. `SecretKey::to_bytes` gives it back by value, which may copy it once more on your stack.
- Your bytes are yours to overwrite, with `wipe`: the seed, the key that you read, the key that you wrote.
- No library reaches the memory that the system writes to swap, or a crash dump.

A wipe in Rust is the best effort of the compiler, not a guarantee of the language. A test searches the stack and the registers for the secret after each call, at six levels of optimisation, on ARM and on x86-64.

## Time

Signing is written so that its time does not depend on the secret. A trial looks for a difference between two kinds of secret, on 100,000 measurements of each function: it finds none in the signer, and finds the one put there on purpose. The [README of the crate](https://github.com/bitcoin-2050/shrincs-rs) gives its command. It is an indication, for your processor and your compiler, and not a proof.

## Report a fault

Two signatures with the same leaf when these pages were followed, a bad signature that is accepted, a secret that can be read from the time, the memory or the output: do not open an issue. Use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/shrincs-rs).
