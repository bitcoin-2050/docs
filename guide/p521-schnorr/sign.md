<!-- title: Sign and verify a message with P-521 Schnorr in C -->
<!-- description: Make a P-521 secret key from system randomness in C, sign a message, erase the key, and check a signature that comes from somebody else, whatever its length. -->
# Sign and verify

Make a key, sign a message, and check a signature that somebody sent you.

## Before you sign

The draft can still change: a signature made today may mean nothing tomorrow. And make sure of what you sign: the library takes any bytes as a message.

```c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <p521_schnorr.h>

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

/* A new key: 1, or 0 if the system gave no random bytes. */
static int make_key(p521_schnorr_secret_key *secret_key) {
    unsigned char bytes[P521_SCHNORR_SECRET_KEY_BYTES];
    p521_schnorr_status status;
    do {
        if (!random_bytes(bytes, sizeof(bytes))) {
            return 0;
        }
        /* A key has 521 bits: only the lowest bit of the first byte counts. */
        bytes[0] &= 1;
        /* Refused if it is zero or too large. It does not happen in practice: draw again. */
        status = p521_schnorr_secret_key_parse(secret_key, bytes, sizeof(bytes), NULL);
    } while (status != P521_SCHNORR_OK);
    /* These bytes are the key too. The compiler may remove a plain memset, not this. */
    p521_schnorr_wipe(bytes, sizeof(bytes));
    return 1;
}

/* Signs: 1, or 0 with a signature of zeroes. */
static int sign(const p521_schnorr_secret_key *secret_key, const unsigned char *message,
                size_t message_length, unsigned char signature[P521_SCHNORR_SIGNATURE_BYTES]) {
    unsigned char auxiliary[P521_SCHNORR_AUXILIARY_BYTES];
    memset(signature, 0, P521_SCHNORR_SIGNATURE_BYTES);
    if (!random_bytes(auxiliary, sizeof(auxiliary))) {
        return 0;
    }
    return p521_schnorr_sign(secret_key, message, message_length, auxiliary, signature, NULL) ==
           P521_SCHNORR_OK;
}

/* Whether this key signed this message. The bytes may come from anybody, with any length. */
static int is_signed_by(const unsigned char *key, size_t key_length, const unsigned char *message,
                        size_t message_length, const unsigned char *signature,
                        size_t signature_length) {
    p521_schnorr_public_key public_key;
    if (p521_schnorr_public_key_parse(&public_key, key, key_length, NULL) != P521_SCHNORR_OK) {
        return 0;
    }
    return p521_schnorr_verify(&public_key, message, message_length, signature, signature_length,
                               NULL) == P521_SCHNORR_OK;
}

int main(void) {
    static const unsigned char message[] = "a message to sign";
    p521_schnorr_secret_key secret_key;
    unsigned char key[P521_SCHNORR_PUBLIC_KEY_BYTES];
    unsigned char signature[P521_SCHNORR_SIGNATURE_BYTES];

    if (!make_key(&secret_key)) {
        fprintf(stderr, "the system gave no random bytes\n");
        return EXIT_FAILURE;
    }
    p521_schnorr_public_key_serialize(p521_schnorr_secret_key_public_key(&secret_key), key);
    int is_signed = sign(&secret_key, message, sizeof(message), signature);
    p521_schnorr_secret_key_clear(&secret_key);
    if (!is_signed) {
        fprintf(stderr, "no signature was made\n");
        return EXIT_FAILURE;
    }

    /* The other side has the 66 bytes of the key, the message, and the 131 bytes. */
    if (!is_signed_by(key, sizeof(key), message, sizeof(message), signature, sizeof(signature))) {
        return EXIT_FAILURE;
    }
    signature[100] ^= 1;
    if (is_signed_by(key, sizeof(key), message, sizeof(message), signature, sizeof(signature))) {
        return EXIT_FAILURE;
    }
    printf("signed, checked, and refused once changed\n");
    return EXIT_SUCCESS;
}
```

- **Windows has no `/dev/urandom`.** The library draws no random byte itself: there, take `examples/random_bytes.h` of its repository, which asks the system on Linux, macOS and Windows.
- **Give 32 fresh random bytes to each signature.** They protect against somebody who can disturb or measure the processor. If they are weak, or even zeroes, the key is not given away.
- **The signature is checked before you get it.** If the processor or the memory failed, you get an error and zeroes, not a signature that could reveal the key.
- **A refused key is written as zeroes, and every function refuses such a key.** An answer that you forgot to look at does not let a bad signature pass.

## Keep a key

The secret key is 66 bytes, the ones given to `p521_schnorr_secret_key_parse`: store them, encrypted, and read them back with the same function. Do not store the struct: its fields may change with the version of the library.

To know why something is refused, give the address of a `p521_schnorr_error_detail` in place of the last `NULL`: see [Errors](errors.md).
