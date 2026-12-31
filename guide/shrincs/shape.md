<!-- title: SHRINCS tree shapes: how many short signatures, which size -->
<!-- description: Choose between an unbalanced and a balanced SHRINCS key in C: the number of stateful signatures, the size of each one, and what making the key costs. -->
# Choose the shape of the key

A key is made with a structure of two bytes: a shape, and a depth. They decide how many [short signatures](stateful.md) it has. You cannot change them later: they are part of the key.

| Shape | Depth | Short signatures | Size of each |
| --- | --- | --- | --- |
| `SHRINCS_SHAPE_UNBALANCED` | 1 to 255 | depth + 1 | 548 bytes for the first, then about 16 more each time |
| `SHRINCS_SHAPE_BALANCED` | 1 to 32 | 2 to the power of the depth | all the same |

**Unbalanced** suits a key that signs a few times, as that of a Bitcoin address that you do not use again. The first signature is the shortest there is.

**Balanced** suits a key that signs often: at a depth of 16, 65,536 signatures of 789 bytes. Making it costs about 522 × 2^depth compressions of SHA-256, once, and so does each signature, unless you [keep the tree](stateful.md): up to a depth of 16, a signature then takes microseconds.

This program shows the size of the signatures of a shape:

```c
#include <stdio.h>
#include <stdlib.h>

#include <shrincs.h>

/* Signs `count` times with a new key of this shape, and writes the size of each signature. The number
 * of signatures made: fewer than asked if the key has not as many. */
static size_t sizes_of(size_t *sizes, size_t count, unsigned char shape, unsigned char depth) {
    static const unsigned char message[] = "a message to sign";
    /* A key and a state in memory only: good for a measure, and for nothing else. */
    const unsigned char seed[SHRINCS_SEED_BYTES] = {7};
    const unsigned char structure[SHRINCS_STRUCTURE_BYTES] = {shape, depth};
    unsigned char secret_key[SHRINCS_SECRET_KEY_BYTES];
    unsigned char public_key[SHRINCS_PUBLIC_KEY_BYTES];
    unsigned char record[SHRINCS_STATE_RECORD_BYTES];
    unsigned char signature[SHRINCS_SIGNATURE_MAX_BYTES];
    shrincs_engine engine = shrincs_engine_fastest();
    if (shrincs_generate_keys(engine, seed, structure, secret_key, public_key, NULL, NULL) !=
            SHRINCS_OK ||
        shrincs_state_record_create(engine, secret_key, sizeof(secret_key), record, NULL) !=
            SHRINCS_OK) {
        return 0;
    }
    for (size_t place = 0; place < count; place++) {
        shrincs_reservation reservation;
        if (shrincs_state_reserve(record, secret_key, sizeof(secret_key), &reservation, NULL) !=
                SHRINCS_OK ||
            shrincs_sign_stateful(engine, message, sizeof(message), NULL, 0, secret_key,
                                  sizeof(secret_key), &reservation, signature, sizeof(signature),
                                  &sizes[place], NULL) != SHRINCS_OK) {
            return place;
        }
    }
    return count;
}

int main(void) {
    size_t sizes[4];
    size_t made = sizes_of(sizes, 4, SHRINCS_SHAPE_UNBALANCED, 31);
    printf("unbalanced:");
    for (size_t place = 0; place < made; place++) {
        printf(" %zu", sizes[place]);
    }
    made = sizes_of(sizes, 4, SHRINCS_SHAPE_BALANCED, 4);
    printf("\nbalanced:");
    for (size_t place = 0; place < made; place++) {
        printf(" %zu", sizes[place]);
    }
    printf("\n");
    return made == 4 && sizes[0] == sizes[3] ? EXIT_SUCCESS : EXIT_FAILURE;
}
```

Whatever the shape, the key also signs [without a state](sign.md), on 5,777 bytes. The BIP counts this as safe up to 2^40 signatures.
