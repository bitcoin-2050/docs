/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

/* Other data, other keys and cut keys: none of them matches the commitment. */
#define main page_main
#include <p521_schnorr_commitments_1.c>
#undef main
#include "check.h"

static const unsigned char DATA[] = "the terms";

int main(void) {
    CHECK(page_main() == EXIT_SUCCESS);

    unsigned char secret[P521_SCHNORR_SECRET_KEY_BYTES] = {0};
    p521_schnorr_secret_key internal_secret;
    p521_schnorr_public_key committed;
    unsigned char key[P521_SCHNORR_PUBLIC_KEY_BYTES];
    unsigned char internal_key[P521_SCHNORR_PUBLIC_KEY_BYTES];
    secret[P521_SCHNORR_SECRET_KEY_BYTES - 1] = 5;
    CHECK(p521_schnorr_secret_key_parse(&internal_secret, secret, sizeof(secret), NULL) ==
          P521_SCHNORR_OK);
    const p521_schnorr_public_key *internal = p521_schnorr_secret_key_public_key(&internal_secret);
    CHECK(p521_schnorr_public_key_commit(&committed, internal, DATA, sizeof(DATA), NULL) ==
          P521_SCHNORR_OK);
    p521_schnorr_public_key_serialize(&committed, key);
    p521_schnorr_public_key_serialize(internal, internal_key);
    CHECK(commits_to(key, sizeof(key), internal_key, sizeof(internal_key), DATA, sizeof(DATA)));

    CHECK(!commits_to(key, sizeof(key), internal_key, sizeof(internal_key), DATA, sizeof(DATA) - 1));
    CHECK(!commits_to(key, sizeof(key), internal_key, sizeof(internal_key), NULL, 0));
    CHECK(!commits_to(internal_key, sizeof(internal_key), key, sizeof(key), DATA, sizeof(DATA)));
    for (size_t bit = 0; bit < 8 * sizeof(key); bit++) {
        const unsigned char mask = (unsigned char)(1u << (bit % 8));
        key[bit / 8] ^= mask;
        CHECK(!commits_to(key, sizeof(key), internal_key, sizeof(internal_key), DATA, sizeof(DATA)));
        key[bit / 8] ^= mask;
        internal_key[bit / 8] ^= mask;
        CHECK(!commits_to(key, sizeof(key), internal_key, sizeof(internal_key), DATA, sizeof(DATA)));
        internal_key[bit / 8] ^= mask;
    }
    for (size_t length = 0; length < sizeof(key); length++) {
        unsigned char *cut = exact_copy(key, length);
        CHECK(!commits_to(cut, length, internal_key, sizeof(internal_key), DATA, sizeof(DATA)));
        CHECK(!commits_to(key, sizeof(key), cut, length, DATA, sizeof(DATA)));
        free(cut);
    }
    return EXIT_SUCCESS;
}
