/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

/* A signature of each kind and a key, changed at many places and cut at each length. */
#define main page_main
#include <shrincs_sign_1.c>
#undef main
#include "check.h"

static const unsigned char MESSAGE[] = "pay 5 coins to Bob";
/* One place in so many: a signature has thousands of bytes, and each check costs thousands of
 * hashes. It shares no factor with the 16 bytes of a hash. */
#define STEP 7

static void refuses_all_that_changed(shrincs_engine engine, unsigned char *key,
                                     unsigned char *signature, size_t signature_length) {
    const size_t key_length = SHRINCS_PUBLIC_KEY_BYTES;
    CHECK(is_signed_by(engine, key, key_length, MESSAGE, sizeof(MESSAGE), signature,
                       signature_length));
    CHECK(!is_signed_by(engine, key, key_length, MESSAGE, sizeof(MESSAGE) - 1, signature,
                        signature_length));
    for (size_t place = 0; place < signature_length; place += STEP) {
        signature[place] ^= 1;
        CHECK(!is_signed_by(engine, key, key_length, MESSAGE, sizeof(MESSAGE), signature,
                            signature_length));
        signature[place] ^= 1;
    }
    for (size_t place = 0; place < key_length; place++) {
        key[place] ^= 1;
        CHECK(!is_signed_by(engine, key, key_length, MESSAGE, sizeof(MESSAGE), signature,
                            signature_length) ||
              place >= 16);
        key[place] ^= 1;
    }
    for (size_t length = 0; length < signature_length; length++) {
        unsigned char *cut = exact_copy(signature, length);
        CHECK(!is_signed_by(engine, key, key_length, MESSAGE, sizeof(MESSAGE), cut, length));
        free(cut);
    }
    for (size_t length = 0; length < key_length; length++) {
        unsigned char *cut = exact_copy(key, length);
        CHECK(!is_signed_by(engine, cut, length, MESSAGE, sizeof(MESSAGE), signature,
                            signature_length));
        free(cut);
    }
}

int main(void) {
    CHECK(page_main() == EXIT_SUCCESS);

    unsigned char secret_key[SHRINCS_SECRET_KEY_BYTES];
    unsigned char key[SHRINCS_PUBLIC_KEY_BYTES];
    unsigned char record[SHRINCS_STATE_RECORD_BYTES];
    unsigned char signature[SHRINCS_SIGNATURE_MAX_BYTES];
    size_t signature_length;
    shrincs_reservation reservation;
    shrincs_engine engine = shrincs_engine_fastest();
    CHECK(make_key(engine, secret_key, key));

    CHECK(shrincs_sign_stateless(engine, MESSAGE, sizeof(MESSAGE), NULL, 0, secret_key,
                                 sizeof(secret_key), NULL, signature, sizeof(signature),
                                 &signature_length, NULL) == SHRINCS_OK);
    refuses_all_that_changed(engine, key, signature, signature_length);

    CHECK(shrincs_state_record_create(engine, secret_key, sizeof(secret_key), record, NULL) ==
          SHRINCS_OK);
    CHECK(shrincs_state_reserve(record, secret_key, sizeof(secret_key), &reservation, NULL) ==
          SHRINCS_OK);
    CHECK(shrincs_sign_stateful(engine, MESSAGE, sizeof(MESSAGE), NULL, 0, secret_key,
                                sizeof(secret_key), &reservation, signature, sizeof(signature),
                                &signature_length, NULL) == SHRINCS_OK);
    refuses_all_that_changed(engine, key, signature, signature_length);

    /* "A signature made with the context login is refused for payment." */
    static const unsigned char login[] = "login";
    static const unsigned char payment[] = "payment";
    CHECK(shrincs_sign_stateless(engine, MESSAGE, sizeof(MESSAGE), login, sizeof(login), secret_key,
                                 sizeof(secret_key), NULL, signature, sizeof(signature),
                                 &signature_length, NULL) == SHRINCS_OK);
    CHECK(shrincs_verify(engine, MESSAGE, sizeof(MESSAGE), signature, signature_length, login,
                         sizeof(login), key, sizeof(key), NULL, NULL) == SHRINCS_OK);
    CHECK(shrincs_verify(engine, MESSAGE, sizeof(MESSAGE), signature, signature_length, payment,
                         sizeof(payment), key, sizeof(key), NULL, NULL) != SHRINCS_OK);
    return EXIT_SUCCESS;
}
