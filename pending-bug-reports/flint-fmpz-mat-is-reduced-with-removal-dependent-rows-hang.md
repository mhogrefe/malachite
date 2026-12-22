# FLINT: `fmpz_mat_is_reduced_with_removal` never returns for some linearly dependent rows

**Status:** pending, not yet reported upstream.
**Affects:** FLINT 3.7.0-dev (commit `feb6bcc66f4b770fc337719bb2348449044081d1`, 2026-11-23).
**Found by:** the oracle test of Malachite's `IsLllReducedWithRemoval`, 2026-12-21, and confirmed by
running FLINT.

## Summary

`fmpz_mat_is_reduced_with_removal` (`src/fmpz_mat/is_reduced_with_removal.c`) calls
`gr_mat_is_row_lll_reduced_with_removal_naive` at doubling precisions until the answer is not
`T_UNKNOWN`, switching to exact rational arithmetic once the precision passes a bound. The naive
test (`src/gr_mat/is_lll_reduced.c`) divides by the squared Gram–Schmidt length of each earlier row
to compute the coefficients $$\mu_{ij}$$. For linearly dependent rows, one of those lengths is 0,
the division fails, and the test returns `T_UNKNOWN` at every precision, including the exact one,
so the loop never ends.

This happens when a row with Gram–Schmidt length 0 passes its own checks and is followed by another
row. Without removal it cannot: a zero row fails the size reduction or Lovász's condition first.
With removal, a removed row is only checked against the bound, so a zero-length row passes when
`gs_B` is 0, and the next row then divides by its length.

## Reproduction

```c
#include <stdio.h>
#include <flint/fmpz.h>
#include <flint/fmpz_mat.h>

int main(void)
{
    fmpz_mat_t A;
    fmpz_t gs_B;
    fmpz_mat_init(A, 3, 2);
    fmpz_set_si(fmpz_mat_entry(A, 0, 0), 1);
    fmpz_set_si(fmpz_mat_entry(A, 0, 1), 2);
    fmpz_set_si(fmpz_mat_entry(A, 1, 0), 2);
    fmpz_set_si(fmpz_mat_entry(A, 1, 1), 4);
    fmpz_set_si(fmpz_mat_entry(A, 2, 0), 3);
    fmpz_set_si(fmpz_mat_entry(A, 2, 1), 7);
    fmpz_init(gs_B); /* 0 */
    /* never returns */
    printf("%d\n", fmpz_mat_is_reduced_with_removal(A, 0.99, 0.51, gs_B, 1));
    fmpz_mat_clear(A);
    fmpz_clear(gs_B);
    return 0;
}
```

## Suggested fix

In the naive test, return `T_FALSE` when a squared Gram–Schmidt length is exactly 0, which an exact
or ball comparison with 0 can decide, before dividing by it: a basis with a dependent row is not
reduced, and the documentation of the `_with_removal` forms requires the removed rows to have
squared Gram–Schmidt lengths greater than `gs_B`, which 0 is not. The same test also returns
`T_TRUE` for a matrix with at most one row without checking the bound, so that a single row shorter
than `gs_B` is accepted as removed.
