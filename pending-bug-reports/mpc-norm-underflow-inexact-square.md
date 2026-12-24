# MPC: `mpc_norm` can round incorrectly when one of the squares underflows

**Status:** pending, not yet reported upstream.
**Affects:** reproduced by running MPC 1.4.1 (built by gmp-mpfr-sys 1.7.1).
**Found by:** comparing 1,000,000 results of `mpc_norm` with Malachite's `ComplexFloat` squared absolute
value, 2026-12-24. 96 of the 200,000 results where the squares are near the underflow threshold
differed, and none of the others.

## Summary

`mpc_norm` computes the two squares with a working precision a few bits above the target precision,
rounding down, and only switches to exact squares in its second pass. The first pass ends the loop if
`mpfr_can_round` succeeds. If one square underflowed in that pass, the code then rescales, on the
assumption stated in its comment:

```c
/* Now either both u and v are zero, or u is zero and v exact,
   or v is zero and u exact.
```

Neither square need be exact there, though:

- The square that did not underflow may have been rounded down to the working precision in the first
  pass. The rescaling branch only scales it.
- The square that underflowed is recomputed from the scaled input, "exactly" according to the comment,
  but `u` and `v` still have the first pass's precision, so the scaled input and its square may both be
  rounded.

So the final rounding can start from an inexact sum. The result can be wrong by one ulp, and the inexact
flag can be wrong even when the value is right.

## Reproduction

With the exponent range set to emin = -1073741823 and emax = 1073741823:

- a = 232331705178 * 2^-536870948, b = 25981413 * 2^-536870937, target precision 3. In units of the
  least positive value, 2^-1073741824, the norm is 12.0298...
  - `MPFR_RNDU`: the result is 12; 14 is expected.
  - `MPFR_RNDD`: the result is 10; 12 is expected.
- a = 9510 * 2^-536870926, b = 7225166226 * 2^-536870943, target precision 8. In the same units, the norm
  is 11.65664..., and the neighboring 8-bit values are 11.625 and 11.6875.
  - `MPFR_RNDN`: the result is 11.625; 11.6875 is expected.
- a = 297413841899621550 * 2^-536870971, b = 156 * 2^-536870919, target precision 4.
  - `MPFR_RNDD`: the value, 1.75 in the same units, is right, but the inexact flag is 0; it should be
    negative, since the norm is 1.75153...

The expected values were checked with exact rational arithmetic. Modeling the two roundings described
above reproduces the results that MPC gives in all of these cases.

## Suggested fix

In the rescaling branch, set the precisions of `u` and `v` to twice those of the parts of the input, and
recompute both squares from the scaled inputs, instead of only the one that is zero.
