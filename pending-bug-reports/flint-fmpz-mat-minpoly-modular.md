# FLINT: `fmpz_mat_minpoly` can return a wrong polynomial, sometimes not monic

**Status:** pending, not yet reported upstream.
**Affects:** FLINT 3.6.0 (commit `8d5454b96761fafe4d5a9da76a369a602f500f49`) and 3.7.0-dev
(commit `feb6bcc66f4b770fc337719bb2348449044081d1`, 2026-11-23).
**Found by:** porting `_fmpz_mat_minpoly_modular` to Malachite, 2026-12-14, and confirmed by
running FLINT.

## Summary

`fmpz_mat_minpoly` calls `_fmpz_mat_minpoly_modular` (`src/fmpz_mat/minpoly_modular.c`). That
function computes the minimal polynomial modulo word-sized primes, starting just above 2^63,
and recovers it by the Chinese remainder theorem. Three defects in it can each give a wrong
result:

1. The bound on the spectral radius can be far too small, so the loop stops before the product
   of the primes exceeds the coefficients.
2. The degree from the first prime is never recorded, so a prime modulo which the degree drops
   is never detected, and its residues are combined with the others.
3. When the loop ends right after a skipped prime, the length of that prime's polynomial is
   returned.

All three are easy to trigger with a 2 by 2 matrix.

## Reproduction

```c
#include <flint/fmpz.h>
#include <flint/fmpz_mat.h>
#include <flint/fmpz_poly.h>

static void
show(slong i, slong j, const char * s)
{
    fmpz_mat_t A;
    fmpz_poly_t p;
    fmpz_mat_init(A, 2, 2);
    fmpz_poly_init(p);
    fmpz_set_str(fmpz_mat_entry(A, i, j), s, 10);
    fmpz_mat_minpoly(p, A);
    flint_printf("A[%wd][%wd] = %s: ", i, j, s);
    fmpz_poly_print_pretty(p, "x");
    flint_printf("\n");
    fmpz_mat_clear(A);
    fmpz_poly_clear(p);
}

int main(void)
{
    /* 2^100; the minimal polynomial is x^2 - 2^100 x */
    show(0, 0, "1267650600228229401496703205376");
    /* the first and second primes above 2^63, and their product */
    show(1, 1, "9223372036854775837");
    show(1, 1, "9223372036854775907");
    show(1, 1, "85070591730234617046435272575353359159");
    return 0;
}
```

Each matrix has a single nonzero element c, and its minimal polynomial is x^2 - c x. The output
is the same with 3.6.0 and 3.7.0-dev (long coefficients shortened here):

```
A[0][0] = 1267650600228229401496703205376: x^2+3985729650688*x
A[1][1] = 9223372036854775837: -10577451231547594544042191747044420729150952766504457522448005667402664614217554078867974820965*x^2+10577451231547594544042191747...*x
A[1][1] = 9223372036854775907: 6168133850430748938619629857028822332379059714910301792618792620385891840634801731238510899013*x^2-6168133850430748938619629857028...*x
A[1][1] = 85070591730234617046435272575353359159: 587197294265987993770404747975583719214783499488931122802429623989606911815812893606330273690053056774144699852...*x^2-...*x
```

`fmpz_mat_charpoly` gives the right answer for all four matrices, x^2 - c x, which here is also
the minimal polynomial.

## Causes

### 1. The bound in `_fmpz_mat_bound_ovals_of_cassini`

The function bounds the spectral radius of B = |A|^T |A| by max_i b_ii + sqrt(r r'), where r_i is
the sum of the off-diagonal elements of row i of B, and r, r' are the two largest r_i. It computes
the row sums of B correctly (`v1` and `v2`), but then computes b_ii as

```c
for (j = 1; j < n; j++)
   fmpz_addmul(t, fmpz_mat_entry(op, i, j), fmpz_mat_entry(op, i, j));
```

which is the sum of the squares of row i of A, skipping column 0. The diagonal element of B is
the sum of the squares of column i of A, b_ii = sum_j a_ji^2. With the wrong value, `q` can be too
small and each r_i = (row sum) - t too large, and the bound can fall below the spectral radius.
For the first matrix above, t = 0 for both rows, r = (2^200, 0), and the bound is
0 + sqrt(2^200 * 0) = 0, which is then raised to 1. `_fmpz_mat_minpoly_bound_bits` turns that into
a 2-bit bound, so the loop stops after one prime, and the coefficient -2^100 comes back reduced
modulo that prime.

Fix: sum `fmpz_mat_entry(op, j, i)` squared over all j, from 0.

### 2. `oldlen` is never set from the first prime

```c
if (oldlen != 0 && len > oldlen)
{
   /* all previous primes were bad, discard */
   ...
   oldlen = len;
   ...
} else if (len < oldlen)
{
   /* this prime was bad, skip */
   ...
   continue;
}
```

`oldlen` starts at 0 and is assigned only in the first branch, which requires `oldlen != 0`, so it
stays 0. Neither branch ever runs, and every prime's polynomial is combined by `_fmpz_poly_CRT_ui`,
whatever its degree. For the second matrix, the first prime p divides c, so the matrix is 0 modulo
p and the polynomial is x; combining it with x^2 - c x modulo the next primes gives the non-monic
result above. The third matrix is the same with the second prime, and the fourth with both.

Fix: set `oldlen = len` whenever `len > oldlen`, discarding the earlier primes only when `oldlen`
was nonzero.

### 3. The returned length after a skipped prime

`len` is set from each prime's polynomial before the comparison, so if a prime is skipped and
`fmpz_bits(m) > bound` then ends the loop, the function returns that prime's smaller length. With
the second fix this can happen, so the length to return is `oldlen`.

## Notes

Once the coefficients stop changing, the function checks that the result annihilates every
generator vector before stopping early, and that check is sound. The early exit is never wrong;
the defects are in the bound, which ends the loop without any check, and in the bookkeeping that
decides which primes to combine. Malachite's port fixes all three and keeps FLINT's algorithm
otherwise. Its oracle checks Malachite's result against the definition of the minimal polynomial
(monic, p(A) = 0, and (p/q)(A) != 0 for each irreducible factor q of p), since
`fmpz_mat_minpoly` can't serve as the reference.
