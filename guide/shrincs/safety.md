<!-- title: What can go wrong with a stateful signature key, and how to act -->
<!-- description: The dangers of a SHRINCS key in C, from the worst: a counter that goes back, two signers, faults in the processor, a changed key, copies of the secret, time. -->
# Keep the key and its state safe

From the most dangerous.

## The counter goes back

Then a leaf signs twice, and anyone can forge. It takes one of these:

- a backup of the state put back;
- a disk image, or a virtual machine, started again from an earlier moment;
- the key and its state copied to a second machine;
- two programs that sign at the same time without a lock;
- a signature given before the state was stored;
- somebody who writes an old state in your file.

Do not put the state in a backup. If you lose it, or doubt it, never make another one for the same key: sign [without a state](sign.md) from then on.

## The computation goes wrong

It can happen by accident, or because somebody disturbs the processor.

- **With a state**, the library verifies each signature before it gives it, with your message and the public key, and gives nothing if it is wrong. The leaf is spent all the same.
- **Without a state**, it computes the signature twice, and answers `SHRINCS_COMPUTATION_FAULT` if the two differ. One fault can be enough to forge, and a signature made with it still verifies. An attacker would have to make the same fault twice.

## The key has changed

The signer gives a signature that is good for the public key that the key holds, or none: it answers `SHRINCS_INCONSISTENT_SECRET_KEY`, with a state or without.

Check the key all the same when you read it back or receive it, with `shrincs_secret_key_is_consistent_with` and the structure of your keys: another one is refused at once, where its check could take hours. A key with one wrong byte could hold another public key than the one that you gave out. It would also look like another key, get a new state, and sign again with the leaves that the true one has used.

The check sees any change but one: in the sixteen bytes that signatures draw their randomness from. The public key and the leaves used are then the same, and the signatures are good. `shrincs_state_record_create` and `shrincs_keep_trees` make the same check by themselves.

## The seed can be guessed

Take the 48 bytes from the system, never from `rand()` nor from a clock. The BIP also allows a seed derived from another secret, by a function made for that.

## Copies of the secret

- The library erases its own copies, and overwrites the stack that it used, 46 KiB with a margin. Built by GCC or Clang for x86-64 or 64-bit ARM, it zeroes the registers of the processor too; built by the compiler of Microsoft, it leaves them as they are. A test searches the stack and the registers for the secret after each call.
- The 82 bytes of the key are in a buffer of yours: erase it with `shrincs_wipe`.
- No library reaches the memory that the system writes to swap, or a crash dump.
- Encrypt the key on the disk.

## Time

Signing is written so that its time does not depend on the secret. It was measured, 100,000 times for each function, on a 64-bit ARM processor and on an x86-64 one, and no difference was found. This is not a proof: `benchmarks/constant_time` measures it on your machine.

## Report a fault

Two signatures with the same leaf when this page was followed, a bad signature that is accepted, a secret that can be read from the time, the memory or the output: do not open an issue. Use **Security → Report a vulnerability** on the [repository](https://github.com/bitcoin-2050/shrincs).
