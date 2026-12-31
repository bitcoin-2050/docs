<!-- title: Inside the P-521 Schnorr crate: code, draft and comparisons -->
<!-- description: How the crate bitcoin2050-p521-schnorr is built and tested: compared with OpenSSL, with a second version in Python and with the C library of the same author. -->
# How it works

The signatures, the hashes and the draft are those of the version in C: see its page [How it works](../p521-schnorr/how-it-works.md). Two drafts never accept each other's signatures; `DRAFT` says which one your version follows.

## The code

The arithmetic is written in the crate, for this curve only. A number of 521 bits is kept in nine words of 58 bits, with some room, so that several additions fit before a carry.

Two kinds of code live side by side. What touches the secret key takes the same steps whatever the key: no branch and no index depends on it. What verifies takes shorter ways, because all that it reads is public.

The feature `hazmat` opens the arithmetic to the tests. It is not for programs, and changes without notice.

## How it is tested

- The field, the points, the keys, the signatures and the verdicts are compared with OpenSSL on numbers drawn at random, in every run of the tests.
- A second version, in Python, written from the text of the draft, gives the same bytes.
- The version in C, by the same author, answers the same to millions of requests drawn at random.
- The signatures published with the draft are accepted.
- Fuzzing programs compare its verdicts with those of OpenSSL. They have run for a short time only.
- The verification of a signature has a [proof](proofs.md) checked by a machine, down to the arithmetic.

All of this was done by the project itself, on 64-bit ARM processors, and the tests on x86-64 too.
