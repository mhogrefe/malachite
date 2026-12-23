# FLINT: `fmpz_lll_check_babai_heuristic` writes past its multiplier vector for a Gram matrix

**Status:** pending, not yet reported upstream; found by reading the source, not yet confirmed with
a memory checker.
**Affects:** FLINT 3.7.0-dev (commit `feb6bcc66f4b770fc337719bb2348449044081d1`, 2026-11-23).
**Found by:** porting the multiprecision $$L^2$$ algorithm for Gram matrices to Malachite,
2026-12-22.

## Summary

In `src/fmpz_lll/check_babai_heuristic.c`, the branch for an exact Gram matrix (used for the
`GRAM` representation and for a basis with the `EXACT` Gram type) collects the multipliers of a
size-reduction round in a vector allocated with `kappa - 1 - zeros` entries:

```c
x = _fmpz_vec_init(kappa - 1 - zeros);
for (j = kappa - 1; j > zeros; j--)
{
    ...
    fmpz_one(x + j);   /* or fmpz_set_si(x + j, -1), or gr_get_fmpz(x + j, ...) */
```

and the update of the Gram matrix that follows reads `x + i` and `x + j` for indices from
`zeros + 1` to `kappa - 1`. The vector is indexed by `j` itself, but it has room only for indices
up to `kappa - 2 - zeros`. With no zero vectors (`zeros` equal to $$-1$$) the two agree; with at
least one zero vector, the accesses with the largest indices fall past the end of the vector. The
double-precision branch in `src/fmpz_lll/lll_check_babai.c` indexes the same vector correctly, by
`j - zeros - 1`.

## Reproduction (to be confirmed)

Calling `fmpz_lll_mpf` with the `GRAM` representation on a Gram matrix with a leading zero vector
and a vector to size-reduce, such as
$$\begin{pmatrix} 0 & 0 & 0 \\ 0 & 1 & 3 \\ 0 & 3 & 10 \end{pmatrix}$$, should write `x + 1` into
a vector of one entry when it size-reduces the third vector against the second. A build with
AddressSanitizer, or a run under Valgrind, should report it.

## Suggested fix

Index the vector by `j - zeros - 1` throughout the branch, as the double-precision version does,
or allocate it with `kappa` entries.
