<!-- title: Derive P-521 keys from one seed in C, like BIP 32 -->
<!-- description: Make a tree of P-521 keys from one seed in C: hardened accounts, and addresses that a server finds with a public key only, and what must never be given away. -->
# Make a tree of keys

One seed to save, and as many keys as you need. A server that only watches can find the public ones by itself, as with [BIP32](https://github.com/bitcoin/bips/blob/master/bip-0032.mediawiki):

**Not checked here:** where the seed comes from. It must be 32 to 64 random bytes of the system: whoever can guess it has all the keys.

```c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <p521_schnorr.h>
#include <p521_schnorr_derivation.h>

/* The secret side: the key of the address `number` of the account 0. */
static p521_schnorr_status secret_of_address(p521_schnorr_extended_secret_key *address,
                                             const unsigned char *seed, size_t seed_length,
                                             uint32_t number) {
    const uint32_t path[3] = {P521_SCHNORR_HARDENED + 0, 0, number};
    p521_schnorr_status status =
        p521_schnorr_extended_secret_key_from_seed(address, seed, seed_length, NULL);
    if (status == P521_SCHNORR_OK) {
        status = p521_schnorr_extended_secret_key_derive(address, address, path, 3, NULL);
    }
    return status;
}

/* What the server gets: 146 bytes that give every public key of the account 0, and no secret. */
static p521_schnorr_status account_for_the_server(
    unsigned char account[P521_SCHNORR_EXTENDED_KEY_BYTES], const unsigned char *seed,
    size_t seed_length) {
    const uint32_t path[1] = {P521_SCHNORR_HARDENED + 0};
    p521_schnorr_extended_secret_key secret_side;
    p521_schnorr_extended_public_key public_side;
    p521_schnorr_status status =
        p521_schnorr_extended_secret_key_from_seed(&secret_side, seed, seed_length, NULL);
    if (status == P521_SCHNORR_OK) {
        status = p521_schnorr_extended_secret_key_derive(&secret_side, &secret_side, path, 1, NULL);
    }
    if (status == P521_SCHNORR_OK) {
        status = p521_schnorr_extended_public_key_of(&public_side, &secret_side, NULL);
    }
    p521_schnorr_extended_secret_key_clear(&secret_side);
    if (status == P521_SCHNORR_OK) {
        status = p521_schnorr_extended_public_key_serialize(&public_side, account, NULL);
    }
    return status;
}

/* The server: the public key of the address `number`. */
static p521_schnorr_status key_of_address(unsigned char key[P521_SCHNORR_PUBLIC_KEY_BYTES],
                                          const unsigned char *account, size_t account_length,
                                          uint32_t number) {
    const uint32_t path[2] = {0, number};
    p521_schnorr_extended_public_key address;
    p521_schnorr_status status =
        p521_schnorr_extended_public_key_parse(&address, account, account_length, NULL);
    if (status == P521_SCHNORR_OK) {
        status = p521_schnorr_extended_public_key_derive(&address, &address, path, 2, NULL);
    }
    if (status == P521_SCHNORR_OK) {
        p521_schnorr_public_key_serialize(p521_schnorr_extended_public_key_public_key(&address),
                                          key);
    }
    return status;
}

int main(void) {
    /* A seed that anyone can guess: only for an example. */
    unsigned char seed[64];
    memset(seed, 7, sizeof(seed));

    unsigned char account[P521_SCHNORR_EXTENDED_KEY_BYTES];
    unsigned char watched[P521_SCHNORR_PUBLIC_KEY_BYTES];
    unsigned char owned[P521_SCHNORR_PUBLIC_KEY_BYTES];
    p521_schnorr_extended_secret_key address;
    if (account_for_the_server(account, seed, sizeof(seed)) != P521_SCHNORR_OK ||
        key_of_address(watched, account, sizeof(account), 42) != P521_SCHNORR_OK ||
        secret_of_address(&address, seed, sizeof(seed), 42) != P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }
    const p521_schnorr_secret_key *secret_key = p521_schnorr_extended_secret_key_secret_key(&address);
    p521_schnorr_public_key_serialize(p521_schnorr_secret_key_public_key(secret_key), owned);
    p521_schnorr_extended_secret_key_clear(&address);
    if (memcmp(watched, owned, sizeof(owned)) != 0) {
        return EXIT_FAILURE;
    }
    printf("the server found the key of the address 42 without a secret\n");
    return EXIT_SUCCESS;
}
```

Compile it with `-DP521_SCHNORR_MODULE_DERIVATION`: this part is a [module](build.md).

## What must never be given away

**Whoever has an extended public key, and the secret key of one of its normal children, computes the secret key of the parent**, and then every other child. It is so in BIP32 too. So:

- give an extended public key only to those who may see all its addresses;
- never give the secret key of a single address to anybody;
- harden the levels between what you give and what you keep, as the account here. An index from `P521_SCHNORR_HARDENED` on is hardened: only the secret side has it.

The 146 bytes of a secret extended key are as secret as the seed.

A key that lost a bit in memory makes no child, and is not written: the answer is `P521_SCHNORR_COMPUTATION_FAULT`. The child would be a good key, on which you could be paid, and that the seed never gives again.

The format is that of the draft, which calls it provisional: do not count on finding your keys again with another version. Keep the number of the draft, `P521_SCHNORR_DRAFT`, with the seed.
