<!-- title: FROST in C on P-521: two of three members sign together -->
<!-- description: Share one P-521 key between several members in C, so that any two of three sign: the dealer, the shares, the two rounds of FROST, and a key without a dealer. -->
# Let some of you sign

One key is shared between several members, and any two of three sign for all, or any five of nine. Fewer sign nothing, and learn nothing of the key. The signature is an ordinary one of 131 bytes, and nobody can tell from it who signed.

The method is FROST ([RFC 9591](https://www.rfc-editor.org/rfc/rfc9591)). **The RFC says nothing of the curve P-521: the format is ours, and only this library and its version [in Rust](../p521-schnorr-rs/threshold.md) speak it.** It can change in another major version.

## Before you sign

- **The dealer has the whole key for a moment**, and nothing can show that they forgot it. [Without a dealer](#without-a-dealer), nobody ever has it.
- **A nonce signs once.** Two shares made with the same one give the member's part of the key away. The library wipes a nonce as soon as it has served, but it cannot see a copy of the whole machine: never restart from a snapshot taken in the middle of a signature.
- **Read the message.** A member signs for all, and whoever asks for the shares chooses it.

Here everybody is on the same machine. In real life, each does their part at home, and only what [travels](#what-travels) leaves it:

```c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <p521_schnorr.h>
#include <p521_schnorr_frost.h>

#define MEMBERS 3
#define THRESHOLD 2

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

/* The dealer makes the part of a member, and sends it in secret. The member checks it before
 * keeping it: a part that does not match the commitment is refused. */
static p521_schnorr_status give_a_part(p521_schnorr_frost_key_share *key_share,
                                       const p521_schnorr_secret_key *dealer_keys,
                                       const p521_schnorr_frost_group *group,
                                       uint16_t identifier) {
    unsigned char secret_share[P521_SCHNORR_FROST_SECRET_SHARE_BYTES];
    p521_schnorr_status status =
        p521_schnorr_frost_deal_share(secret_share, dealer_keys, THRESHOLD, identifier, NULL);
    if (status == P521_SCHNORR_OK) {
        status = p521_schnorr_frost_key_share_accept(key_share, group, identifier, secret_share,
                                                     NULL);
    }
    p521_schnorr_wipe(secret_share, sizeof(secret_share));
    return status;
}

/* First round, at the place of a signer: draws its nonce, and writes the part to send. */
static int draw_nonce(p521_schnorr_frost_secret_nonce *secret_nonce,
                      p521_schnorr_frost_signer *to_send,
                      const p521_schnorr_frost_key_share *key_share) {
    unsigned char fresh[P521_SCHNORR_FROST_FRESH_BYTES];
    if (!random_bytes(fresh, sizeof(fresh)) ||
        p521_schnorr_frost_nonce_generate(secret_nonce, key_share, fresh, NULL) !=
            P521_SCHNORR_OK) {
        return 0;
    }
    to_send->identifier = p521_schnorr_frost_key_share_identifier(key_share);
    p521_schnorr_frost_public_nonce(secret_nonce, to_send->public_nonce);
    return 1;
}

/* Second round, at the place of a signer: its share, once it has the nonce of all the signers. */
static p521_schnorr_status make_share(unsigned char to_send[P521_SCHNORR_FROST_SHARE_BYTES],
                                      p521_schnorr_frost_secret_nonce *secret_nonce,
                                      const p521_schnorr_frost_key_share *key_share,
                                      const p521_schnorr_frost_group *group,
                                      const p521_schnorr_frost_signer *signers,
                                      const unsigned char *message, size_t message_length) {
    p521_schnorr_frost_session session;
    p521_schnorr_status status = p521_schnorr_frost_session_start(
        &session, group, signers, THRESHOLD, message, message_length, NULL);
    if (status != P521_SCHNORR_OK) {
        /* This nonce will not serve: it must not stay in memory. */
        p521_schnorr_frost_secret_nonce_clear(secret_nonce);
        return status;
    }
    return p521_schnorr_frost_sign_share(&session, secret_nonce, key_share, to_send, NULL);
}

/* Anybody: joins the shares. The signature is checked before it is given. */
static p521_schnorr_status join(unsigned char signature[P521_SCHNORR_SIGNATURE_BYTES],
                                const p521_schnorr_frost_group *group,
                                const p521_schnorr_frost_signer *signers,
                                const unsigned char *shares, const unsigned char *message,
                                size_t message_length) {
    p521_schnorr_frost_session session;
    p521_schnorr_error_detail detail;
    p521_schnorr_status status = p521_schnorr_frost_session_start(
        &session, group, signers, THRESHOLD, message, message_length, &detail);
    if (status == P521_SCHNORR_OK) {
        status = p521_schnorr_frost_combine(&session, shares, THRESHOLD, signature, &detail);
    }
    if (status == P521_SCHNORR_FROST_SHARE_INVALID) {
        fprintf(stderr, "the member %u sent a bad share\n",
                (unsigned int)signers[detail.index].identifier);
    }
    return status;
}

int main(void) {
    static const unsigned char message[] = "two of us agree";
    /* As many keys as it takes signers. The first one is the key of the group. */
    p521_schnorr_secret_key dealer_keys[THRESHOLD];
    /* Their public keys: the commitment, which everybody receives. */
    p521_schnorr_public_key commitment[THRESHOLD];
    for (unsigned char place = 0; place < THRESHOLD; place++) {
        /* Keys that anyone can guess: only for an example. */
        unsigned char secret[P521_SCHNORR_SECRET_KEY_BYTES] = {0};
        secret[P521_SCHNORR_SECRET_KEY_BYTES - 1] = (unsigned char)(place + 5);
        if (p521_schnorr_secret_key_parse(&dealer_keys[place], secret, sizeof(secret), NULL) !=
            P521_SCHNORR_OK) {
            return EXIT_FAILURE;
        }
        commitment[place] = *p521_schnorr_secret_key_public_key(&dealer_keys[place]);
    }

    p521_schnorr_frost_group group;
    if (p521_schnorr_frost_group_from_commitment(&group, commitment, THRESHOLD, NULL) !=
        P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }
    p521_schnorr_frost_key_share key_shares[MEMBERS];
    for (uint16_t identifier = 1; identifier <= MEMBERS; identifier++) {
        if (give_a_part(&key_shares[identifier - 1], dealer_keys, &group, identifier) !=
            P521_SCHNORR_OK) {
            return EXIT_FAILURE;
        }
    }
    /* Whoever has these keys has the key of the group: the dealer forgets them now. */
    for (size_t place = 0; place < THRESHOLD; place++) {
        p521_schnorr_secret_key_clear(&dealer_keys[place]);
    }

    /* The members 1 and 3 sign. The member 2 is away. */
    const p521_schnorr_frost_key_share *signing[THRESHOLD] = {&key_shares[0], &key_shares[2]};
    p521_schnorr_frost_secret_nonce secret_nonces[THRESHOLD];
    p521_schnorr_frost_signer signers[THRESHOLD];
    for (size_t place = 0; place < THRESHOLD; place++) {
        if (!draw_nonce(&secret_nonces[place], &signers[place], signing[place])) {
            return EXIT_FAILURE;
        }
    }
    unsigned char shares[THRESHOLD][P521_SCHNORR_FROST_SHARE_BYTES];
    for (size_t place = 0; place < THRESHOLD; place++) {
        if (make_share(shares[place], &secret_nonces[place], signing[place], &group, signers,
                       message, sizeof(message)) != P521_SCHNORR_OK) {
            return EXIT_FAILURE;
        }
    }
    for (size_t place = 0; place < MEMBERS; place++) {
        p521_schnorr_frost_key_share_clear(&key_shares[place]);
    }

    unsigned char signature[P521_SCHNORR_SIGNATURE_BYTES];
    if (join(signature, &group, signers, shares[0], message, sizeof(message)) != P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }
    if (p521_schnorr_verify(p521_schnorr_frost_group_public_key(&group), message, sizeof(message),
                            signature, sizeof(signature), NULL) != P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }
    printf("%d of %d members signed\n", THRESHOLD, MEMBERS);
    return EXIT_SUCCESS;
}
```

Compile it with `-DP521_SCHNORR_MODULE_FROST`: this part is a [module](build.md).

## What travels

| What | From | Bytes | Secret |
| --- | --- | ---: | --- |
| the commitment | the dealer, to all | 66 for each signer needed | no |
| a part of the key | the dealer, to one member | 66 | **yes** |
| a public nonce | each signer | 132 | no |
| a share of the signature | each signer | 66 | no |

## What to know

- **Compare the hash of the group.** Before they use their parts, the members compare what `p521_schnorr_frost_group_hash` gives each of them. With different commitments, a dealer who cheats gives parts that do not belong together.
- **The signers go in the order of their numbers**, and all have the same list.
- **Somebody who does not answer blocks the signature.** Start again with another member, and with new nonces. A bad share is named by its place in the list.
- **As many members as the threshold, if they agree, have the key.** And with fewer than that left, the key is lost: the library does not renew the parts, and adds no member.
- **The structs point to your data.** The commitment, the signers and the message must stay where they are, unchanged, as long as you use the group and the session.

## Without a dealer

The members can also make the key together, so that nobody ever has it. This is ours too: the RFC leaves it out.

1. They agree on their numbers, on the threshold, and on 32 random bytes for this creation only.
2. Each one draws keys as the dealer does, and publishes their public keys with a proof that it has the first: `p521_schnorr_frost_prove_possession`.
3. Each one checks what the others published: `p521_schnorr_frost_creation_start`.
4. Each one sends to each other member, in secret, a part of its own keys: `p521_schnorr_frost_deal_share`.
5. Each one sends to all a hash of what it saw, `p521_schnorr_frost_creation_transcript`, by a way that shows who speaks.
6. With all of this, each one has its part of the key: `p521_schnorr_frost_creation_finish`.

Nobody uses the key before all have said that they went through the last step. The repository has [the whole creation in code](https://github.com/bitcoin-2050/p521-schnorr/blob/main/docs/frost.md#a-key-without-a-dealer).

FROST has proofs by its authors, for a dealer who is honest. No proof covers this exact format, on this curve.
