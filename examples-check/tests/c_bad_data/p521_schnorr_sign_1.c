/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

/* A signature and a key with each bit changed, cut at each length, and a signer without a key. */
#define main page_main
#include <p521_schnorr_sign_1.c>
#undef main
#include "check.h"

static const unsigned char MESSAGE[] = "pay 5 coins to Bob";

typedef struct signed_message {
    unsigned char key[P521_SCHNORR_PUBLIC_KEY_BYTES];
    unsigned char signature[P521_SCHNORR_SIGNATURE_BYTES];
} signed_message;

static int is_accepted(const signed_message *received) {
    return is_signed_by(received->key, sizeof(received->key), MESSAGE, sizeof(MESSAGE),
                        received->signature, sizeof(received->signature));
}

static void refuses_every_changed_bit(const signed_message *good) {
    for (size_t bit = 0; bit < 8 * sizeof(good->signature); bit++) {
        signed_message changed = *good;
        changed.signature[bit / 8] ^= (unsigned char)(1u << (bit % 8));
        CHECK(!is_accepted(&changed));
    }
    for (size_t bit = 0; bit < 8 * sizeof(good->key); bit++) {
        signed_message changed = *good;
        changed.key[bit / 8] ^= (unsigned char)(1u << (bit % 8));
        CHECK(!is_accepted(&changed));
    }
}

static void refuses_every_other_length(const signed_message *good) {
    for (size_t length = 0; length < sizeof(good->signature); length++) {
        unsigned char *cut = exact_copy(good->signature, length);
        CHECK(!is_signed_by(good->key, sizeof(good->key), MESSAGE, sizeof(MESSAGE), cut, length));
        free(cut);
    }
    for (size_t length = 0; length < sizeof(good->key); length++) {
        unsigned char *cut = exact_copy(good->key, length);
        CHECK(!is_signed_by(cut, length, MESSAGE, sizeof(MESSAGE), good->signature,
                            sizeof(good->signature)));
        free(cut);
    }
}

int main(void) {
    CHECK(page_main() == EXIT_SUCCESS);

    p521_schnorr_secret_key secret_key;
    signed_message good;
    CHECK(make_key(&secret_key));
    p521_schnorr_public_key_serialize(p521_schnorr_secret_key_public_key(&secret_key), good.key);
    CHECK(sign(&secret_key, MESSAGE, sizeof(MESSAGE), good.signature));
    CHECK(is_accepted(&good));
    refuses_every_changed_bit(&good);
    refuses_every_other_length(&good);
    CHECK(!is_signed_by(good.key, sizeof(good.key), MESSAGE, sizeof(MESSAGE) - 1, good.signature,
                        sizeof(good.signature)));

    /* A message of no byte is a message. */
    CHECK(sign(&secret_key, NULL, 0, good.signature));
    CHECK(is_signed_by(good.key, sizeof(good.key), NULL, 0, good.signature, sizeof(good.signature)));

    /* A key that was cleared signs nothing, and leaves zeroes. */
    static const unsigned char zeroes[P521_SCHNORR_SIGNATURE_BYTES];
    p521_schnorr_secret_key_clear(&secret_key);
    CHECK(!sign(&secret_key, MESSAGE, sizeof(MESSAGE), good.signature));
    CHECK(memcmp(good.signature, zeroes, sizeof(zeroes)) == 0);
    CHECK(!is_accepted(&good));
    return EXIT_SUCCESS;
}
