<!-- title: Batch verification of P-521 Schnorr signatures in C -->
<!-- description: Check many P-521 Schnorr signatures at once in C, faster than one by one from 64 on, and find out which one is bad: the random weights and the scratch space. -->
# Verify many signatures at once

From 64 signatures on, one call for all of them is faster than one call for each. If one is bad, you learn which:

**Not checked here:** who the keys belong to, and whether these messages are the ones you expect. A batch says that each key signed its message, and nothing else.

```c
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include <p521_schnorr.h>

static int random_bytes(unsigned char *bytes, size_t length) {
    FILE *source = fopen("/dev/urandom", "rb");
    if (source == NULL) {
        return 0;
    }
    size_t read_length = fread(bytes, 1, length, source);
    fclose(source);
    return read_length == length;
}

/* The library calls it for each signature, and stops if it gives 0. */
static int draw_weight(void *context, unsigned char weight[P521_SCHNORR_WEIGHT_BYTES]) {
    (void)context;
    return random_bytes(weight, P521_SCHNORR_WEIGHT_BYTES);
}

/* What checking everything gave: 1 if all is good. If not, `bad_index` is the place of a bad
 * signature, or `count` when nothing could be checked. */
static int are_all_good(const p521_schnorr_batch_item *items, size_t count, size_t *bad_index) {
    *bad_index = count;
    size_t scratch_length = p521_schnorr_batch_scratch_bytes(count);
    void *scratch = malloc(scratch_length);
    /* Under 64 signatures no scratch is asked for: `malloc(0)` may then give NULL. */
    if (scratch_length > 0 && scratch == NULL) {
        return 0;
    }
    p521_schnorr_error_detail detail;
    p521_schnorr_status status = p521_schnorr_verify_batch(items, count, draw_weight, NULL, scratch,
                                                           scratch_length, &detail);
    free(scratch);
    if (status == P521_SCHNORR_BATCH_INVALID_SIGNATURE) {
        *bad_index = detail.index;
    }
    return status == P521_SCHNORR_OK;
}

#define COUNT 100

int main(void) {
    /* A key that anyone can guess: only for an example. */
    unsigned char secret[P521_SCHNORR_SECRET_KEY_BYTES] = {0};
    secret[P521_SCHNORR_SECRET_KEY_BYTES - 1] = 1;
    p521_schnorr_secret_key secret_key;
    if (p521_schnorr_secret_key_parse(&secret_key, secret, sizeof(secret), NULL) != P521_SCHNORR_OK) {
        return EXIT_FAILURE;
    }

    static unsigned char messages[COUNT][4];
    static unsigned char signatures[COUNT][P521_SCHNORR_SIGNATURE_BYTES];
    static p521_schnorr_batch_item items[COUNT];
    for (size_t place = 0; place < COUNT; place++) {
        unsigned char auxiliary[P521_SCHNORR_AUXILIARY_BYTES];
        messages[place][0] = (unsigned char)place;
        if (!random_bytes(auxiliary, sizeof(auxiliary)) ||
            p521_schnorr_sign(&secret_key, messages[place], sizeof(messages[place]), auxiliary,
                              signatures[place], NULL) != P521_SCHNORR_OK) {
            return EXIT_FAILURE;
        }
        items[place].public_key = p521_schnorr_secret_key_public_key(&secret_key);
        items[place].message = messages[place];
        items[place].message_length_bytes = sizeof(messages[place]);
        items[place].signature = signatures[place];
        items[place].signature_length_bytes = sizeof(signatures[place]);
    }

    size_t bad_index;
    if (!are_all_good(items, COUNT, &bad_index)) {
        return EXIT_FAILURE;
    }
    messages[42][0] ^= 1;
    if (are_all_good(items, COUNT, &bad_index) || bad_index != 42) {
        return EXIT_FAILURE;
    }
    printf("signature %zu is bad\n", bad_index);
    return EXIT_SUCCESS;
}
```

**The random bytes must come from the system.** With bytes that can be guessed, somebody can build false signatures that pass together.

- If a batch does not pass, it is checked again one by one. The refusal then names a signature that is bad on its own. It is not always the first bad one.
- Somebody who sends you one bad signature on purpose makes you do up to twice the work. If your signatures come from strangers, group them by who sent them.
- Below 64 signatures, they are checked one by one, no random byte is drawn, and the scratch space may be `NULL`.
- The scratch space can serve again for the next batch. It starts on a multiple of 8 bytes, as what `malloc` gives does.
