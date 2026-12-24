# MPC: `mpc_mul` by a real number can give an underflowing part the wrong sign of zero

**Status:** pending, not yet reported upstream.
**Affects:** reproduced by running MPC 1.3.1; the same code is in the source of MPC 1.4.1, which was
read but not run.
**Found by:** reading `src/mul.c` while implementing complex multiplication for Malachite, 2026-12-24.

## Summary

When a factor has a zero imaginary part, `mpc_mul` calls `mul_real`, which multiplies by the real part
and then corrects the signs of zeros in the result:

```c
if (mpfr_zero_p (mpc_realref (z)))
   mpfr_setsign (mpc_realref (z), mpc_realref (z), MPC_RND_RE(rnd) == MPFR_RNDD
                  || (xrs != yrs && xis == yis), MPFR_RNDN);
```

The correction is right when the part is exactly zero. But the part can also be zero because a nonzero
value underflowed, and then the zero should keep the sign of that value, as in MPFR. The code for the
imaginary part has the same structure.

## Reproduction

With `MPC_RNDNN`, on MPC 1.3.1, let x = (-2^(emin + 10), -1) and y = (2^(-100), +0). The real part of
the product is -2^(emin - 90), which underflows. The result has real part +0; -0 is expected. The
inexact flag of the real part is correct.

## Suggested fix

Only correct the sign of a part when the corresponding product was exact, that is, when its inexact
flag is 0.

## The same problem in `mpc_div`

`mpc_div_real` and `mpc_div_imag`, in `src/div.c`, correct the signs of zeros in the same way after
dividing by a value with a zero part, with the same problem. This was reproduced by running MPC 1.4.1
(built by gmp-mpfr-sys 1.7.1), with emin = -1073741823 and `MPC_RNDNN`: for
x = (-6 * 2^-536870990, -2^-536870975) and y = (3 * 2^536870908, +0), the imaginary part of x / y is a
negative number that underflows. The result has imaginary part +0, with a positive inexact flag; -0 is
expected.
