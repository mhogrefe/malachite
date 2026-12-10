# FLINT: `n_factor_ecm` selects the wrong curve for n >= 2^63 (`mpn_lshift` by 0)

**Status:** pending, not yet reported upstream.
**Affects:** FLINT 3.7.0-dev, commit `feb6bcc66f4b770fc337719bb2348449044081d1` (2026-11-23):
`n_factor_ecm_select_curve` (`src/ulong_extras/factor_ecm.c`), and through it `n_factor_ecm`
and `fmpz_factor_ecm` on one-limb inputs. Observed on arm64 (Apple silicon).
**Found by:** the Malachite oracle (`oracle-test`, mode `fmpz_factor_ecm`), 2026-12-09.

## Summary

`n_factor_ecm` works with `n` shifted left by `normbits = flint_clz(n)`. After inverting the
curve's denominator, `n_factor_ecm_select_curve` converts the inverse back with

```c
a[1] = UWORD(0);
a[0] = u;
mpn_lshift(a, a, 2, n_ecm_inf->normbits);       /* shifting back right */
hi = a[1];
lo = a[0];
u = n_ll_mod_preinv(hi, lo, n, n_ecm_inf->ninv);
```

For `n >= 2^63`, `normbits` is 0, and GMP documents `mpn_lshift` only for shift counts from 1 to
`GMP_NUMB_BITS - 1`. On arm64 the call with a count of 0 leaves both limbs equal to `u`, so FLINT
uses `(u 2^64 + u) mod n` instead of `u`, and ECM runs on a different curve from the one the seed
selects. Factors found are still true divisors, but whether one is found, and which, differs.

## Reproduction

```c
#include <stdio.h>
#include <flint/flint.h>
#include <flint/ulong_extras.h>

int main(void)
{
    /* n = 18446182223267758051 = 97510331 * 189171568121 >= 2^63 */
    ulong n = UWORD(18446182223267758051), f = 0;
    flint_rand_t state;
    flint_rand_init(state);
    int r = n_factor_ecm(&f, 1, 1000, 100000, state, n);
    flint_rand_clear(state);
    printf("%d %lu\n", r, (unsigned long) f);
    return 0;
}
```

On arm64 this prints `0 1`: the curve finds nothing. With the shift skipped when `normbits` is 0
(and everything else unchanged, including the random state), the same curve finds `97510331` in
stage 2.

## Possible fix

Guard the shift, as `fmpz_factor_ecm` already does for its own (`if (normbits) ...`):

```c
a[1] = UWORD(0);
a[0] = u;
if (n_ecm_inf->normbits)
    mpn_lshift(a, a, 2, n_ecm_inf->normbits);
```

or compute the two limbs with plain shifts, `hi = u >> (FLINT_BITS - normbits)` (0 when
`normbits` is 0) and `lo = u << normbits`.

## Malachite side

Malachite's `u64_factor_ecm` computes the inverse directly and finds `97510331` here. The oracle
compares it against `oracle-test/oracle/factor_ecm_fixed.c`, a copy of FLINT's `n_factor_ecm`
whose curve selection shifts by hand.
