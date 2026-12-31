/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

/* A state that is damaged, cut, missing, of another key, used up, or that cannot be stored: none of
 * them gives a signature, and none of them is put back. */
#define main page_main
#include <shrincs_stateful_1.c>
#undef main
#include "check.h"

#include <pthread.h>

static const unsigned char MESSAGE[] = "pay 5 coins to Bob";

typedef struct signer {
    char directory[64];
    unsigned char secret_key[SHRINCS_SECRET_KEY_BYTES];
    unsigned char public_key[SHRINCS_PUBLIC_KEY_BYTES];
} signer;

static void make_signer(signer *made, unsigned char number, unsigned char depth) {
    const unsigned char structure[SHRINCS_STRUCTURE_BYTES] = {SHRINCS_SHAPE_UNBALANCED, depth};
    const unsigned char seed[SHRINCS_SEED_BYTES] = {number};
    strcpy(made->directory, "shrincs-bad-XXXXXX");
    CHECK(mkdtemp(made->directory) != NULL);
    CHECK(shrincs_generate_keys(shrincs_engine_fastest(), seed, structure, made->secret_key,
                                made->public_key, NULL, NULL) == SHRINCS_OK);
    CHECK(start_state(shrincs_engine_fastest(), made->directory, made->secret_key));
}

static size_t sign_with(const signer *with) {
    unsigned char signature[SHRINCS_SIGNATURE_MAX_BYTES];
    size_t length = sign_next(shrincs_engine_fastest(), with->directory, with->secret_key, MESSAGE,
                              sizeof(MESSAGE), signature);
    CHECK(length == 0 ||
          shrincs_verify(shrincs_engine_fastest(), MESSAGE, sizeof(MESSAGE), signature, length, NULL,
                         0, with->public_key, sizeof(with->public_key), NULL, NULL) == SHRINCS_OK);
    return length;
}

/* Puts any bytes in the place of the state. */
static void put_state(const signer *of, const unsigned char *bytes, size_t length) {
    char path[PATH_CAPACITY];
    CHECK(path_in(path, of->directory, "state"));
    FILE *file = fopen(path, "wb");
    CHECK(file != NULL && fwrite(bytes, 1, length, file) == length && fclose(file) == 0);
}

static void bad_states_give_nothing(const signer *of, const signer *other) {
    unsigned char good[SHRINCS_STATE_RECORD_BYTES + 1] = {0};
    unsigned char found[SHRINCS_STATE_RECORD_BYTES];
    CHECK(load_state(of->directory, good));
    for (size_t place = 0; place < SHRINCS_STATE_RECORD_BYTES; place++) {
        good[place] ^= 1;
        put_state(of, good, SHRINCS_STATE_RECORD_BYTES);
        CHECK(sign_with(of) == 0);
        /* It is left as it was: nobody repairs it. */
        CHECK(load_state(of->directory, found) && memcmp(found, good, sizeof(found)) == 0);
        good[place] ^= 1;
    }
    for (size_t length = 0; length <= sizeof(good); length++) {
        if (length != SHRINCS_STATE_RECORD_BYTES) {
            put_state(of, good, length);
            CHECK(sign_with(of) == 0);
        }
    }
    CHECK(load_state(other->directory, found));
    put_state(of, found, sizeof(found));
    CHECK(sign_with(of) == 0);
    put_state(of, good, SHRINCS_STATE_RECORD_BYTES);
    CHECK(sign_with(of) != 0);
}

/* What cannot be stored is not signed. */
static void a_directory_without_writing_gives_nothing(const signer *of) {
    unsigned char before[SHRINCS_STATE_RECORD_BYTES];
    unsigned char after[SHRINCS_STATE_RECORD_BYTES];
    CHECK(load_state(of->directory, before));
    CHECK(chmod(of->directory, S_IRUSR | S_IXUSR) == 0);
    CHECK(sign_with(of) == 0);
    CHECK(chmod(of->directory, S_IRWXU) == 0);
    CHECK(load_state(of->directory, after) && memcmp(before, after, sizeof(after)) == 0);
}

#define THREADS 4
#define SIGNATURES_EACH 16

