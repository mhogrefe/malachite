# MPC: `mpc_log` returns a wrong real part when |z| is close to 1

**Status:** pending, not yet reported upstream.
**Affects:** reproduced by running MPC 1.4.1 (through Rust bindings).
**Found by:** comparing Malachite's complex logarithm with MPC, 2026-12-25.

## Summary

When |z| is close to 1, the real part of `mpc_log` is often not correctly rounded. When the parts of z have
many more bits than the result, it can be wrong by many orders of magnitude, or have the wrong sign.
Sometimes the value is right but the ternary value is wrong. The imaginary part is correct.

In a comparison using random inputs, including many near the unit circle, 9,840 real parts were wrong, and
for 84 more only the ternary value was wrong. In each case, the logarithm of the exact |z|^2, computed with
MPFR at 4000 bits, was used to decide which result was right.

`mpc_log2` and `mpc_log10` have the same problem. With 12,000 random inputs in each of 13 regions, 6,799 of their real
parts were wrong, all of them for |z| close to 1, and for 20 more only the ternary value was wrong. The
logarithms were again checked with MPFR at 4000 bits (2026-12-26).

## Reproduction

Rounding is `MPC_RNDNN`, and the exponent range is the default one.

| z | Precision | `mpc_log`, real part | Correct |
|---|---|---|---|
| (116 + 229i) / 2^8 | 5 | 2.68555e-3 | 2.80762e-3 |
| (52 + 509i) / 2^9 | 5 | -7.01904e-4 | -6.71387e-4 |
| (53 + 509i) / 2^9 | 10 | -4.84943e-4 | -4.84467e-4 |

The first can be checked by hand: |z|^2 = 1 + 361/65536, so ln|z| = 0.00274664..., which is 22.5003 units in
the last place at 5 bits, and rounds to 23 units.

Of the numbers (i + ji) / 2^12 that are closest to the unit circle, 91 of 28,960 results were wrong, at
precisions of 2, 5, 10, 24, and 53 bits. Some of these errors are at 53 bits.

With longer inputs, the error can be much larger:

| z | Precision and rounding | `mpc_log`, real part | Exact |
|---|---|---|---|
| -8289953824306667 / 2^56 - 8947392710419272i / 2^53 | 2, `MPFR_RNDA` | -1.5e-5 | 3.906e-17 |
| 5434121613882315 / 2^57 - 9000793748944287i / 2^53 | 1, `MPFR_RNDU` | -1.5e-5 | -5.113e-17 |

## Cause

At least part of the problem is in the second algorithm in `src/log.c`, which computes log|x| + log(1 +
(y/x)^2)/2:

```c
mpfr_abs (w, x, MPFR_RNDN); /* exact */
mpfr_log (w, w, MPFR_RNDN); /* error 0.5 ulp */
```

`w` has the working precision, so the first line is not exact if x has more bits than that. If |x| is close
to 1, the error in x is large compared with log|x|, and the error bound doesn't account for it.

That doesn't explain the first table, where the inputs have at most 10 bits and the working precision is at
least 12. The cause of those errors was not determined.

## Suggested fix

Taking the logarithm of x directly, as in `mpfr_log (w, x, MPFR_RNDN)` after handling the sign of x, would
avoid the inexact copy. The error analysis for the sum should also be checked, because of the first table.
