<!-- title: Commit to data inside a P-521 public key in C (tweak) -->
<!-- description: Make a P-521 key that commits to a contract or a Merkle root in C, check the commitment, and sign for it: the idea of Taproot, in a format of our own. -->
# Put data in a key

A key can hold a promise: the terms of a contract, the root of a tree of conditions. From outside it is a key like any other. Whoever knows the key it was made from, and the data, can check it. This is the idea of Taproot ([BIP341](https://github.com/bitcoin/bips/blob/master/bip-0341.mediawiki)).

**Not checked here:** the internal key. A commitment shows that the data was put in this key, not that its owner is the one you think.

```c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <p521_schnorr.h>
#include <p521_schnorr_tweak.h>

/* Whether `key` was made from `internal_key` and this data. The keys may come from anybody. */
static int commits_to(const unsigned char *key, size_t key_length,
                      const unsigned char *internal_key, size_t internal_key_length,
                      const unsigned char *data, size_t data_length) {
    p521_schnorr_public_key committed;
    p521_schnorr_public_key internal;
    if (p521_schnorr_public_key_parse(&committed, key, key_length, NULL) != P521_SCHNORR_OK ||
        p521_schnorr_public_key_parse(&internal, internal_key, internal_key_length, NULL) !=
            P521_SCHNORR_OK) {
        return 0;
    }
    return p521_schnorr_commitment_verify(&committed, &internal, data, data_length, NULL) ==
           P521_SCHNORR_OK;
}

int main(void) {
    static const unsigned char terms[] = "Alice pays Bob on Monday";
    /* A key that anyone can guess: only for an example. */
    unsigned char secret[P521_SCHNORR_SECRET_KEY_BYTES] = {0};
    secret[P521_SCHNORR_SECRET_KEY_BYTES - 1] = 1;
    p521_schnorr_secret_key internal_secret;
    if (p521_schnorr_secret_key_parse(&internal_secret, secret, sizeof(secret), NULL) !=
        P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }
    const p521_schnorr_public_key *internal = p521_schnorr_secret_key_public_key(&internal_secret);

    /* Anyone can make the key that holds the terms. */
    p521_schnorr_public_key committed;
    if (p521_schnorr_public_key_commit(&committed, internal, terms, sizeof(terms), NULL) !=
        P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }
    unsigned char key[P521_SCHNORR_PUBLIC_KEY_BYTES];
    unsigned char internal_key[P521_SCHNORR_PUBLIC_KEY_BYTES];
    p521_schnorr_public_key_serialize(&committed, key);
    p521_schnorr_public_key_serialize(internal, internal_key);
    if (!commits_to(key, sizeof(key), internal_key, sizeof(internal_key), terms, sizeof(terms))) {
        return EXIT_FAILURE;
    }

    /* Only the owner of the internal key can sign for it. */
    p521_schnorr_secret_key committed_secret;
    if (p521_schnorr_secret_key_commit(&committed_secret, &internal_secret, terms, sizeof(terms),
                                       NULL) != P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }
    p521_schnorr_public_key_serialize(p521_schnorr_secret_key_public_key(&committed_secret),
                                      internal_key);
    int is_the_same_key = memcmp(key, internal_key, sizeof(key)) == 0;
    p521_schnorr_secret_key_clear(&committed_secret);
    p521_schnorr_secret_key_clear(&internal_secret);
    printf("the owner %s sign for it\n", is_the_same_key ? "can" : "cannot");
    return is_the_same_key ? EXIT_SUCCESS : EXIT_FAILURE;
}
```

Compile it with `-DP521_SCHNORR_MODULE_TWEAK`: this part is a [module](build.md).

**This format is ours.** No public text defines a commitment inside a P-521 key, so only this library and its version [in Rust](../p521-schnorr-rs/commitments.md) know this one. It has a name of its own in every hash, and cannot be mistaken for anything else.

- Nobody can find other data for the same key, not even its owner.
- **The data is not hidden.** If there is little to guess, anybody can try it all. Add 32 random bytes to it if it must stay secret.
- Whoever knows the data, the internal key, and the secret of the committed key, knows the secret of the internal key.
- If there are many pieces of data, commit to the root of a tree: the library hashes what you give as a whole.

`p521_schnorr_public_key_add_raw_tweak` adds a number of yours to a key, for protocols that make their own numbers. **It commits to nothing**: showing the number proves nothing.