/* What a thread of the test does: it signs, and keeps the length of each signature. */
typedef struct worker {
    const signer *with;
    size_t lengths[SIGNATURES_EACH];
} worker;

static void *sign_many(void *argument) {
    worker *mine = argument;
    for (size_t place = 0; place < SIGNATURES_EACH; place++) {
        mine->lengths[place] = sign_with(mine->with);
    }
    return NULL;
}

/* In an unbalanced tree each leaf has its own depth, so two signatures of the same length come from
 * the same leaf: anyone could then forge. */
static void threads_never_share_a_leaf(void) {
    signer shared;
    pthread_t threads[THREADS];
    static worker workers[THREADS];
    static unsigned char is_seen[SHRINCS_SIGNATURE_MAX_BYTES + 1];
    make_signer(&shared, 4, 127);
    for (size_t thread = 0; thread < THREADS; thread++) {
        workers[thread].with = &shared;
        CHECK(pthread_create(&threads[thread], NULL, sign_many, &workers[thread]) == 0);
    }
    for (size_t thread = 0; thread < THREADS; thread++) {
        CHECK(pthread_join(threads[thread], NULL) == 0);
    }
    for (size_t thread = 0; thread < THREADS; thread++) {
        for (size_t place = 0; place < SIGNATURES_EACH; place++) {
            const size_t length = workers[thread].lengths[place];
            CHECK(length != 0 && !is_seen[length]);
            is_seen[length] = 1;
        }
    }
}

static void *start(void *argument) {
    const signer *with = argument;
    const int is_started =
        start_state(shrincs_engine_fastest(), with->directory, with->secret_key);
    return is_started ? argument : NULL;
}

/* A state made twice would start again at the first leaf. */
static void one_thread_alone_starts_the_state(void) {
    signer shared;
    pthread_t threads[THREADS];
    size_t started = 0;
    char path[PATH_CAPACITY];
    make_signer(&shared, 5, 31);
    CHECK(path_in(path, shared.directory, "state") && unlink(path) == 0);
    for (size_t thread = 0; thread < THREADS; thread++) {
        CHECK(pthread_create(&threads[thread], NULL, start, &shared) == 0);
    }
    for (size_t thread = 0; thread < THREADS; thread++) {
        void *outcome = NULL;
        CHECK(pthread_join(threads[thread], &outcome) == 0);
        started += outcome != NULL;
    }
    CHECK(started == 1);
}

int main(void) {
    CHECK(page_main() == EXIT_SUCCESS);
    threads_never_share_a_leaf();
    one_thread_alone_starts_the_state();

    signer first;
    signer other;
    make_signer(&first, 1, 31);
    make_signer(&other, 2, 31);

    /* The state on the disk is ahead before each signature is out. */
    unsigned char before[SHRINCS_STATE_RECORD_BYTES];
    unsigned char after[SHRINCS_STATE_RECORD_BYTES];
    CHECK(load_state(first.directory, before));
    size_t first_length = sign_with(&first);
    CHECK(load_state(first.directory, after) && memcmp(before, after, sizeof(after)) != 0);
    CHECK(first_length != 0 && sign_with(&first) > first_length);

    bad_states_give_nothing(&first, &other);
    a_directory_without_writing_gives_nothing(&first);

    /* One state for each key, and none for a key that changed. */
    CHECK(!start_state(shrincs_engine_fastest(), first.directory, first.secret_key));
    signer changed = first;
    changed.secret_key[SHRINCS_SECRET_KEY_BYTES - 1] ^= 1;
    strcpy(changed.directory, "shrincs-bad-XXXXXX");
    CHECK(mkdtemp(changed.directory) != NULL);
    CHECK(!start_state(shrincs_engine_fastest(), changed.directory, changed.secret_key));
    CHECK(sign_with(&changed) == 0);

    /* Depth 1: two signatures, and no third. */
    signer last;
    make_signer(&last, 3, 1);
    CHECK(sign_with(&last) != 0 && sign_with(&last) != 0 && sign_with(&last) == 0);
    return EXIT_SUCCESS;
}
