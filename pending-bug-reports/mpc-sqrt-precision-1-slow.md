# MPC: `mpc_sqrt` is very slow when a part of the output has precision 1 and the exponents differ

**Status:** pending, not yet reported upstream.
**Affects:** measured with MPC 1.3.1 (C program); MPC 1.4.1 was stopped after 1.5 s on the input at the
end (through Rust bindings).
**Found by:** comparing Malachite's complex square root with MPC, 2026-12-25.

## Summary

When the square root is very close to a number with few bits, `mpc_sqrt` normally notices this, and
stops at a small working precision. If a part of the output has precision 1, it can instead keep
increasing the working precision until it exceeds the difference between the exponents of the parts of
the argument. The result is correct, but the time and memory have no useful bound.

## Reproduction

For -2^e + 2^-e i, with precisions 1 and 83 for the real and imaginary parts, and `MPC_RNDDN`:

| e | time |
| --- | --- |
| 10,000 | 0.0008 s |
| 80,000 | 0.020 s |
| 320,000 | 0.15 s |
| 1,280,000 | 0.59 s |

With e = 100,000, all four sign combinations, precisions from {1, 2, 3, 53, 83}, and all 25 rounding
modes, every case that took more than 0.5 ms had a precision of 1 for at least one part.

The input that did not finish was -2^1073741822 + 2^-1073741816 i, with the same precisions and rounding
mode.

## Notes

The cause was not investigated further. A likely place to look is the `mpfr_can_round` tests on w and t
when the target precision is 1.
