/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

/* A batch with one bad signature at each place, an empty one, and one whose random bytes fail. */
#define main page_main
#include <p521_schnorr_many_1.c>
#undef main
#include "check.h"

static int gives_nothing(void *context, unsigned char weight[P521_SCHNORR_WEIGHT_BYTES]) {
    (void)context;
    (void)weight;
    return 0;
}

int main(void) {
    CHECK(page_main() == EXIT_SUCCESS);

    static const unsigned char message[] = "one message for all";
    unsigned char secret[P521_SCHNORR_SECRET_KEY_BYTES] = {0};
    unsigned char auxiliary[P521_SCHNORR_AUXILIARY_BYTES] = {0};
    unsigned char good[P521_SCHNORR_SIGNATURE_BYTES];
    unsigned char bad[P521_SCHNORR_SIGNATURE_BYTES];
    p521_schnorr_secret_key secret_key;
    secret[P521_SCHNORR_SECRET_KEY_BYTES - 1] = 3;
    CHECK(p521_schnorr_secret_key_parse(&secret_key, secret, sizeof(secret), NULL) ==
          P521_SCHNORR_OK);
    CHECK(p521_schnorr_sign(&secret_key, message, sizeof(message), auxiliary, good, NULL) ==
          P521_SCHNORR_OK);
    memcpy(bad, good, sizeof(bad));
    bad[P521_SCHNORR_SIGNATURE_BYTES - 1] ^= 1;

    static p521_schnorr_batch_item items[COUNT];
    for (size_t place = 0; place < COUNT; place++) {
        items[place].public_key = p521_schnorr_secret_key_public_key(&secret_key);
        items[place].message = message;
        items[place].message_length_bytes = sizeof(message);
        items[place].signature = good;
        items[place].signature_length_bytes = sizeof(good);
    }
    size_t bad_index;
    CHECK(are_all_good(items, COUNT, &bad_index));

    /* Small and large batches do not take the same way. */
    const size_t counts[2] = {10, COUNT};
    for (size_t which = 0; which < 2; which++) {
        for (size_t place = 0; place < counts[which]; place += 9) {
            items[place].signature = bad;
            CHECK(!are_all_good(items, counts[which], &bad_index) && bad_index == place);
            items[place].signature = good;
            items[place].signature_length_bytes = 0;
            CHECK(!are_all_good(items, counts[which], &bad_index) && bad_index == place);
            items[place].signature_length_bytes = sizeof(good);
        }
    }

    /* Nothing was verified: nothing is good. */
    CHECK(!are_all_good(items, 0, &bad_index) && bad_index == 0);
    size_t scratch_length = p521_schnorr_batch_scratch_bytes(COUNT);
    void *scratch = malloc(scratch_length);
    CHECK(scratch != NULL);
    CHECK(p521_schnorr_verify_batch(items, COUNT, gives_nothing, NULL, scratch, scratch_length,
                                    NULL) == P521_SCHNORR_BATCH_WEIGHT_SOURCE_FAILED);
    free(scratch);
    return EXIT_SUCCESS;
}
