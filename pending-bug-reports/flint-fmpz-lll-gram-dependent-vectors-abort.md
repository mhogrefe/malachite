# FLINT: `fmpz_lll` aborts on a Gram matrix of linearly dependent vectors

**Status:** pending, not yet reported upstream.
**Affects:** FLINT 3.7.0-dev (commit `feb6bcc66f4b770fc337719bb2348449044081d1`, 2026-11-23).
**Found by:** testing Malachite's LLL reduction of Gram matrices, 2026-12-22, and confirmed by
running FLINT.

## Summary

With the `GRAM` representation, `fmpz_lll` throws a "Divide by zero" exception (`fmpq_div`) when
the basis whose Gram matrix it is given is linearly dependent, even for the Gram matrix
$$\begin{pmatrix} 5 & 10 \\ 10 & 20 \end{pmatrix}$$ of the rows $$(1, 2)$$ and $$(2, 4)$$.

The reduction itself succeeds: `fmpz_lll_d` turns that matrix into
$$\begin{pmatrix} 0 & 0 \\ 0 & 5 \end{pmatrix}$$, with the zero vector first, as for a `Z_BASIS`
input. The wrapper then checks the result with `fmpz_lll_is_reduced`, which, when its
floating-point certificates are inconclusive, calls `fmpz_mat_is_reduced_gram`. That function
computes the Gram–Schmidt data with rational arithmetic and divides by the squared Gram–Schmidt
length of every vector, including a leading zero vector, whose length is 0. For a `Z_BASIS` input,
`fmpz_lll_is_reduced` strips leading zero rows before the exact test; for a `GRAM` input it does
not.

## Reproduction

```c
#include <stdio.h>
#include <flint/fmpz_lll.h>
#include <flint/fmpz_mat.h>

int main(void)
{
    fmpz_mat_t G;
    fmpz_lll_t fl;
    fmpz_mat_init(G, 2, 2);
    fmpz_set_ui(fmpz_mat_entry(G, 0, 0), 5);
    fmpz_set_ui(fmpz_mat_entry(G, 0, 1), 10);
    fmpz_set_ui(fmpz_mat_entry(G, 1, 0), 10);
    fmpz_set_ui(fmpz_mat_entry(G, 1, 1), 20);
    fmpz_lll_context_init(fl, 0.99, 0.51, GRAM, EXACT);
    fmpz_lll(G, NULL, fl); /* FLINT exception (Divide by zero): fmpq_div */
    printf("ok\n");
    fmpz_mat_clear(G);
    return 0;
}
```

Running `fmpz_lll_d` alone on the same matrix returns 0 and gives
$$\begin{pmatrix} 0 & 0 \\ 0 & 5 \end{pmatrix}$$; calling `fmpz_mat_is_reduced_gram` on that result
throws the same exception.

## Suggested fix

Skip leading zero vectors (leading zero diagonal elements) in the `GRAM` branches of
`fmpz_lll_is_reduced` and `fmpz_lll_is_reduced_with_removal`, as is done for leading zero rows of a
basis, or in `fmpz_mat_is_reduced_gram` and its removal form themselves.
