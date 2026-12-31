<!-- title: Stateful hash-based signatures in C: never use a leaf twice -->
<!-- description: Short SHRINCS signatures in C and the counter they need: reserve a leaf, store the state so that a power cut does not lose it, then sign, under a lock. -->
# Sign with a state

A key also has a number of short signatures. Each one uses up a leaf of the key, and a counter says which leaf comes next.

## Before you sign

**If the same leaf ever signs two messages, anyone can forge your signature.** So the order counts: take a leaf, store the new counter so that a power cut does not lose it, and only then sign. If something fails in between, one signature is lost, and nothing worse.

Never put an old counter back: not from a backup, not from the image of a disk, not from a virtual machine that you restart. Never copy it to a second machine.

This program does it on a Unix system. The counter lives in a directory of its own, under a lock that keeps other programs out, and other threads too. Several threads may call `sign_next` at once: each one waits its turn. Keep the directory on a disk of the machine: a lock on a network drive may keep nobody out.

```c
#define _POSIX_C_SOURCE 200809L
/* For F_FULLFSYNC on macOS. */
#define _DARWIN_C_SOURCE

#include <fcntl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/file.h>
#include <sys/stat.h>
#include <unistd.h>

#include <shrincs.h>

#define PATH_CAPACITY 1024
#define OWNER_ONLY (S_IRUSR | S_IWUSR)

static int path_in(char path[PATH_CAPACITY], const char *directory, const char *name) {
    int length = snprintf(path, PATH_CAPACITY, "%s/%s", directory, name);
    return length > 0 && length < PATH_CAPACITY;
}

/* Sends what was written to the disk itself. On macOS, fsync leaves it in the drive. */
static int flush_to_disk(int file) {
#ifdef F_FULLFSYNC
    if (fcntl(file, F_FULLFSYNC) == 0) {
        return 1;
    }
#endif
    return fsync(file) == 0;
}

/* Writes the state so that a power cut leaves the old one or the new one, and never less: a new
 * file, flushed, renamed over the old one, then the directory flushed. */
static int store_state(const char *directory, const unsigned char record[SHRINCS_STATE_RECORD_BYTES]) {
    char path[PATH_CAPACITY];
    char new_path[PATH_CAPACITY];
    if (!path_in(path, directory, "state") || !path_in(new_path, directory, "state.new")) {
        return 0;
    }
    int file = open(new_path, O_WRONLY | O_CREAT | O_TRUNC, OWNER_ONLY);
    if (file < 0) {
        return 0;
    }
    int is_written = write(file, record, SHRINCS_STATE_RECORD_BYTES) == SHRINCS_STATE_RECORD_BYTES &&
                     flush_to_disk(file);
    if (close(file) != 0 || !is_written || rename(new_path, path) != 0) {
        return 0;
    }
    int opened_directory = open(directory, O_RDONLY);
    if (opened_directory < 0) {
        return 0;
    }
    int is_flushed = flush_to_disk(opened_directory);
    return close(opened_directory) == 0 && is_flushed;
}

/* Reads the state: 0 if the file does not hold exactly one. */
static int load_state(const char *directory, unsigned char record[SHRINCS_STATE_RECORD_BYTES]) {
    char path[PATH_CAPACITY];
    unsigned char one_more;
    if (!path_in(path, directory, "state")) {
        return 0;
    }
    int file = open(path, O_RDONLY);
    if (file < 0) {
        return 0;
    }
    int is_whole = read(file, record, SHRINCS_STATE_RECORD_BYTES) == SHRINCS_STATE_RECORD_BYTES &&
                   read(file, &one_more, 1) == 0;
    close(file);
    return is_whole;
}

/* Waits until no other signer has the directory, in another program or in another thread. The lock
 * goes when the file is closed, or when the program ends, however it ends.
 *
 * It is flock, and not fcntl: a lock of fcntl belongs to the whole program, and two of its threads
 * would both have it. */
static int take_lock(const char *directory) {
    char path[PATH_CAPACITY];
    if (!path_in(path, directory, "lock")) {
        return -1;
    }
    int file = open(path, O_RDWR | O_CREAT, OWNER_ONLY);
    if (file < 0) {
        return -1;
    }
    if (flock(file, LOCK_EX) != 0) {
        close(file);
        return -1;
    }
    return file;
}

/* The first state of a new key: 0 if there is one already. Call it once, when the key is made. */
static int start_state(shrincs_engine engine, const char *directory,
                       const unsigned char secret_key[SHRINCS_SECRET_KEY_BYTES]) {
    char path[PATH_CAPACITY];
    unsigned char record[SHRINCS_STATE_RECORD_BYTES];
    /* Taken before looking: another signer could make a state, and sign, in between. */
    int lock = take_lock(directory);
    if (lock < 0) {
        return 0;
    }
    int is_started = path_in(path, directory, "state") && access(path, F_OK) != 0 &&
                     shrincs_state_record_create(engine, secret_key, SHRINCS_SECRET_KEY_BYTES,
                                                 record, NULL) == SHRINCS_OK &&
                     store_state(directory, record);
    close(lock);
    return is_started;
}

/* Signs with the next leaf: the length of the signature, or 0 if none was made. */
static size_t sign_next(shrincs_engine engine, const char *directory,
                        const unsigned char secret_key[SHRINCS_SECRET_KEY_BYTES],
                        const unsigned char *message, size_t message_length,
                        unsigned char signature[SHRINCS_SIGNATURE_MAX_BYTES]) {
    unsigned char record[SHRINCS_STATE_RECORD_BYTES];
    shrincs_reservation reservation;
    size_t signature_length = 0;
    int lock = take_lock(directory);
    if (lock < 0) {
        return 0;
    }
    /* 1. Take a leaf. 2. Store the state. 3. Only now, sign. */
    if (load_state(directory, record) &&
        shrincs_state_reserve(record, secret_key, SHRINCS_SECRET_KEY_BYTES, &reservation, NULL) ==
            SHRINCS_OK &&
        store_state(directory, record)) {
        shrincs_status status = shrincs_sign_stateful(
            engine, message, message_length, NULL, 0, secret_key, SHRINCS_SECRET_KEY_BYTES,
            &reservation, signature, SHRINCS_SIGNATURE_MAX_BYTES, &signature_length, NULL);
        if (status != SHRINCS_OK) {
            signature_length = 0;
        }
    }
    close(lock);
    return signature_length;
}

int main(void) {
    static const unsigned char message[] = "a message to sign";
    const unsigned char structure[SHRINCS_STRUCTURE_BYTES] = {SHRINCS_SHAPE_UNBALANCED, 31};
    /* A seed that anyone can guess: only for an example. See "Sign and verify" for a real one. */
    unsigned char seed[SHRINCS_SEED_BYTES] = {7};
    unsigned char secret_key[SHRINCS_SECRET_KEY_BYTES];
    unsigned char public_key[SHRINCS_PUBLIC_KEY_BYTES];
    unsigned char signature[SHRINCS_SIGNATURE_MAX_BYTES];
    char directory[] = "shrincs-state-XXXXXX";
    shrincs_engine engine = shrincs_engine_fastest();

    if (mkdtemp(directory) == NULL ||
        shrincs_generate_keys(engine, seed, structure, secret_key, public_key, NULL, NULL) !=
            SHRINCS_OK ||
        !start_state(engine, directory, secret_key)) {
        return EXIT_FAILURE;
    }
    for (int count = 0; count < 3; count++) {
        size_t length =
            sign_next(engine, directory, secret_key, message, sizeof(message), signature);
        if (length == 0 || shrincs_verify(engine, message, sizeof(message), signature, length, NULL,
                                          0, public_key, sizeof(public_key), NULL,
                                          NULL) != SHRINCS_OK) {
            return EXIT_FAILURE;
        }
        printf("signed on %zu bytes\n", length);
    }
    shrincs_wipe(secret_key, sizeof(secret_key));
    return EXIT_SUCCESS;
}
```

