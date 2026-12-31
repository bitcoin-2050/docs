<!-- title: Adaptor signatures in C on P-521: two payments or none -->
<!-- description: Lock a P-521 Schnorr signature to a secret in C: make a pre-signature, check it, complete it, and learn the secret from the signature, as an atomic swap needs. -->
# Lock a signature to a secret

A signer can give a signature that lacks one number: a **pre-signature**. Whoever knows that number completes it into an ordinary signature. And whoever sees both the pre-signature and the signature learns the number.

Two payments can then depend on each other. To take the first one, somebody publishes a signature, and this signature gives the other side what it needs to take the second.

## Before you sign

**The secret becomes public.** That is what it is for. Draw a new one for each exchange, and never use a key that holds something: it is written like a secret key, so the mistake is easy.

```c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <p521_schnorr.h>
#include <p521_schnorr_adaptor.h>

/* The holder of the secret: checks what the signer sent, then completes it. A signature of zeroes
 * and 0 if it is not what was agreed: do nothing in return. */
static int complete(unsigned char signature[P521_SCHNORR_SIGNATURE_BYTES],
                    const p521_schnorr_public_key *signer, const unsigned char *message,
                    size_t message_length, const p521_schnorr_secret_key *secret,
                    const unsigned char *presignature, size_t presignature_length) {
    const p521_schnorr_public_key *point = p521_schnorr_secret_key_public_key(secret);
    memset(signature, 0, P521_SCHNORR_SIGNATURE_BYTES);
    return p521_schnorr_adaptor_verify(signer, message, message_length, point, presignature,
                                       presignature_length, NULL) == P521_SCHNORR_OK &&
           p521_schnorr_adaptor_complete(signer, message, message_length, secret, presignature,
                                         presignature_length, signature, NULL) == P521_SCHNORR_OK;
}

/* A key that anyone can guess: only for an example. */
static int example_key(p521_schnorr_secret_key *key, unsigned char number) {
    unsigned char bytes[P521_SCHNORR_SECRET_KEY_BYTES] = {0};
    bytes[P521_SCHNORR_SECRET_KEY_BYTES - 1] = number;
    return p521_schnorr_secret_key_parse(key, bytes, sizeof(bytes), NULL) == P521_SCHNORR_OK;
}

int main(void) {
    static const unsigned char message[] = "the first payment";
    /* 32 fresh random bytes of the system, in a real program: see "Sign and verify". */
    static const unsigned char auxiliary[P521_SCHNORR_AUXILIARY_BYTES] = {1};
    p521_schnorr_secret_key signer;
    p521_schnorr_secret_key secret;
    if (!example_key(&signer, 1) || !example_key(&secret, 2)) {
        return EXIT_FAILURE;
    }
    const p521_schnorr_public_key *signer_key = p521_schnorr_secret_key_public_key(&signer);

    /* The signer has the point of the secret, and not the secret. */
    const p521_schnorr_public_key *point = p521_schnorr_secret_key_public_key(&secret);
    unsigned char presignature[P521_SCHNORR_PRESIGNATURE_BYTES];
    if (p521_schnorr_adaptor_presign(&signer, message, sizeof(message), point, auxiliary,
                                     presignature, NULL) != P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }

    /* The holder of the secret takes the first payment: an ordinary signature is published. */
    unsigned char signature[P521_SCHNORR_SIGNATURE_BYTES];
    if (!complete(signature, signer_key, message, sizeof(message), &secret, presignature,
                  sizeof(presignature)) ||
        p521_schnorr_verify(signer_key, message, sizeof(message), signature, sizeof(signature),
                            NULL) != P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }

    /* The signer sees it, learns the secret, and can take the second payment. */
    p521_schnorr_secret_key learned;
    if (p521_schnorr_adaptor_extract(&learned, point, presignature, sizeof(presignature), signature,
                                     sizeof(signature), NULL) != P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }
    unsigned char expected[P521_SCHNORR_PUBLIC_KEY_BYTES];
    unsigned char found[P521_SCHNORR_PUBLIC_KEY_BYTES];
    p521_schnorr_public_key_serialize(point, expected);
    p521_schnorr_public_key_serialize(p521_schnorr_secret_key_public_key(&learned), found);
    if (memcmp(expected, found, sizeof(found)) != 0) {
        return EXIT_FAILURE;
    }
    printf("the signature gave the secret\n");
    return EXIT_SUCCESS;
}
```

Compile it with `-DP521_SCHNORR_MODULE_ADAPTOR`: this part is a [module](build.md).

## What to know

- **Check a pre-signature before you act on it.** It is good for one key, one message and one point.
- **Make sure that the other side has the secret.** Anybody can send a point whose secret nobody knows. Ask for a signature made with it, for instance.
- **A pre-signature is one step from a signature**: whoever holds the secret can publish at any time.
- **The signer must see the signature** to learn the secret. If it can be published where they do not look, the exchange is broken.

There are proofs of this idea for Schnorr signatures. No proof covers this exact format, on this curve: the draft says what is still open.
