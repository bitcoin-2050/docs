/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

/* Every first byte, which says the kind of the signature, with many lengths. */
#define main page_main
#include <shrincs_errors_1.c>
#undef main
#include "check.h"

int main(void) {
    CHECK(page_main() == EXIT_SUCCESS);
    CHECK(!explain(NULL, 0));

    static unsigned char bytes[SHRINCS_SIGNATURE_MAX_BYTES + 1];
    for (unsigned first = 0; first < 256; first++) {
        bytes[0] = (unsigned char)first;
        for (size_t length = 1; length < 548; length += 91) {
            unsigned char *exact = exact_copy(bytes, length);
            CHECK(!explain(exact, length));
            free(exact);
        }
        CHECK(!explain(bytes, sizeof(bytes)));
    }
    return EXIT_SUCCESS;
}
