# MPC: `mpc_sqr` returns NaN for an infinity with a NaN part

**Status:** pending, not yet reported upstream.
**Affects:** reproduced by running MPC 1.3.1; the same code is in the source of MPC 1.4.1, which was
read but not run.
**Found by:** reading `src/sqr.c` while implementing complex squaring for Malachite, 2026-12-24.

## Summary

In C99 Annex G, a complex number with an infinite part is an infinity, even if its other part is NaN,
and the product of two infinities is an infinity. `mpc_mul` follows this, but `mpc_sqr` sets both
parts to NaN as soon as either part of its argument is NaN:

```c
if (!mpc_fin_p (op)) {
   if (mpfr_nan_p (mpc_realref (op)) || mpfr_nan_p (mpc_imagref (op))) {
      mpfr_set_nan (mpc_realref (rop));
      mpfr_set_nan (mpc_imagref (rop));
   }
```

So `mpc_sqr (z, x)` and `mpc_mul (z, x, x)` differ.

## Reproduction

At 53 bits, with `MPC_RNDNN`, on MPC 1.3.1:

| x | `mpc_sqr (z, x)` | `mpc_mul (z, x, x)` |
| --- | --- | --- |
| (inf, nan) | (nan, nan) | (inf, nan) |
| (-inf, nan) | (nan, nan) | (inf, nan) |
| (nan, inf) | (nan, nan) | (-inf, nan) |
| (nan, -inf) | (nan, nan) | (-inf, nan) |

These are the only differences when each part is one of inf, -inf, nan, 0, -0, 1, and -1.

## Suggested fix

Return NaN in both parts only if neither part is infinite. If one part is infinite and the other is
NaN, set the real part to +inf or -inf, depending on whether the infinite part is the real or the
imaginary one, and the imaginary part to NaN.
