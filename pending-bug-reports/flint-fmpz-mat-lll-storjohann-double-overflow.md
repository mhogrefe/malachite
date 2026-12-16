# FLINT: `fmpz_mat_lll_storjohann` crashes when the Gram determinants do not fit in a double

**Status:** pending, not yet reported upstream.
**Affects:** FLINT 3.7.0-dev (commit `feb6bcc66f4b770fc337719bb2348449044081d1`, 2026-11-23), and
every version with this function since its code computes the modulus the same way.
**Found by:** porting `fmpz_mat_lll_storjohann` to Malachite, 2026-12-16, and confirmed by
running FLINT.

## Summary

`fmpz_mat_lll_storjohann` (`src/fmpz_mat/lll_storjohann.c`) computes Storjohann's modulus `M` in
double precision:

```c
e = 2 * ceil(sqrt(n * fmpz_get_d(fmpq_numref(max)) / fmpz_get_d(fmpq_denref(max)))) + 1;
fmpz_set_d(M, e);
```

Here `max` is $$n$$ times the largest squared Gram–Schmidt length, a fraction whose numerator and
denominator are Gram determinants of leading rows of the input. When either of them is at least
$$2^{1024}$$, `fmpz_get_d` returns an infinity, `e` becomes an infinity or a NaN, and
`fmpz_set_d` passes it to GMP's `mpz_set_d`, which raises `SIGFPE`. The Gram determinants grow
with the product of the squared row lengths, so this happens for small, ordinary inputs: a
$$1 \times 1$$ matrix with entry $$2^{512}$$, or a $$6 \times 8$$ matrix with 231-bit entries.

FLINT's test (`t-lll_storjohann.c`) only uses `fmpz_mat_randajtai` with $$\alpha = 0.5$$ and at
most 9 rows, whose Gram determinants stay small.

## Reproduction

```c
#include <stdlib.h>
#include <flint/flint.h>
#include <flint/fmpz_mat.h>
#include <flint/fmpq.h>

int main(void)
{
    fmpq_t delta, eta;
    fmpz_mat_t A;
    fmpq_init(delta);
    fmpq_init(eta);
    fmpq_set_si(delta, 3, 4);
    fmpq_set_si(eta, 1, 2);
    fmpz_mat_init(A, 1, 1);
    fmpz_one(fmpz_mat_entry(A, 0, 0));
    fmpz_mul_2exp(fmpz_mat_entry(A, 0, 0), fmpz_mat_entry(A, 0, 0), 512);
    fmpz_mat_lll_storjohann(A, delta, eta); /* SIGFPE */
    flint_printf("ok\n");
    return 0;
}
```

With the exponent 511 instead of 512 the program prints `ok`.

## Suggested fix

Compute the modulus exactly. Its only role is to be at least Storjohann's bound, and the value
need not match the double computation: in an experiment with 3190 random full-rank inputs, the
output of the function was identical with $$M$$, $$M + 2$$, $$M - 2$$, and $$3M$$. For example,
with `max` $$= p/q$$,

$$
M = 2 \left\lceil \sqrt{\lceil n p / q \rceil} \right\rceil + 1,
$$

computed with `fmpz_cdiv_q` and `fmpz_sqrtrem` (adding 1 to the square root when the remainder is
nonzero), equals $$2\lceil\sqrt{np/q}\rceil + 1$$ exactly and cannot overflow. Malachite's port
computes it this way.
