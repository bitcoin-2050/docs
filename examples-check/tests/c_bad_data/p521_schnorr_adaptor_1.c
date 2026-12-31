/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

/* A pre-signature with each bit changed, cut, or made for another message, key or secret. */
#define main page_main
#include <p521_schnorr_adaptor_1.c>
#undef main
#include "check.h"

static const unsigned char MESSAGE[] = "the first payment";
static const unsigned char AUXILIARY[P521_SCHNORR_AUXILIARY_BYTES] = {7};

/* Whether anything comes out of `presignature`. After a refusal, nothing is left to publish. */
static int completes(const p521_schnorr_public_key *signer, size_t message_length,
                     const p521_schnorr_secret_key *secret, const unsigned char *presignature,
                     size_t presignature_length) {
    static const unsigned char zeroes[P521_SCHNORR_SIGNATURE_BYTES];
    unsigned char signature[P521_SCHNORR_SIGNATURE_BYTES];
    int is_complete = complete(signature, signer, MESSAGE, message_length, secret, presignature,
                               presignature_length);
    CHECK((memcmp(signature, zeroes, sizeof(zeroes)) == 0) == !is_complete);
    return is_complete;
}

int main(void) {
    CHECK(page_main() == EXIT_SUCCESS);

    p521_schnorr_secret_key signer;
    p521_schnorr_secret_key secret;
    p521_schnorr_secret_key other;
    CHECK(example_key(&signer, 1) && example_key(&secret, 2) && example_key(&other, 3));
    const p521_schnorr_public_key *key = p521_schnorr_secret_key_public_key(&signer);
    const p521_schnorr_public_key *point = p521_schnorr_secret_key_public_key(&secret);
    unsigned char good[P521_SCHNORR_PRESIGNATURE_BYTES];
    CHECK(p521_schnorr_adaptor_presign(&signer, MESSAGE, sizeof(MESSAGE), point, AUXILIARY, good,
                                       NULL) == P521_SCHNORR_OK);
    CHECK(completes(key, sizeof(MESSAGE), &secret, good, sizeof(good)));

    CHECK(!completes(key, sizeof(MESSAGE) - 1, &secret, good, sizeof(good)));
    CHECK(!completes(key, sizeof(MESSAGE), &other, good, sizeof(good)));
    CHECK(!completes(point, sizeof(MESSAGE), &secret, good, sizeof(good)));
    for (size_t bit = 0; bit < 8 * sizeof(good); bit++) {
        const unsigned char mask = (unsigned char)(1u << (bit % 8));
        good[bit / 8] ^= mask;
        CHECK(!completes(key, sizeof(MESSAGE), &secret, good, sizeof(good)));
        good[bit / 8] ^= mask;
    }
    for (size_t length = 0; length < sizeof(good); length++) {
        unsigned char *cut = exact_copy(good, length);
        CHECK(!completes(key, sizeof(MESSAGE), &secret, cut, length));
        free(cut);
    }

    /* The signature of another message does not give the secret. */
    p521_schnorr_secret_key learned;
    unsigned char ordinary[P521_SCHNORR_SIGNATURE_BYTES];
    CHECK(p521_schnorr_sign(&signer, MESSAGE, 3, AUXILIARY, ordinary, NULL) == P521_SCHNORR_OK);
    CHECK(p521_schnorr_adaptor_extract(&learned, point, good, sizeof(good), ordinary,
                                       sizeof(ordinary),
                                       NULL) == P521_SCHNORR_PRESIGNATURE_OF_ANOTHER_SIGNATURE);
    return EXIT_SUCCESS;
}
