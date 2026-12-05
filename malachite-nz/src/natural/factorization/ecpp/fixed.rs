// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

// Fixed-point complex arithmetic for the class polynomial numerics of the ECPP prover, which FLINT
// does with complex ball arithmetic (acb). A value at precision p is a Gaussian integer z standing
// for z / 2^p; reals are Integers, standing for x / 2^p. Absolute precision is what the class
// polynomials need: their coefficients are recovered as the nearest integers.
//
// The arithmetic is not rigorous: no error bounds are kept. Each operation rounds its result to the
// nearest value, so that it is within one unit in the last place of the exact result of its
// (rounded) inputs, and callers carry guard bits for the error that accumulates. Whatever slips
// through is caught downstream: a class polynomial is accepted only if all its coefficients are
// close to integers, and every certificate the prover produces is verified.

use crate::gaussian_integer::GaussianInteger;
use crate::integer::Integer;
use malachite_base::num::arithmetic::traits::{
    AbsSquared, Conjugate, DivRound, FloorSqrt, MulShrRound, NegAssign, Parity, PowerOf2, ShrRound,
    ShrRoundAssign, Square, UnsignedAbs,
};
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::*;

// x / 2^bits, rounded to the nearest integer.
#[inline]
pub fn real_shr_round(x: &Integer, bits: u64) -> Integer {
    x.shr_round(bits, Nearest).0
}

// z / 2^bits, rounding both parts to the nearest integer.
pub fn complex_shr_round(z: &GaussianInteger, bits: u64) -> GaussianInteger {
    GaussianInteger {
        real: real_shr_round(&z.real, bits),
        imaginary: real_shr_round(&z.imaginary, bits),
    }
}

// Changes the precision of a value from `from` to `to`, rounding to the nearest value if `to` is
// smaller.
pub fn complex_set_prec(z: &GaussianInteger, from: u64, to: u64) -> GaussianInteger {
    if to >= from {
        z << (to - from)
    } else {
        complex_shr_round(z, from - to)
    }
}

// 1 at precision p.
#[inline]
pub fn complex_one(p: u64) -> GaussianInteger {
    GaussianInteger {
        real: Integer::power_of_2(p),
        imaginary: Integer::ZERO,
    }
}

// x y at precision p.
#[inline]
pub fn real_mul(x: &Integer, y: &Integer, p: u64) -> Integer {
    x.mul_shr_round(y, p, Nearest).0
}

// x y at precision p.
#[inline]
pub fn complex_mul(x: &GaussianInteger, y: &GaussianInteger, p: u64) -> GaussianInteger {
    let mut product = x * y;
    product.real.shr_round_assign(p, Nearest);
    product.imaginary.shr_round_assign(p, Nearest);
    product
}

// z^2 at precision p.
#[inline]
pub fn complex_square(z: &GaussianInteger, p: u64) -> GaussianInteger {
    let mut square = z.square();
    square.real.shr_round_assign(p, Nearest);
    square.imaginary.shr_round_assign(p, Nearest);
    square
}

// z x, for real x, at precision p.
pub fn complex_mul_real(z: &GaussianInteger, x: &Integer, p: u64) -> GaussianInteger {
    GaussianInteger {
        real: real_mul(&z.real, x, p),
        imaginary: real_mul(&z.imaginary, x, p),
    }
}

// z / n, for a nonzero integer n, at any precision.
pub fn complex_div_integer(z: &GaussianInteger, n: &Integer) -> GaussianInteger {
    GaussianInteger {
        real: (&z.real).div_round(n, Nearest).0,
        imaginary: (&z.imaginary).div_round(n, Nearest).0,
    }
}

// x / y, for y != 0, at precision p.
pub fn real_div(x: &Integer, y: &Integer, p: u64) -> Integer {
    (x << p).div_round(y, Nearest).0
}

// x / y, for y != 0, at precision p: x conj(y) / |y|^2.
pub fn complex_div(x: &GaussianInteger, y: &GaussianInteger, p: u64) -> GaussianInteger {
    let n = x * y.conjugate();
    let d = y.abs_squared();
    GaussianInteger {
        real: real_div(&n.real, &d, p),
        imaginary: real_div(&n.imaginary, &d, p),
    }
}

// z^e at precision p, by left-to-right binary powering. Each step rounds, so the error grows with
// e and with |z|; callers add guard bits.
pub fn complex_pow(z: &GaussianInteger, e: u64, p: u64) -> GaussianInteger {
    if e == 0 {
        return complex_one(p);
    }
    let mut r = z.clone();
    for i in (0..e.ilog2()).rev() {
        r = complex_square(&r, p);
        if (e >> i).odd() {
            r = complex_mul(&r, z, p);
        }
    }
    r
}

// sqrt(x), for x >= 0, at precision p, rounded down.
pub fn real_sqrt(x: &Integer, p: u64) -> Integer {
    assert!(*x >= 0u32);
    Integer::from((x.unsigned_abs_ref() << p).floor_sqrt())
}

// |z|, at the precision of z, rounded down.
#[inline]
pub fn complex_abs(z: &GaussianInteger) -> Integer {
    Integer::from(z.abs_squared().unsigned_abs().floor_sqrt())
}

// The principal square root of z (with nonnegative real part, and nonnegative imaginary part on
// the negative real axis) at precision p. The larger of the two parts is computed from |z|, and the
// other from it, avoiding the cancellation in |z| - |Re z|. |z|, the halving, and the square root
// all round down, so the parts are computed with 4 extra bits and then rounded to nearest.
pub fn complex_sqrt(z: &GaussianInteger, p: u64) -> GaussianInteger {
    const EXTRA_BITS: u64 = 4;
    if z.real == 0u32 && z.imaginary == 0u32 {
        return GaussianInteger::ZERO;
    }
    let w = p + EXTRA_BITS;
    let z = z << EXTRA_BITS;
    let r = complex_abs(&z);
    let s = if z.real >= 0u32 {
        let s = real_sqrt(&((&r + &z.real) >> 1u32), w);
        let t = real_div(&z.imaginary, &(&s << 1u32), w);
        GaussianInteger {
            real: s,
            imaginary: t,
        }
    } else {
        let mut t = real_sqrt(&((&r - &z.real) >> 1u32), w);
        let s = real_div(
            &Integer::from((&z.imaginary).unsigned_abs()),
            &(&t << 1u32),
            w,
        );
        if z.imaginary < 0u32 {
            t.neg_assign();
        }
        GaussianInteger {
            real: s,
            imaginary: t,
        }
    };
    complex_shr_round(&s, EXTRA_BITS)
}

// The integer nearest to x / 2^p, if x / 2^p is within 2^-margin of it; otherwise None, meaning
// that the precision was too low. With all errors below 2^-margin, a wrong result passes only by a
// coincidence of probability about 2^(1 - margin). `p` must be at least `margin`.
//
// This replaces `arb_get_unique_fmpz` from FLINT.
pub fn real_round_to_integer(x: &Integer, p: u64, margin: u64) -> Option<Integer> {
    assert!(p >= margin);
    let n = real_shr_round(x, p);
    let frac = x - (&n << p);
    if frac.unsigned_abs().significant_bits() <= p - margin {
        Some(n)
    } else {
        None
    }
}
