# MPC: `mpc_exp` returns 0 for an underflowing part when rounding away from zero

**Status:** pending, not yet reported upstream.
**Affects:** reproduced by running MPC 1.4.1 (through Rust bindings).
**Found by:** comparing Malachite's complex exponential with MPC, 2026-12-25.

## Summary

When a part of the result underflows and its rounding mode is "away from zero" (`A`, that is,
`MPFR_RNDA`), `mpc_exp` returns 0 with a ternary value that says that the result was rounded toward
zero. It should return the least positive number, or its opposite, as it does for the equivalent
directed mode (`U` for a positive part and `D` for a negative one).

The cause is this macro in `src/mpc-impl.h`, which `mpc_fix_zero` in `src/sin_cos.c` uses. It leaves
out `MPFR_RNDA`, which was added as a rounding mode for complex numbers in MPC 1.3.0:

```c
#define MPC_IS_LIKE_RNDA(rnd, sgn) \
  ((sgn<0 && rnd==MPFR_RNDD) || (sgn>0 && rnd==MPFR_RNDU))
```

`MPC_IS_LIKE_RNDZ`, just above it, does include `MPFR_RNDZ`.

## Reproduction

With the default exponent range, the real part of exp(-5 * 2^70 + 2^-60 i), rounded with `MPC_RNDAA`, is
0 with a negative ternary value. The correct result is 2^(emin-1), with a positive ternary value.

`mpc_sin_cos` uses the same function, and so may be affected; this was not checked.

## Suggested fix

```c
#define MPC_IS_LIKE_RNDA(rnd, sgn) \
  ((rnd==MPFR_RNDA) || (sgn<0 && rnd==MPFR_RNDD) || (sgn>0 && rnd==MPFR_RNDU))
```
