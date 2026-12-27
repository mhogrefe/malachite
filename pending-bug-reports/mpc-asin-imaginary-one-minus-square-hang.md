# MPC: `mpc_asin` and `mpc_acos` never finish if 1 - z^2 is a nonzero multiple of i

**Status:** pending, not yet reported upstream.
**Affects:** MPC 1.4.1 (through Rust bindings: gmp-mpfr-sys 1.7).
**Found by:** comparing Malachite's complex inverse sine with MPC, 2026-12-27.

## Summary

If z = x + yi, where y is nonzero and x^2 - y^2 = 1 exactly, then 1 - z^2 = -2xyi has a real part of 0.
`mpc_asin` and `mpc_acos` then don't return, and their memory use keeps growing: it reaches more than 2 GB
within seconds.

## Reproduction

With precision 53 for the input and the output, and `MPC_RNDNN`:

| z | function | result |
| --- | --- | --- |
| 1.25 + 0.75i | `mpc_asin` | stopped at more than 2 GB |
| -1.25 + 0.75i | `mpc_asin` | stopped at more than 2 GB |
| 1.25 - 0.75i | `mpc_asin` | stopped at more than 2 GB |
| 1.25 + 0.75i | `mpc_acos` | stopped at more than 2 GB |
| 2.125 + 1.875i | `mpc_asin` | stopped at more than 2 GB |
| 1.25 + 0.625i | `mpc_asin` | 0.980945... + 0.966143...i, immediately |

The first five satisfy x^2 - y^2 = 1 (from Pythagorean triples such as 3, 4, 5), and the last one doesn't.
In several hundred thousand other calls of `mpc_asin`, `mpc_acos`, and `mpc_atan`, this was the only case
that didn't finish.

## Notes

The cause was not investigated in MPC's source. A guess: the real part of a computed 1 - z^2 or of its
square root is used to bound a relative error, and it is exactly 0, or never known to be nonzero, so that
the working precision is increased without end.
