/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

/* Two members whose messages are changed on the way, and a nonce that is asked to sign twice. */
#define main page_main
#include <p521_schnorr_joint_1.c>
#undef main
#include "check.h"

static const unsigned char MESSAGE[] = "we both agree";

/* What the two members of a test have, and what they sent. */
typedef struct meeting {
    p521_schnorr_secret_key secret_keys[MEMBERS];
    p521_schnorr_public_key keys[MEMBERS];
    p521_schnorr_musig_group group;
    unsigned char public_nonces[MEMBERS][P521_SCHNORR_MUSIG_PUBLIC_NONCE_BYTES];
    unsigned char shares[MEMBERS][P521_SCHNORR_MUSIG_SHARE_BYTES];
} meeting;

static void hold(meeting *held) {
    p521_schnorr_musig_secret_nonce nonces[MEMBERS];
    for (size_t place = 0; place < MEMBERS; place++) {
        unsigned char secret[P521_SCHNORR_SECRET_KEY_BYTES] = {0};
        secret[P521_SCHNORR_SECRET_KEY_BYTES - 1] = (unsigned char)(place + 1);
        CHECK(p521_schnorr_secret_key_parse(&held->secret_keys[place], secret, sizeof(secret),
                                            NULL) == P521_SCHNORR_OK);
        held->keys[place] = *p521_schnorr_secret_key_public_key(&held->secret_keys[place]);
    }
    CHECK(p521_schnorr_musig_group_from_keys(&held->group, held->keys, MEMBERS, NULL) ==
          P521_SCHNORR_OK);
    for (size_t place = 0; place < MEMBERS; place++) {
        CHECK(draw_nonce(&nonces[place], held->public_nonces[place], &held->secret_keys[place],
                         &held->group, MESSAGE, sizeof(MESSAGE)));
    }
    for (size_t place = 0; place < MEMBERS; place++) {
        CHECK(make_share(held->shares[place], &nonces[place], &held->secret_keys[place],
                         &held->group, held->public_nonces[0], MESSAGE,
                         sizeof(MESSAGE)) == P521_SCHNORR_OK);
    }
}

static p521_schnorr_status join_held(const meeting *held, size_t *culprit) {
    static const unsigned char zeroes[P521_SCHNORR_SIGNATURE_BYTES];
    unsigned char signature[P521_SCHNORR_SIGNATURE_BYTES] = {0};
    p521_schnorr_status status = join(signature, culprit, &held->group, held->public_nonces[0],
                                      held->shares[0], MESSAGE, sizeof(MESSAGE));
    CHECK((memcmp(signature, zeroes, sizeof(zeroes)) == 0) == (status != P521_SCHNORR_OK));
    return status;
}

static void a_changed_share_names_its_member(meeting *held) {
    size_t culprit;
    for (size_t bit = 0; bit < 8 * P521_SCHNORR_MUSIG_SHARE_BYTES; bit++) {
        const unsigned char mask = (unsigned char)(1u << (bit % 8));
        held->shares[1][bit / 8] ^= mask;
        CHECK(join_held(held, &culprit) != P521_SCHNORR_OK && culprit == 1);
        held->shares[1][bit / 8] ^= mask;
    }
}

static void a_changed_nonce_makes_no_signature(meeting *held) {
    size_t culprit;
    for (size_t place = 0; place < P521_SCHNORR_MUSIG_PUBLIC_NONCE_BYTES; place++) {
        held->public_nonces[1][place] ^= 1;
        CHECK(join_held(held, &culprit) != P521_SCHNORR_OK);
        held->public_nonces[1][place] ^= 1;
    }
}

/* The bit of an encoded point that says which of its two ordinates is meant. */
#define PARITY_BIT 0x80u

/* One nonce takes the other away: no share is looked at, and no member is at fault. */
static void nonces_that_cancel_accuse_nobody(meeting *held) {
    size_t culprit;
    unsigned char kept[P521_SCHNORR_PUBLIC_KEY_BYTES];
    memcpy(kept, held->public_nonces[1], sizeof(kept));
    memcpy(held->public_nonces[1], held->public_nonces[0], sizeof(kept));
    held->public_nonces[1][0] ^= PARITY_BIT;
    CHECK(join_held(held, &culprit) == P521_SCHNORR_MUSIG_NONCES_CANCEL);
    CHECK(culprit == MEMBERS);
    memcpy(held->public_nonces[1], kept, sizeof(kept));
}

static void a_nonce_signs_once(const meeting *held) {
    p521_schnorr_musig_secret_nonce nonce;
    unsigned char public_nonces[MEMBERS][P521_SCHNORR_MUSIG_PUBLIC_NONCE_BYTES];
    unsigned char share[P521_SCHNORR_MUSIG_SHARE_BYTES];
    memcpy(public_nonces, held->public_nonces, sizeof(public_nonces));
    CHECK(draw_nonce(&nonce, public_nonces[0], &held->secret_keys[0], &held->group, MESSAGE,
                     sizeof(MESSAGE)));
    CHECK(make_share(share, &nonce, &held->secret_keys[0], &held->group, public_nonces[0], MESSAGE,
                     sizeof(MESSAGE)) == P521_SCHNORR_OK);
    CHECK(make_share(share, &nonce, &held->secret_keys[0], &held->group, public_nonces[0], MESSAGE,
                     sizeof(MESSAGE)) == P521_SCHNORR_MUSIG_NONCE_ALREADY_USED);

    /* A session that does not start leaves no nonce behind. */
    CHECK(draw_nonce(&nonce, public_nonces[0], &held->secret_keys[0], &held->group, MESSAGE,
                     sizeof(MESSAGE)));
    memset(public_nonces[1], 0xff, sizeof(public_nonces[1]));
    CHECK(make_share(share, &nonce, &held->secret_keys[0], &held->group, public_nonces[0], MESSAGE,
                     sizeof(MESSAGE)) == P521_SCHNORR_MUSIG_PUBLIC_NONCE_RESERVED_BITS_SET);
    memcpy(public_nonces[1], held->public_nonces[1], sizeof(public_nonces[1]));
    CHECK(make_share(share, &nonce, &held->secret_keys[0], &held->group, public_nonces[0], MESSAGE,
                     sizeof(MESSAGE)) == P521_SCHNORR_MUSIG_NONCE_ALREADY_USED);
}

int main(void) {
    CHECK(page_main() == EXIT_SUCCESS);

    static meeting held;
    size_t culprit;
    hold(&held);
    CHECK(join_held(&held, &culprit) == P521_SCHNORR_OK);
    a_changed_share_names_its_member(&held);
    a_changed_nonce_makes_no_signature(&held);
    nonces_that_cancel_accuse_nobody(&held);
    a_nonce_signs_once(&held);
    return EXIT_SUCCESS;
}
