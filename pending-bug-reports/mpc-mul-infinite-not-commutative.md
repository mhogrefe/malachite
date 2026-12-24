# MPC: `mpc_mul` is not commutative for some infinite operands

**Status:** pending, not yet reported upstream.
**Affects:** reproduced by running MPC 1.3.1; the same line is in the source of MPC 1.4.1, which was
read but not run.
**Found by:** reading `src/mul.c` while designing complex floats for Malachite, 2026-12-23.

## Summary

In `mul_infinite` in `src/mul.c`, the branch for an infinite real part of `x` decides whether the
imaginary part of the product, `xr * yi + xi * yr`, is a difference of infinities. It tests whether
`xi` is infinite twice, and never tests `yr`:

```c
v = (   ...
     || (   (mpfr_inf_p (mpc_imagref (x)) || mpfr_inf_p (mpc_imagref (x)))
         && xrs*yis != xis*yrs)
     ? 0 : xrs * yis);
```

The corresponding test for the real part, `xr * yr - xi * yi`, checks `xi` and `yi`, so the second
operand here should be `mpc_realref (y)`. As it is, when `xr` and `yr` are infinite, `xi` is finite
and nonzero, and the two products have opposite signs, the result is an infinity whose sign depends
on the order of the operands, instead of NaN.

## Reproduction

At 53 bits, with `MPC_RNDNN`, on MPC 1.3.1:

| x | y | `mpc_mul (z, x, y)` | `mpc_mul (z, y, x)` | naive formula |
| --- | --- | --- | --- | --- |
| (inf, 1) | (-inf, 1) | (-inf, inf) | (-inf, -inf) | (-inf, nan) |
| (inf, 1) | (inf, -1) | (inf, -inf) | (inf, inf) | (inf, nan) |

C99 Annex G only replaces the naive result when both of its parts are NaN, which is not the case
here.

## Suggested fix

```c
(mpfr_inf_p (mpc_imagref (x)) || mpfr_inf_p (mpc_realref (y)))
```
