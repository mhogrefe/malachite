# FLINT: the `fmpz_lll` functions crash on a matrix with no rows

**Status:** pending, not yet reported upstream.
**Affects:** FLINT 3.7.0-dev (commit `feb6bcc66f4b770fc337719bb2348449044081d1`, 2026-11-23).
**Found by:** the oracle test of Malachite's LLL reduction with removal, 2026-12-21, and confirmed
by running FLINT.

## Summary

`fmpz_lll`, `fmpz_lll_with_removal`, `fmpz_lll_wrapper`, `fmpz_lll_with_removal_ulll`, and
`fmpz_lll_d` all crash with a segmentation fault when the basis has no rows, for example a
$$0 \times 0$$ or $$0 \times 3$$ matrix. A matrix with rows but no columns, such as
$$2 \times 0$$, is handled.

They all reach `_fmpz_lll_d` (`src/fmpz_lll/lll_d.c`), whose search for the leading zero rows is a
`do`/`while` loop that reads row 0 before comparing the row index with the number of rows `d`:

```c
i = 0;

do
{
    d_mat_entry(A->appSP, i, i) = _d_vec_norm(appB->rows[i], n);
} while ((d_mat_entry(A->appSP, i, i) <= 0.0) && (++i < d));
```

With `d` equal to 0, `appB` and `A->appSP` have no rows. The multiprecision version in
`src/fmpz_lll/lll_mpf.c` has the same loop.

## Reproduction

```c
#include <stdio.h>
#include <flint/fmpz_lll.h>
#include <flint/fmpz_mat.h>

int main(void)
{
    fmpz_mat_t A;
    fmpz_lll_t fl;
    fmpz_mat_init(A, 0, 3);
    fmpz_lll_context_init(fl, 0.99, 0.51, Z_BASIS, APPROX);
    fmpz_lll(A, NULL, fl); /* segmentation fault */
    printf("ok\n");
    fmpz_mat_clear(A);
    return 0;
}
```

## Suggested fix

Return at once when `d` is 0, in `_fmpz_lll_d` and in `fmpz_lll_mpf2_with_removal` (a matrix with
no rows is reduced, and nothing is removed), or test `i < d` before reading row `i`.
