/* Copyright 2026 Mounir R'Quiba
 * SPDX-License-Identifier: Apache-2.0 */

/* Shapes that do not exist, and the numbers of the table of the page. */
#define main page_main
#include <shrincs_shape_1.c>
#undef main
#include "check.h"

#define ENOUGH 40

int main(void) {
    CHECK(page_main() == EXIT_SUCCESS);

    size_t sizes[ENOUGH];
    CHECK(sizes_of(sizes, 1, SHRINCS_SHAPE_UNBALANCED, 0) == 0);
    CHECK(sizes_of(sizes, 1, SHRINCS_SHAPE_BALANCED, 0) == 0);
    CHECK(sizes_of(sizes, 1, SHRINCS_SHAPE_BALANCED, 33) == 0);
    CHECK(sizes_of(sizes, 1, 2, 5) == 0);

    /* Depth + 1, or 2 to the power of the depth. */
    CHECK(sizes_of(sizes, ENOUGH, SHRINCS_SHAPE_UNBALANCED, 9) == 10);
    CHECK(sizes[0] == 548);
    for (size_t place = 1; place < 9; place++) {
        CHECK(sizes[place] >= sizes[place - 1] + 16 && sizes[place] <= sizes[place - 1] + 17);
    }
    CHECK(sizes_of(sizes, ENOUGH, SHRINCS_SHAPE_BALANCED, 3) == 8);
    CHECK(sizes[0] == sizes[7]);
    return EXIT_SUCCESS;
}
