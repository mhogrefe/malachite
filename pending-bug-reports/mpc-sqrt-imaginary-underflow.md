# MPC: `mpc_sqrt` of a purely imaginary number is wrong at the bottom of the exponent range

**Status:** pending, not yet reported upstream.
**Affects:** reproduced by running MPC 1.3.1 (C program below) and MPC 1.4.1 (through Rust bindings).
**Found by:** comparing Malachite's complex square root with MPC, 2026-12-25.

## Summary

For a purely imaginary argument, `mpc_sqrt` in `src/sqrt.c` computes both parts as sqrt(y/2), and
halves y first:

```c
y[0] = mpc_imagref (b)[0];
/* If y/2 underflows, so does sqrt(y/2) */
mpfr_div_2ui (y, y, 1, MPFR_RNDN);
```

The comment is not right: when y/2 is just below the least positive number, sqrt(y/2) is far above it.
If the exponent of y is the least one, y/2 is rounded to the least positive number or to 0, and the
result is wrong. The ternary values can also be wrong, since they only describe the square root of the
rounded value.

## Reproduction

At 53 bits, with `MPC_RNDNN` and the default exponent range:

| argument | result | ternary values | correct parts |
| --- | --- | --- | --- |
| 3 * 2^(emin-2) i | 4.881152e-161614249 (both parts) | 0, 0 | 4.227202e-161614249 |
| 2^(emin-1) i | 0 (both parts) | 0, 0 | nonzero |

## Suggested fix

Widen the exponent range around this branch, as the general case already does, and check the range of
the results afterwards. (Underflow of sqrt(y/2) is then impossible.)
