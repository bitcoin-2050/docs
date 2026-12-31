/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

#define main page_main
#include <p521_schnorr_errors_1.c>
#undef main
#include "check.h"

int main(void) {
    CHECK(page_main() == EXIT_SUCCESS);

    unsigned char bytes[P521_SCHNORR_PUBLIC_KEY_BYTES + 1];
    memset(bytes, 0xff, sizeof(bytes));
    for (size_t length = 0; length <= sizeof(bytes); length++) {
        unsigned char *exact = exact_copy(bytes, length);
        CHECK(!explain_key(exact, length));
        free(exact);
    }
    return EXIT_SUCCESS;
}
