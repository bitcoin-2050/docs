<!-- title: SHRINCS status codes in C, and what to do about each one -->
<!-- description: Every status of bitcoin2050-shrincs in C: malformed signatures, roots that do not match, a damaged or exhausted state, a key that changed, and what to do next. -->
# Errors

Every function that can fail returns a `shrincs_status`. `SHRINCS_OK` is 0. The values of the refusal go into the `shrincs_error_detail` that you give, or nowhere if you give `NULL`:

```c
#include <stdio.h>
#include <stdlib.h>

#include <shrincs.h>

/* Says why a signature cannot be read: 1 if it can, valid or not. */
static int explain(const unsigned char *signature, size_t signature_length) {
    static const unsigned char public_key[SHRINCS_PUBLIC_KEY_BYTES] = {0};
    shrincs_error_detail detail;
    shrincs_status status =
        shrincs_verify(SHRINCS_ENGINE_PORTABLE, NULL, 0, signature, signature_length, NULL, 0,
                       public_key, sizeof(public_key), NULL, &detail);
    if (status == SHRINCS_MALFORMED_EMPTY) {
        printf("there is no signature\n");
    } else if (status == SHRINCS_MALFORMED_STATELESS_LENGTH) {
        printf("a signature without a state has %d bytes, not %llu\n", SHRINCS_SIGNATURE_MAX_BYTES,
               (unsigned long long)detail.length_bytes);
    } else if (status >= SHRINCS_MALFORMED_STATEFUL_LENGTH_OUT_OF_RANGE &&
               status <= SHRINCS_MALFORMED_STATEFUL_LENGTH_MISMATCH) {
        printf("this is no signature: status %d\n", (int)status);
    } else {
        return 1;
    }
    return 0;
}

int main(void) {
    const unsigned char too_short[3] = {255, 2, 3};
    return explain(too_short, sizeof(too_short)) ? EXIT_FAILURE : EXIT_SUCCESS;
}
```

The names below start with `SHRINCS_`.

## Verifying

For whoever verifies, all of them mean the same: refuse.

| Status | It means |
| --- | --- |
| `STATEFUL_ROOT_MISMATCH`, `STATELESS_ROOT_MISMATCH`, `WOTS_C_COUNTER_REJECTED` | it is well written, and does not sign this message, in this context, with this key |
| `MALFORMED_EMPTY`, `MALFORMED_STATELESS_LENGTH`, `MALFORMED_STATEFUL_LENGTH_OUT_OF_RANGE`, `MALFORMED_STATEFUL_LENGTH_MISMATCH`, `MALFORMED_LEAF_INDEX_OUT_OF_RANGE` | no signature has these bytes |
| `PUBLIC_KEY_LENGTH` | a public key has 48 bytes |

## The state

| Status | It means | Do |
| --- | --- | --- |
| `STATE_CORRUPT` | the state is damaged | never repair it: sign without a state |
| `STATE_ANOTHER_KEY` | this state is that of another key | look for the right one, and sign without a state until then |
| `STATE_EXHAUSTED`, `STATEFUL_BUDGET_SPENT` | all the short signatures are used | sign without a state |
| `RESERVATION_ALREADY_USED` | this reservation signed already | take another one |
| `RESERVATION_FOR_ANOTHER_KEY` | it was taken from the state of another key | your program mixed two keys |

## The key, and what you give

| Status | It means | Do |
| --- | --- | --- |
| `COMPUTATION_FAULT` | a signature without a state, computed twice, did not come out the same, or the trees that you kept do not lead to the root of the key: the computation went wrong, or these trees have changed in memory | make the kept trees again if you have some, then sign again; if it comes back, do not sign on this computer |
| `INCONSISTENT_SECRET_KEY` | a root of the key does not match its seed: a byte has changed, or the computation went wrong | do not use this copy of the key |
| `SECRET_KEY_LENGTH` | a secret key has 82 bytes | check what you read |
| `INVALID_FXMSS_STRUCTURE` | no such shape, or a depth that it does not allow | see [Choose the shape of the key](shape.md) |
| `CONTEXT_TOO_LONG` | a context has 255 bytes at most | hash it first |
| `MESSAGE_TOO_LONG` | more than 2^61 bytes | it does not happen |
| `BUFFER_TOO_SMALL` | the signature does not fit | give `SHRINCS_SIGNATURE_MAX_BYTES` |
| `KEPT_TREES_LENGTH` | the kept trees do not have the length for this key | give what `shrincs_kept_trees_bytes` says |
| `KEPT_TREES_OF_ANOTHER_KEY` | the kept trees are those of another key, or have changed in memory | make them again with `shrincs_keep_trees` |
| `JOB_NOT_RUN` | your `run_jobs` came back before every job had run | correct it: each job runs once |
| `ENGINE_UNAVAILABLE` | this build does not have this engine | take the one of `shrincs_engine_fastest` |
| `WOTS_C_GRIND_EXHAUSTED` | no counter fits the message: the BIP shows that it does not happen in practice | take another reservation |
