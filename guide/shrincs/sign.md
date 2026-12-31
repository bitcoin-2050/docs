<!-- title: Make a post-quantum key and sign in C with SHRINCS -->
<!-- description: Make a SHRINCS key from 48 random bytes in C, sign a message without any state, erase the secret, and verify a signature of either kind that somebody sent you. -->
# Sign and verify

This way needs no memory of what was signed before. The signature takes 5,777 bytes.

## Before you sign

The scheme is a draft: a signature made today may mean nothing tomorrow. For the key and its state, see [Keep the key and its state safe](safety.md).

```c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <shrincs.h>

/* Random bytes of the system: 1, or 0 if it gave none. */
static int random_bytes(unsigned char *bytes, size_t length) {
    FILE *source = fopen("/dev/urandom", "rb");
    if (source == NULL) {
        return 0;
    }
    /* Without this, the C library reads more random bytes than asked, and keeps them. */
    int is_unbuffered = setvbuf(source, NULL, _IONBF, 0) == 0;
    size_t read_length = is_unbuffered ? fread(bytes, 1, length, source) : 0;
    fclose(source);
    return read_length == length;
}

/* A new key, which can also make 32 short signatures: 1, or 0 if it could not be made. */
static int make_key(shrincs_engine engine, unsigned char secret_key[SHRINCS_SECRET_KEY_BYTES],
                    unsigned char public_key[SHRINCS_PUBLIC_KEY_BYTES]) {
    const unsigned char structure[SHRINCS_STRUCTURE_BYTES] = {SHRINCS_SHAPE_UNBALANCED, 31};
    unsigned char seed[SHRINCS_SEED_BYTES];
    if (!random_bytes(seed, sizeof(seed))) {
        return 0;
    }
    shrincs_status status =
        shrincs_generate_keys(engine, seed, structure, secret_key, public_key, NULL, NULL);
    shrincs_wipe(seed, sizeof(seed));
    return status == SHRINCS_OK;
}

/* Whether this key signed this message, in either way. The bytes may come from anybody, with any
 * length. */
static int is_signed_by(shrincs_engine engine, const unsigned char *public_key,
                        size_t public_key_length, const unsigned char *message,
                        size_t message_length, const unsigned char *signature,
                        size_t signature_length) {
    return shrincs_verify(engine, message, message_length, signature, signature_length, NULL, 0,
                          public_key, public_key_length, NULL, NULL) == SHRINCS_OK;
}

int main(void) {
    static const unsigned char message[] = "a message to sign";
    unsigned char secret_key[SHRINCS_SECRET_KEY_BYTES];
    unsigned char public_key[SHRINCS_PUBLIC_KEY_BYTES];
    unsigned char signature[SHRINCS_SIGNATURE_MAX_BYTES];
    size_t signature_length = 0;
    shrincs_engine engine = shrincs_engine_fastest();

    if (!make_key(engine, secret_key, public_key)) {
        fprintf(stderr, "no key was made\n");
        return EXIT_FAILURE;
    }
    shrincs_status status = shrincs_sign_stateless(
        engine, message, sizeof(message), NULL, 0, secret_key, sizeof(secret_key), NULL, signature,
        sizeof(signature), &signature_length, NULL);
    shrincs_wipe(secret_key, sizeof(secret_key));
    if (status != SHRINCS_OK) {
        fprintf(stderr, "no signature was made: status %d\n", (int)status);
        return EXIT_FAILURE;
    }

    /* The other side has the 48 bytes of the key, the message, and the signature. */
    if (!is_signed_by(engine, public_key, sizeof(public_key), message, sizeof(message), signature,
                      signature_length)) {
        return EXIT_FAILURE;
    }
    signature[1000] ^= 1;
    if (is_signed_by(engine, public_key, sizeof(public_key), message, sizeof(message), signature,
                     signature_length)) {
        return EXIT_FAILURE;
    }
    printf("signed on %zu bytes, checked, and refused once changed\n", signature_length);
    return EXIT_SUCCESS;
}
```

`shrincs_verify` takes both kinds of signatures. It is quick next to signing.

Windows has no `/dev/urandom`. The library draws no random byte itself: there, take `examples/random_bytes.h` of its repository, which asks the system on Linux, macOS and Windows.

## The context

The `NULL, 0` after the message is the context: up to 255 bytes that say what the signature is for. It is signed too. A signature made with the context "login" is refused for "payment", even if the message is the same. Give the same one on both sides.

## Keep a key

The secret key is 82 bytes. Store them, encrypted. When you read a key back, or receive one, check it with `shrincs_secret_key_is_consistent_with` before you use it, as the BIP requires. This costs as much as making the key.
