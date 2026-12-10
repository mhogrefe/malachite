# FLINT: `n_ll_factor_ecm` negates the curve inverse modulo a destroyed copy of `n`

**Status:** pending, not yet reported upstream.
**Affects:** FLINT 3.7.0-dev, commit `feb6bcc66f4b770fc337719bb2348449044081d1` (2026-11-23):
`n_ll_factor_ecm` (`src/ulong_extras/ll_factor_ecm.c`), new in 3.7.
**Found by:** the Malachite oracle (`oracle-test`, mode `n_ll_factor_ecm`), 2026-12-08.

## Summary

When `n_ll_factor_ecm` selects a curve, it inverts the curve's denominator with
`_flint_mpn_gcdext_inplace`, which overwrites both of its inputs. When the cofactor comes out
negative (about half of all curves), FLINT then reduces it with `flint_mpn_negmod_n(sv, sv, nvec,
2)`, using the overwritten `nvec` instead of `n`. The resulting "inverse" is wrong, so the curve
parameter `a24` is wrong, and ECM runs on a different curve from the one the seed selects.

Any factor it reports is still a true divisor of `n`, since it comes from a gcd with `n`, so
`fmpz_factor` remains correct. But the curves differ from the intended Suyama curves, so the
factors found, and whether one is found at all, differ from a correct implementation.

## Reproduction

```c
#include <stdio.h>
#include <flint/flint.h>
#include <flint/ulong_extras.h>

int main(void)
{
    /* n = 166153499473114484112975882535043071
         = 21219794282900408664537943 * 7830118297
         = 2590623157477769340073 * 64136498970727 */
    ulong nhi = 0, nlo = 0, f[2];
    for (const char * c = "166153499473114484112975882535043071"; *c; c++)
    {
        unsigned __int128 v = ((unsigned __int128) nhi << 64 | nlo) * 10 + (ulong) (*c - '0');
        nhi = (ulong) (v >> 64);
        nlo = (ulong) v;
    }
    flint_rand_t state;
    flint_rand_init(state);
    int r = n_ll_factor_ecm(f, nhi, nlo, 1, 1000, 100000, state);
    flint_rand_clear(state);
    unsigned __int128 v = (unsigned __int128) f[1] << 64 | f[0];
    printf("%d %llu * 2^64 + %llu\n", r, (unsigned long long) (v >> 64),
           (unsigned long long) v);
    return 0;
}
```

With one curve, `B1 = 1000`, and `B2 = 100000`, FLINT returns the factor
`2590623157477769340073`. With the inverse computed correctly (and everything else unchanged,
including the random state), the same curve finds `21219794282900408664537943`.

## Cause

```c
ulong dord[2], nvec[2], tmp[2], one_ord[2], g[4], sv[4];
...
nvec[0] = M->n0; nvec[1] = M->n1;
tmp[0] = dord[0]; tmp[1] = dord[1];

gsize = _flint_mpn_gcdext_inplace(g, sv, &ssize, tmp, 2, nvec, 2);
...
flint_mpn_zero(sv + FLINT_ABS(ssize), 2 - FLINT_ABS(ssize));
if (ssize < 0)
    flint_mpn_negmod_n(sv, sv, nvec, 2);
```

Like `mpn_gcdext`, `_flint_mpn_gcdext_inplace` destroys both operands, so `nvec` no longer holds
`n` when `flint_mpn_negmod_n` uses it. On the input above the negation yields `2^128 - |s|`
rather than `n - |s|`.

Separately, `tmp` has 2 limbs, but `mpn_gcdext` (and, as far as I can tell, the in-place
variant) requires the first operand to have room for `an + 1` limbs, here 3.

## Possible fix

Reload `nvec` from `M->n0` and `M->n1` (or keep a separate copy of `n`) before calling
`flint_mpn_negmod_n`, and give `tmp` (and, if required, `nvec`) the extra limb that the gcdext
contract asks for.

## Malachite side

Malachite's `u128_factor_ecm` (a port of `n_ll_factor_ecm`) computes the inverse with the correct
modulus. The oracle compares it against `oracle-test/oracle/ll_factor_ecm_fixed.c`, a copy of
FLINT's function with `nvec` restored, a 3-limb `tmp`, and the negation done by hand.
