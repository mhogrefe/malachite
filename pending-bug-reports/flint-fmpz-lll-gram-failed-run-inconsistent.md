# FLINT: a failed `fmpz_lll_d` on a Gram matrix leaves it inconsistent with the transformation

**Status:** pending, not yet reported upstream.
**Affects:** FLINT 3.7.0-dev (commit `feb6bcc66f4b770fc337719bb2348449044081d1`, 2026-11-23).
**Found by:** testing Malachite's port of the double-precision $$L^2$$ algorithm for Gram matrices,
2026-12-22, and confirmed by running FLINT.

## Summary

With the `GRAM` representation, `fmpz_lll_d` updates the Gram matrix `B` exactly as it applies row
operations to `U`, so that, starting from the identity, `B` stays equal to $$U G U^T$$, where
$$G$$ is the input. When the run fails (returns $$-1$$), this no longer holds: `B` can differ from
$$U G U^T$$, in entries of dozens of digits.

The failures seen happen on Gram matrices of linearly dependent vectors. When the floating-point
data make a vector look like a zero vector, it is moved to the front and counted among the
`zeros`; the later exact updates of the Gram matrix in `fmpz_lll_check_babai` run only over the
indices after `zeros`, so its scalar products with the vectors that are size-reduced afterwards
are not updated, although its row of `U` is still a nonzero combination.

The wrappers (`fmpz_lll_wrapper` and `fmpz_lll_wrapper_with_removal_knapsack`) then continue from
the inconsistent `B` with the multiprecision strategy, so the matrix that it reduces is not the
Gram matrix of the basis that `U` describes.

## Reproduction

Compute, with `fmpz_mat_gram`, the Gram matrix $$G$$ of the five rows

```
-32768 32767 -4294967295
-1725436586697640936382645184579853848367519317000882693980458407956479 -147573987774044307456 -38029518006846882044901096194047
-511 5191663033385829241281507904978944 75557863866651811774463
127 511 -1048575
-26379697520639 -256 39314267653867740761377734656
```

and reduce a copy `B` of it with `fmpz_lll_d`, $$\delta = 0.75$$, $$\eta = 0.5$$, `GRAM`, `EXACT`,
and `U` initialized to the identity. The call returns $$-1$$, and afterwards
`fmpz_mat_equal(B, U G U^T)` is false. A Gram matrix of seven rows of three columns behaves the
same way with $$\delta = 0.3$$, $$\eta = 0.5$$.

## Suggested fix

Keep updating the Gram matrix for vectors counted among the `zeros`, or check that such a vector's
diagonal entry really is 0 before counting it; or have the wrappers restart the next strategy from
a copy of the input, as Malachite does.