- **When it gives 0, do not try to repair the state.** Sign [without a state](sign.md): the same key can, and the signature is as good.
- **A reservation signs once.** The library refuses a second signature with the same one, but it cannot see a copy that you made of it.
- **The state shows damage, not forgery.** Whoever can write your file can put an older counter with a right checksum. Protect it like the key.
- Once all the short signatures are used, `shrincs_state_reserve` says `SHRINCS_STATE_EXHAUSTED`. The key still signs without a state.
- Before it gives a short signature, the library verifies it, with your message and the public key. If the key changed or the computation went wrong, you get `SHRINCS_INCONSISTENT_SECRET_KEY` and no signature.

The key itself is not in this program: store it encrypted. **Never make a new state for a key that has signed**, one that you find in a backup without its state for instance: it would start again at its first leaf. Such a key signs without a state only.

## Sign often

Each short signature makes the whole tree of the key again, which takes milliseconds. A program that signs often keeps the tree: `shrincs_keep_trees`, once, when it starts, then `shrincs_sign_stateful_with_help` in the place of `shrincs_sign_stateful`. A signature then takes microseconds, and its bytes are the same. The tree is not secret: 17,392 bytes for the key above, in memory that you give. A balanced key deeper than 16 has too large a tree, and it cannot be kept. If the tree changes in memory, the signature does not lead to the root of the key: you do not get it, and its leaf is lost. The [README of the library](https://github.com/bitcoin-2050/shrincs) has the example.
