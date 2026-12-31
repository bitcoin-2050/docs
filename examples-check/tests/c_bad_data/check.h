/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

/* For the programs of this directory: each includes an example of the guide, whose `main` gets another
 * name, then calls its functions with bad data. */
#ifndef CHECK_H
#define CHECK_H

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

/* Leaves the program, with the place of what is not as expected. */
#define CHECK(condition)                                                        \
    do {                                                                        \
        if (!(condition)) {                                                     \
            fprintf(stderr, "%s:%d: %s\n", __FILE__, __LINE__, #condition);     \
            exit(EXIT_FAILURE);                                                 \
        }                                                                       \
    } while (0)

/* A copy that ends where the data ends, so that a read one byte too far is seen. */
static inline unsigned char *exact_copy(const unsigned char *bytes, size_t length) {
    unsigned char *copy = malloc(length > 0 ? length : 1);
    CHECK(copy != NULL);
    if (length > 0) {
        memcpy(copy, bytes, length);
    }
    return copy;
}

#endif
