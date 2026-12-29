# MPC: `mpc_agm` never finishes for conjugate arguments, and returns NaN for two negative reals

**Status:** pending, not yet reported upstream.
**Affects:** MPC 1.4.1 (through Rust bindings: gmp-mpfr-sys 1.7).
**Found by:** comparing Malachite's complex AGM with MPC, 2026-12-28.

## Summary

1. If b is the conjugate of a, or its negative, and neither part of a is 0, a part of AGM(a, b) is exactly 0,
   and `mpc_agm` doesn't return.
2. If a and b are both negative real numbers, or both purely imaginary with negative imaginary parts,
   `mpc_agm` returns NaN in that part. AGM(a, b) is -AGM(-a, -b), which is finite, and `mpc_agm` returns the
   right value if a tiny part is added to one of the numbers.

## Reproduction

With precision 53 for the inputs and the output, and `MPC_RNDNN`:

| a | b | result |
| --- | --- | --- |
| 1 + 2i | 1 - 2i | stopped after 8 seconds |
| 1 + 2i | 1 - 2.0000001i | 1.5560867971332322 - 4.0621749467135475e-8 i, immediately |
| -2 | -3 | NaN + 0i |
| -2i | -3i | 0 + NaN i |
| 2 | 3 | 2.4746804362363046 + 0i |
| -2 - 2^-60 i | -3 | -2.4746804362363046 + 4.8267588984314109e-19 i |

## Notes

- In `mpc_agm_general`, the loop ends when `mpfr_can_round` succeeds for both parts. A part that is exactly 0
  in theory is computed as 0 or as a tiny number whose relative error is large, so it never does. The exact
  values are AGM(a, conj(a)) = sgn(Re(a)) AGM(|Re(a)|, |a|) and AGM(a, -conj(a)) = sgn(Im(a)) AGM(|Im(a)|,
  |a|) i.
- `mpc_agm` calls `mpfr_agm` for the real and purely imaginary cases with the same sign, and `mpfr_agm`
  returns NaN for negative arguments.
