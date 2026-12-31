/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

/* Seeds of a wrong length, an account that is cut or changed, a hardened address on the public side. */
#define main page_main
#include <p521_schnorr_key_tree_1.c>
#undef main
#include "check.h"

/* The first byte of the key in an extended key: what comes before is the format and the place. */
#define KEY_START 80

int main(void) {
    CHECK(page_main() == EXIT_SUCCESS);

    unsigned char seed[65];
    unsigned char account[P521_SCHNORR_EXTENDED_KEY_BYTES];
    unsigned char key[P521_SCHNORR_PUBLIC_KEY_BYTES];
    unsigned char other[P521_SCHNORR_PUBLIC_KEY_BYTES];
    p521_schnorr_extended_secret_key address;
    memset(seed, 9, sizeof(seed));
    const size_t bad_lengths[4] = {0, 1, 31, 65};
    for (size_t which = 0; which < 4; which++) {
        CHECK(account_for_the_server(account, seed, bad_lengths[which]) ==
              P521_SCHNORR_SEED_WRONG_LENGTH);
        CHECK(secret_of_address(&address, seed, bad_lengths[which], 0) ==
              P521_SCHNORR_SEED_WRONG_LENGTH);
    }
    CHECK(account_for_the_server(account, seed, 32) == P521_SCHNORR_OK);
    CHECK(key_of_address(key, account, sizeof(account), 0) == P521_SCHNORR_OK);

    /* Two addresses are two keys. */
    CHECK(key_of_address(other, account, sizeof(account), 1) == P521_SCHNORR_OK);
    CHECK(memcmp(key, other, sizeof(key)) != 0);
    CHECK(key_of_address(other, account, sizeof(account), P521_SCHNORR_HARDENED) ==
          P521_SCHNORR_HARDENED_FROM_A_PUBLIC_KEY);

    for (size_t length = 0; length < sizeof(account); length++) {
        unsigned char *cut = exact_copy(account, length);
        CHECK(key_of_address(other, cut, length, 0) == P521_SCHNORR_EXTENDED_KEY_WRONG_LENGTH);
        free(cut);
    }
    /* The format says what it is; a changed key is another key, or none. */
    for (size_t place = 0; place < 7; place++) {
        account[place] ^= 1;
        CHECK(key_of_address(other, account, sizeof(account), 0) != P521_SCHNORR_OK);
        account[place] ^= 1;
    }
    account[KEY_START + 40] ^= 1;
    if (key_of_address(other, account, sizeof(account), 0) == P521_SCHNORR_OK) {
        CHECK(memcmp(key, other, sizeof(key)) != 0);
    }
    return EXIT_SUCCESS;
}
