/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

/* Two members of three whose messages are changed on the way, a dealer who gives a part that is not the
 * right one, and a nonce that is asked to sign twice. */
#define main page_main
#include <p521_schnorr_threshold_1.c>
#undef main
#include "check.h"

static const unsigned char MESSAGE[] = "two of us agree";

/* What the members of a test have, and what the signers sent. */
typedef struct meeting {
    p521_schnorr_secret_key dealer_keys[THRESHOLD];
    p521_schnorr_public_key commitment[THRESHOLD];
    p521_schnorr_frost_group group;
    p521_schnorr_frost_key_share key_shares[MEMBERS];
    p521_schnorr_frost_signer signers[THRESHOLD];
    unsigned char shares[THRESHOLD][P521_SCHNORR_FROST_SHARE_BYTES];
} meeting;

static p521_schnorr_status share_of(meeting *held, size_t place,
                                    p521_schnorr_frost_secret_nonce *nonce) {
    return make_share(held->shares[place], nonce, &held->key_shares[place], &held->group,
                      held->signers, MESSAGE, sizeof(MESSAGE));
}

static void hold(meeting *held) {
    p521_schnorr_frost_secret_nonce nonces[THRESHOLD];
    for (size_t place = 0; place < THRESHOLD; place++) {
        unsigned char secret[P521_SCHNORR_SECRET_KEY_BYTES] = {0};
        secret[P521_SCHNORR_SECRET_KEY_BYTES - 1] = (unsigned char)(place + 5);
        CHECK(p521_schnorr_secret_key_parse(&held->dealer_keys[place], secret, sizeof(secret),
                                            NULL) == P521_SCHNORR_OK);
        held->commitment[place] = *p521_schnorr_secret_key_public_key(&held->dealer_keys[place]);
    }
    CHECK(p521_schnorr_frost_group_from_commitment(&held->group, held->commitment, THRESHOLD,
                                                   NULL) == P521_SCHNORR_OK);
    for (uint16_t identifier = 1; identifier <= MEMBERS; identifier++) {
        CHECK(give_a_part(&held->key_shares[identifier - 1], held->dealer_keys, &held->group,
                          identifier) == P521_SCHNORR_OK);
    }
    for (size_t place = 0; place < THRESHOLD; place++) {
        CHECK(draw_nonce(&nonces[place], &held->signers[place], &held->key_shares[place]));
    }
    for (size_t place = 0; place < THRESHOLD; place++) {
        CHECK(share_of(held, place, &nonces[place]) == P521_SCHNORR_OK);
    }
}

static p521_schnorr_status join_held(const meeting *held) {
    static const unsigned char zeroes[P521_SCHNORR_SIGNATURE_BYTES];
    unsigned char signature[P521_SCHNORR_SIGNATURE_BYTES] = {0};
    p521_schnorr_status status = join(signature, &held->group, held->signers, held->shares[0],
                                      MESSAGE, sizeof(MESSAGE));
    CHECK((memcmp(signature, zeroes, sizeof(zeroes)) == 0) == (status != P521_SCHNORR_OK));
    return status;
}

static void a_changed_share_makes_no_signature(meeting *held) {
    for (size_t place = 0; place < P521_SCHNORR_FROST_SHARE_BYTES; place++) {
        held->shares[1][place] ^= 1;
        CHECK(join_held(held) != P521_SCHNORR_OK);
        held->shares[1][place] ^= 1;
    }
}

static void a_changed_nonce_makes_no_signature(meeting *held) {
    for (size_t place = 0; place < P521_SCHNORR_FROST_PUBLIC_NONCE_BYTES; place++) {
        held->signers[1].public_nonce[place] ^= 1;
        CHECK(join_held(held) != P521_SCHNORR_OK);
        held->signers[1].public_nonce[place] ^= 1;
    }
}

/* The dealer gives the part of the member 2 to the member 3, or keys that the commitment does not know. */
static void a_part_that_does_not_match_is_refused(meeting *held) {
    unsigned char secret_share[P521_SCHNORR_FROST_SECRET_SHARE_BYTES];
    p521_schnorr_frost_key_share key_share;
    CHECK(p521_schnorr_frost_deal_share(secret_share, held->dealer_keys, THRESHOLD, 2, NULL) ==
          P521_SCHNORR_OK);
    CHECK(p521_schnorr_frost_key_share_accept(&key_share, &held->group, 3, secret_share, NULL) ==
          P521_SCHNORR_FROST_SECRET_SHARE_DOES_NOT_MATCH);
    const p521_schnorr_secret_key other_keys[THRESHOLD] = {held->dealer_keys[1],
                                                           held->dealer_keys[0]};
    /* Not the member 1: its part is the sum of both keys, which is the same. */
    CHECK(give_a_part(&key_share, other_keys, &held->group, 2) ==
          P521_SCHNORR_FROST_SECRET_SHARE_DOES_NOT_MATCH);
    CHECK(give_a_part(&key_share, held->dealer_keys, &held->group, 0) != P521_SCHNORR_OK);
}

static void a_nonce_signs_once(meeting *held) {
    p521_schnorr_frost_secret_nonce nonce;
    CHECK(draw_nonce(&nonce, &held->signers[0], &held->key_shares[0]));
    CHECK(share_of(held, 0, &nonce) == P521_SCHNORR_OK);
    CHECK(share_of(held, 0, &nonce) == P521_SCHNORR_FROST_NONCE_ALREADY_USED);

    /* A session that does not start leaves no nonce behind. */
    CHECK(draw_nonce(&nonce, &held->signers[0], &held->key_shares[0]));
    held->signers[1].identifier = 0;
    CHECK(share_of(held, 0, &nonce) == P521_SCHNORR_FROST_IDENTIFIER_ZERO);
    held->signers[1].identifier = 2;
    CHECK(share_of(held, 0, &nonce) == P521_SCHNORR_FROST_NONCE_ALREADY_USED);
}

int main(void) {
    CHECK(page_main() == EXIT_SUCCESS);

    static meeting held;
    hold(&held);
    CHECK(join_held(&held) == P521_SCHNORR_OK);
    a_changed_share_makes_no_signature(&held);
    a_changed_nonce_makes_no_signature(&held);
    a_part_that_does_not_match_is_refused(&held);
    a_nonce_signs_once(&held);
    return EXIT_SUCCESS;
}
