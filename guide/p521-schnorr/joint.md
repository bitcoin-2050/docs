<!-- title: MuSig2 in C on P-521: one signature made by several keys -->
<!-- description: Several people make one P-521 Schnorr signature together in C with MuSig2: the two rounds, what travels, why a nonce signs once, and who sent a bad share. -->
# Sign together

Several keys make one signature, of 131 bytes, under one joint key. It is checked as any other, and nobody can tell from it that several people signed. **Everybody must sign**. If a part of you is enough, see [Let some of you sign](threshold.md).

The method is MuSig2, as Bitcoin uses it on its own curve ([BIP327](https://github.com/bitcoin/bips/blob/master/bip-0327.mediawiki)). The format is that of the draft.

## Before you sign

**A nonce signs once.** Two shares made with the same one give the secret key away. The library wipes a nonce as soon as it has served, but it cannot see a copy of the whole machine: never restart from a snapshot taken in the middle of a signature.

Here two members sign on the same machine. In real life, each does its part at home, and only what [travels](#what-travels) leaves it:

```c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <p521_schnorr.h>
#include <p521_schnorr_musig2.h>

#define MEMBERS 2

static int random_bytes(unsigned char *bytes, size_t length) {
    FILE *source = fopen("/dev/urandom", "rb");
    if (source == NULL) {
        return 0;
    }
    int is_unbuffered = setvbuf(source, NULL, _IONBF, 0) == 0;
    size_t read_length = is_unbuffered ? fread(bytes, 1, length, source) : 0;
    fclose(source);
    return read_length == length;
}

/* First round, at the place of a member: draws its nonce, and writes the part to send. */
static int draw_nonce(p521_schnorr_musig_secret_nonce *secret_nonce,
                      unsigned char to_send[P521_SCHNORR_MUSIG_PUBLIC_NONCE_BYTES],
                      const p521_schnorr_secret_key *secret_key,
                      const p521_schnorr_musig_group *group, const unsigned char *message,
                      size_t message_length) {
    unsigned char fresh[P521_SCHNORR_MUSIG_FRESH_BYTES];
    if (!random_bytes(fresh, sizeof(fresh)) ||
        p521_schnorr_musig_nonce_generate(secret_nonce, secret_key, group, message, message_length,
                                          fresh, NULL) != P521_SCHNORR_OK) {
        return 0;
    }
    p521_schnorr_musig_public_nonce(secret_nonce, to_send);
    return 1;
}

/* Second round, at the place of a member: its share, once it has the public nonce of everybody. */
static p521_schnorr_status make_share(unsigned char to_send[P521_SCHNORR_MUSIG_SHARE_BYTES],
                                      p521_schnorr_musig_secret_nonce *secret_nonce,
                                      const p521_schnorr_secret_key *secret_key,
                                      const p521_schnorr_musig_group *group,
                                      const unsigned char *public_nonces,
                                      const unsigned char *message, size_t message_length) {
    p521_schnorr_musig_session session;
    p521_schnorr_status status = p521_schnorr_musig_session_start(
        &session, group, public_nonces, MEMBERS, message, message_length, NULL);
    if (status != P521_SCHNORR_OK) {
        /* This nonce will not serve: it must not stay in memory. */
        p521_schnorr_musig_secret_nonce_clear(secret_nonce);
        return status;
    }
    return p521_schnorr_musig_sign_share(&session, secret_nonce, secret_key, to_send, NULL);
}

/* Whether a refusal is the fault of one member. Its place is then in the detail. */
static int names_a_member(p521_schnorr_status status) {
    switch (status) {
    case P521_SCHNORR_MUSIG_PUBLIC_NONCE_RESERVED_BITS_SET:
    case P521_SCHNORR_MUSIG_PUBLIC_NONCE_COORDINATE_NOT_BELOW_PRIME:
    case P521_SCHNORR_MUSIG_PUBLIC_NONCE_NOT_ON_CURVE:
    case P521_SCHNORR_MUSIG_DUPLICATE_PUBLIC_NONCE:
    case P521_SCHNORR_MUSIG_SHARE_NOT_BELOW_ORDER:
    case P521_SCHNORR_MUSIG_SHARE_INVALID:
        return 1;
    default:
        return 0;
    }
}

/* Anybody: joins the shares. After a refusal, `culprit` is the place of the member whose nonce or
 * share is bad, or MEMBERS if the refusal names nobody. */
static p521_schnorr_status join(unsigned char signature[P521_SCHNORR_SIGNATURE_BYTES],
                                size_t *culprit, const p521_schnorr_musig_group *group,
                                const unsigned char *public_nonces, const unsigned char *shares,
                                const unsigned char *message, size_t message_length) {
    p521_schnorr_musig_session session;
    p521_schnorr_error_detail detail;
    p521_schnorr_status status = p521_schnorr_musig_session_start(
        &session, group, public_nonces, MEMBERS, message, message_length, &detail);
    if (status == P521_SCHNORR_OK) {
        status = p521_schnorr_musig_combine(&session, shares, MEMBERS, signature, &detail);
    }
    *culprit = names_a_member(status) ? detail.index : MEMBERS;
    return status;
}

int main(void) {
    static const unsigned char message[] = "we both agree";
    p521_schnorr_secret_key secret_keys[MEMBERS];
    p521_schnorr_public_key keys[MEMBERS];
    for (unsigned char place = 0; place < MEMBERS; place++) {
        /* Keys that anyone can guess: only for an example. */
        unsigned char secret[P521_SCHNORR_SECRET_KEY_BYTES] = {0};
        secret[P521_SCHNORR_SECRET_KEY_BYTES - 1] = (unsigned char)(place + 1);
        if (p521_schnorr_secret_key_parse(&secret_keys[place], secret, sizeof(secret), NULL) !=
            P521_SCHNORR_OK) {
            return EXIT_FAILURE;
        }
        keys[place] = *p521_schnorr_secret_key_public_key(&secret_keys[place]);
    }

    /* Everybody makes the same group: the same keys, in the same order. */
    p521_schnorr_musig_group group;
    if (p521_schnorr_musig_group_from_keys(&group, keys, MEMBERS, NULL) != P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }

    p521_schnorr_musig_secret_nonce secret_nonces[MEMBERS];
    unsigned char public_nonces[MEMBERS][P521_SCHNORR_MUSIG_PUBLIC_NONCE_BYTES];
    for (size_t place = 0; place < MEMBERS; place++) {
        if (!draw_nonce(&secret_nonces[place], public_nonces[place], &secret_keys[place], &group,
                        message, sizeof(message))) {
            return EXIT_FAILURE;
        }
    }
    unsigned char shares[MEMBERS][P521_SCHNORR_MUSIG_SHARE_BYTES];
    for (size_t place = 0; place < MEMBERS; place++) {
        if (make_share(shares[place], &secret_nonces[place], &secret_keys[place], &group,
                       public_nonces[0], message, sizeof(message)) != P521_SCHNORR_OK) {
            return EXIT_FAILURE;
        }
        p521_schnorr_secret_key_clear(&secret_keys[place]);
    }

    unsigned char signature[P521_SCHNORR_SIGNATURE_BYTES];
    size_t culprit;
    if (join(signature, &culprit, &group, public_nonces[0], shares[0], message, sizeof(message)) !=
        P521_SCHNORR_OK) {
        if (culprit < MEMBERS) {
            fprintf(stderr, "the member %zu sent something bad\n", culprit);
        }
        return EXIT_FAILURE;
    }
    if (p521_schnorr_verify(p521_schnorr_musig_group_public_key(&group), message, sizeof(message),
                            signature, sizeof(signature), NULL) != P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }
    printf("one signature for %d members\n", MEMBERS);
    return EXIT_SUCCESS;
}
```

Compile it with `-DP521_SCHNORR_MODULE_MUSIG2`: this part is a [module](build.md).

## What travels

| Round | From each member | Bytes |
| --- | --- | ---: |
| before | its public key | 66 |
| 1 | its public nonce | 132 |
| 2 | its share | 66 |

None of it is a secret. Somebody who changes it on the way makes the signature fail, and learns no secret. The secret nonce never leaves its machine: no function writes it as bytes.

## What to know

- **The order of the keys counts.** Another order is another joint key. `p521_schnorr_musig_sort_keys` gives everybody the same one.
- **Know whose keys they are.** If two of them belong to the same person, the library cannot tell.
- **Somebody who does not answer blocks the signature.** Whoever sends something bad is named by their place. One case to know: when two nonces are the same, the second of the two is named, and the copy may be the first.
- **The structs point to your data.** The keys of a group, and the nonces and the message of a session, must stay where they are, unchanged, as long as you use them.
- To save a round, draw the nonces in advance, with `p521_schnorr_musig_nonce_generate_before_message`. When you know the message, use the function of the example: its nonce signs nothing else.

MuSig2 has a proof by its authors. No proof covers this exact format, on this curve: the draft says what is still open.
