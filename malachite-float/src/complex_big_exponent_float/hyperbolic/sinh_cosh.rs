// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::rounding::{beside, is_decisive, nudged, working_prec};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::Abs;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{NaN, One, Two, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::platform::Limb;

// The four real numbers that are the parts of sinh(a + bi) and cosh(a + bi), in this order:
// - Re(sinh(a + bi)) = sinh(a) cos(b)
// - Im(sinh(a + bi)) = cosh(a) sin(b)
// - Re(cosh(a + bi)) = cosh(a) cos(b)
// - Im(cosh(a + bi)) = sinh(a) sin(b)
//
// They are also the parts of the sine and cosine, up to signs and order: sin(b + ai) = Im(sinh(a +
// bi)) + Re(sinh(a + bi)) i, and cos(b - ai) = cosh(a + bi).
pub(crate) type SinhCoshParts<T> = [T; 4];

// The precisions of the parts. If the precision of a part is `None`, the part isn't needed.
pub(crate) type SinhCoshPrecs = SinhCoshParts<Option<u64>>;

// If |a|, |b| < 2^e, where e < 0, each of the parts is a simple number (a, b, 1, and ab
// respectively) times a factor that differs from 1 by less than 2^(2e + 2). This is because
// |ln(cosh(a))| and |ln(cos(b))| are less than 0.53 times a^2 and b^2, and |ln(sinh(a) / a)| and
// |ln(sin(b) / b)| are less than 0.18 times a^2 and b^2.
//
// `exceeds_1` determines whether the factors are greater than 1. Up to a positive constant, the
// logarithms of the factors are
// - a^2 - 3b^2 - a^4/30 - b^4/2 - ...
// - 3a^2 - b^2 - a^4/2 - b^4/30 - ...
// - a^2 - b^2 - a^4/6 - b^4/6 - ...
// - a^2 - b^2 - a^4/30 - b^4/30 - ...
//
// The terms of ln(cos(b)) and ln(sin(b) / b) are all negative, and those of ln(cosh(a)) and
// ln(sinh(a) / a) alternate and decrease, so the omitted terms add up to less than a^4 / 20 + b^4 /
// 20. Therefore the factor is less than 1 if the difference d of the squares isn't positive, and
// greater than 1 if d >= 2^(4e).
//
// Otherwise it is too close to call, and the result is `None`. Then 0 < d < 2^(4e), so the squares
// cancel, and the precision of a or b is at least about -e.
pub(crate) const SQUARE_COEFFICIENTS: SinhCoshParts<(u32, u32)> = [(1, 3), (3, 1), (1, 1), (1, 1)];

pub(crate) fn exceeds_1(
    d_sign: Ordering,
    d_exponent: Option<&Integer>,
    e: &Integer,
) -> Option<bool> {
    if d_sign != Greater {
        Some(false)
    } else if *d_exponent.unwrap() > e << 2u32 {
        Some(true)
    } else {
        None
    }
}

// If a and b are nonzero and tiny, returns numbers that round to the precisions of the parts, with
// any rounding mode, in the same way as the parts, or `None` for the parts that aren't close enough
// to a number with few bits, and for those that aren't needed.
fn nudged_parts(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    precs: &SinhCoshPrecs,
) -> SinhCoshParts<Option<BigExponentFloat>> {
    let e = max(a.get_exponent(), b.get_exponent()).unwrap();
    let mut parts = [const { None }; 4];
    if *e >= 0u32 {
        return parts;
    }
    let g = (e << 1u32) + Integer::TWO;
    for (i, (part, prec)) in parts.iter_mut().zip(precs).enumerate() {
        let Some(prec) = *prec else { continue };
        if g > -Integer::from(prec) {
            continue;
        }
        let (c, d) = SQUARE_COEFFICIENTS[i];
        let difference = BigExponentFloat::dot_prec_round(
            &[a.clone(), b.clone()],
            &[a * BigExponentFloat::from(c), -(b * BigExponentFloat::from(d))],
            10,
            Floor,
        )
        .0;
        *part = exceeds_1(
            difference.partial_cmp(&0u32).unwrap(),
            difference.get_exponent(),
            e,
        )
        .and_then(|exceeds_1| nudged(simple_part(i, a, b), !exceeds_1, &g, prec));
    }
    parts
}

// The number that part i is close to if a and b are tiny.
pub(crate) fn simple_part(
    i: usize,
    a: &BigExponentFloat,
    b: &BigExponentFloat,
) -> BigExponentFloat {
    match i {
        0 => a.clone(),
        1 => b.clone(),
        2 => BigExponentFloat::ONE,
        _ => a * b,
    }
}

// Computes the parts that aren't known yet in a Ziv loop. The unneeded ones are 0. `sinh_cosh` and
// `sin_cos` compute the functions of a and b, rounded to the nearest value with a given precision.
// a and b must be nonzero.
//
// The loop ends, because no part is a dyadic rational: the numbers a + bi, a - bi, -a + bi, -a -
// bi, and 0 are distinct algebraic numbers, so by the Lindemann-Weierstrass theorem their
// exponentials are linearly independent over the algebraic numbers. But if a part were algebraic, a
// combination of them would be 0.
pub(crate) fn refine_parts<
    F: Fn(u64) -> (BigExponentFloat, BigExponentFloat),
    G: Fn(u64) -> (BigExponentFloat, BigExponentFloat),
>(
    mut parts: SinhCoshParts<Option<BigExponentFloat>>,
    precs: &SinhCoshPrecs,
    sinh_cosh: F,
    sin_cos: G,
) -> SinhCoshParts<BigExponentFloat> {
    let mut w = working_prec(precs.iter().flatten().copied().max().unwrap());
    let mut increment = Limb::WIDTH;
    while parts
        .iter()
        .zip(precs)
        .any(|(part, prec)| part.is_none() && prec.is_some())
    {
        let (sinh, cosh) = sinh_cosh(w);
        let (sin, cos) = sin_cos(w);
        let factors = [(&sinh, &cos), (&cosh, &sin), (&cosh, &cos), (&sinh, &sin)];
        for ((part, prec), (x, y)) in parts.iter_mut().zip(precs).zip(factors) {
            if part.is_none()
                && let Some(prec) = *prec
            {
                // Three roundings give a relative error of slightly over 3 * 2^-w at most.
                let q = x.mul_prec_ref_ref(y, w).0;
                if is_decisive(&q, prec, w - 2) {
                    *part = Some(q);
                }
            }
        }
        w += increment;
        increment = w >> 1;
    }
    parts.map(|part| part.unwrap_or(BigExponentFloat::ZERO))
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as a real number x.
// `round_down` rounds x to a given precision with `Down`.
pub(crate) fn unrounded_real<F: Fn(u64) -> (BigExponentFloat, Ordering)>(
    prec: u64,
    round_down: F,
) -> BigExponentFloat {
    // If t has `prec` + 2 bits and is inexact, then no number with `prec` + 1 bits is strictly
    // between t and the next number with `prec` + 2 bits, and x is.
    let (t, o) = round_down(prec + 2);
    if o == Equal {
        t
    } else {
        let greater = t > 0u32;
        beside(t, greater, prec)
    }
}

// The parts of sinh(a + bi) and cosh(a + bi), not yet rounded: rounding a part to the corresponding
// precision, with any rounding mode, gives the same value and `Ordering` as rounding the exact
// part. a and b are finite. The parts that aren't needed are unspecified.
pub(crate) fn unrounded_sinh_cosh(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    precs: &SinhCoshPrecs,
) -> SinhCoshParts<BigExponentFloat> {
    let part = |i: usize, f: &dyn Fn(u64) -> (BigExponentFloat, Ordering)| {
        precs[i].map_or(BigExponentFloat::ZERO, |prec| unrounded_real(prec, f))
    };
    let zero = const { BigExponentFloat::ZERO };
    if *b == 0u32 {
        [
            part(0, &|p| a.sinh_prec_round_ref(p, Down)),
            zero.clone(),
            part(2, &|p| a.cosh_prec_round_ref(p, Down)),
            zero,
        ]
    } else if *a == 0u32 {
        [
            zero.clone(),
            part(1, &|p| b.sin_prec_round_ref(p, Down)),
            part(2, &|p| b.cos_prec_round_ref(p, Down)),
            zero,
        ]
    } else {
        refine_parts(
            nudged_parts(a, b, precs),
            precs,
            |w| {
                let (sinh, cosh, _, _) = a.sinh_cosh_prec_ref(w);
                (sinh, cosh)
            },
            |w| {
                let (sin, cos, _, _) = b.sin_cos_prec_ref(w);
                (sin, cos)
            },
        )
    }
}

// The parts of sinh(a + bi) and cosh(a + bi) if a or b is infinite or NaN, or the parts that are
// zero if both are finite. Each part comes with a `bool` that indicates whether it is negative,
// which matters if it is zero. The parts that are finite and nonzero are unspecified. The sign bits
// of a and b must also be given, since they may be zero.
//
// Each part is a product of a hyperbolic and a trigonometric function. The product is 0 if one of
// the factors is, even if the other one is infinite or NaN. The trigonometric functions of an
// infinity or NaN are NaN, but if a is infinite, the product with the cosine is then infinite, with
// the sign of the hyperbolic function. The sign of a NaN is positive, except that the sine of
// -Infinity is negative.
//
// These are the special values of `csinh` and `ccosh` in section G.6.2 of the C99 standard. Where
// the standard leaves a sign unspecified, this choice preserves the symmetries of the functions.
pub(crate) fn special_sinh_cosh(
    (a, a_is_negative): (&BigExponentFloat, bool),
    (b, b_is_negative): (&BigExponentFloat, bool),
) -> SinhCoshParts<(BigExponentFloat, bool)> {
    let one = BigExponentFloat::ONE;
    let (sinh, cosh) = if a.is_finite() && *a != 0u32 {
        (one.clone(), one.clone())
    } else if *a == 0u32 {
        (BigExponentFloat::ZERO, one.clone())
    } else {
        (a.abs(), a.abs())
    };
    let sinh = (sinh, a_is_negative && !a.is_nan());
    let cosh = (cosh, false);
    let (sin, cos) = if !b.is_finite() {
        (
            (BigExponentFloat::NAN, b_is_negative && !b.is_nan()),
            (BigExponentFloat::NAN, false),
        )
    } else if *b == 0u32 {
        ((BigExponentFloat::ZERO, b_is_negative), (one, false))
    } else {
        let (sin, cos, _, _) = b.sin_cos_prec_ref(1);
        ((one.clone(), sin < 0u32), (one, cos < 0u32))
    };
    let part = |(x, x_is_negative): &(BigExponentFloat, bool),
                (y, y_is_negative): &(BigExponentFloat, bool),
                is_cos: bool| {
        let is_negative = x_is_negative != y_is_negative;
        let abs = if *x == 0u32 || *y == 0u32 {
            BigExponentFloat::ZERO
        } else if y.is_nan() && !(is_cos && x.is_infinite()) {
            BigExponentFloat::NAN
        } else {
            x.clone()
        };
        (if is_negative { -abs } else { abs }, is_negative)
    };
    [
        part(&sinh, &cos, true),
        part(&cosh, &sin, false),
        part(&cosh, &cos, true),
        part(&sinh, &sin, false),
    ]
}

// The parts of sinh(a + bi) and cosh(a + bi), correctly rounded. The parts that aren't needed are
// unspecified.
pub(crate) fn sinh_cosh_parts(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    precs: &SinhCoshPrecs,
    rms: SinhCoshParts<RoundingMode>,
) -> SinhCoshParts<(BigExponentFloat, Ordering)> {
    assert!(!precs.contains(&Some(0)));
    if !a.is_finite() || !b.is_finite() {
        return special_sinh_cosh((a, *a < 0u32), (b, *b < 0u32)).map(|(x, _)| (x, Equal));
    }
    let mut parts = unrounded_sinh_cosh(a, b, precs).into_iter();
    core::array::from_fn(|i| {
        let part = parts.next().unwrap();
        precs[i].map_or((BigExponentFloat::ZERO, Equal), |prec| {
            part.round_to_prec_round(prec, rms[i])
        })
    })
}

fn sinh_cosh_helper(
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (
    ComplexBigExponentFloat,
    ComplexBigExponentFloat,
    (Ordering, Ordering),
    (Ordering, Ordering),
) {
    let [(sinh_re, o_sinh_re), (sinh_im, o_sinh_im), (cosh_re, o_cosh_re), (cosh_im, o_cosh_im)] =
        sinh_cosh_parts(
            &x.real,
            &x.imaginary,
            &[Some(prec_re), Some(prec_im), Some(prec_re), Some(prec_im)],
            [rm_re, rm_im, rm_re, rm_im],
        );
    (
        ComplexBigExponentFloat {
            real: sinh_re,
            imaginary: sinh_im,
        },
        ComplexBigExponentFloat {
            real: cosh_re,
            imaginary: cosh_im,
        },
        (o_sinh_re, o_sinh_im),
        (o_cosh_re, o_cosh_im),
    )
}

impl ComplexBigExponentFloat {
    /// Computes the hyperbolic sine and cosine of a [`ComplexBigExponentFloat`] together, rounding
    /// the parts of both results: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two
    /// pairs of [`Ordering`]s are also returned, the first for the hyperbolic sine and the second
    /// for the hyperbolic cosine, indicating whether the real and imaginary parts of the rounded
    /// values are less than, equal to, or greater than those of the exact values. Whenever a part
    /// of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sinh_prec_round`] and
    /// [`ComplexBigExponentFloat::cosh_prec_round`].
    ///
    /// The results are the same as those of [`ComplexBigExponentFloat::sinh_prec_round`] and
    /// [`ComplexBigExponentFloat::cosh_prec_round`], but the real functions that they have in
    /// common are only computed once. See those functions for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sinh_cosh_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.clone().sinh_cosh_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(sinh.to_string(), "-0.31-0.43381453i");
    /// assert_eq!(cosh.to_string(), "-0.969-0.139477i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Greater));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(sinh.to_string(), "-0.30957079-0.44i");
    /// assert_eq!(cosh.to_string(), "-0.9628563-0.141i");
    /// assert_eq!(os_sinh, (Less, Less));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sinh_cosh_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the hyperbolic sine and cosine of a [`ComplexBigExponentFloat`] together, rounding
    /// the parts of both results: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference.
    /// Two pairs of [`Ordering`]s are also returned, the first for the hyperbolic sine and the
    /// second for the hyperbolic cosine, indicating whether the real and imaginary parts of the
    /// rounded values are less than, equal to, or greater than those of the exact values. Whenever
    /// a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sinh_prec_round`] and
    /// [`ComplexBigExponentFloat::cosh_prec_round`].
    ///
    /// The results are the same as those of [`ComplexBigExponentFloat::sinh_prec_round`] and
    /// [`ComplexBigExponentFloat::cosh_prec_round`], but the real functions that they have in
    /// common are only computed once. See those functions for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sinh_cosh_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(sinh.to_string(), "-0.31-0.43381453i");
    /// assert_eq!(cosh.to_string(), "-0.969-0.139477i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Greater));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(sinh.to_string(), "-0.30957079-0.44i");
    /// assert_eq!(cosh.to_string(), "-0.9628563-0.141i");
    /// assert_eq!(os_sinh, (Less, Less));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sinh_cosh_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its hyperbolic sine, and writes its hyperbolic
    /// cosine to `cosh`, rounding the parts of both results: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Two pairs of [`Ordering`]s
    /// are returned, the first for the hyperbolic sine and the second for the hyperbolic cosine,
    /// indicating whether the real and imaginary parts of the rounded values are less than, equal
    /// to, or greater than those of the exact values. Whenever a part of a result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sinh_prec_round`] and
    /// [`ComplexBigExponentFloat::cosh_prec_round`].
    ///
    /// See [`ComplexBigExponentFloat::sinh_cosh_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sinh_cosh_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cosh = ComplexBigExponentFloat::NAN;
    /// let (os_sinh, os_cosh) = x.sinh_cosh_prec_round_assign(&mut cosh, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.31-0.43381453i");
    /// assert_eq!(cosh.to_string(), "-0.969-0.139477i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Greater));
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cosh = ComplexBigExponentFloat::NAN;
    /// let (os_sinh, os_cosh) = x.sinh_cosh_prec_round_assign(&mut cosh, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.30957079-0.44i");
    /// assert_eq!(cosh.to_string(), "-0.9628563-0.141i");
    /// assert_eq!(os_sinh, (Less, Less));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_prec_round_assign(
        &mut self,
        cosh: &mut Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> ((Ordering, Ordering), (Ordering, Ordering)) {
        let (sinh, new_cosh, os_sinh, os_cosh) =
            sinh_cosh_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = sinh;
        *cosh = new_cosh;
        (os_sinh, os_cosh)
    }

    /// Computes the hyperbolic sine and cosine of a [`ComplexBigExponentFloat`] together, rounding
    /// the parts of both results: the real part to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is
    /// taken by value. Two pairs of [`Ordering`]s are also returned, the first for the hyperbolic
    /// sine and the second for the hyperbolic cosine, indicating whether the real and imaginary
    /// parts of the rounded values are less than, equal to, or greater than those of the exact
    /// values. Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sinh_prec`] and [`ComplexBigExponentFloat::cosh_prec`].
    ///
    /// See [`ComplexBigExponentFloat::sinh_cosh_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sinh_cosh_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.clone().sinh_cosh_prec(5, 20);
    /// assert_eq!(sinh.to_string(), "-0.31-0.43381453i");
    /// assert_eq!(cosh.to_string(), "-0.969-0.13947701i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Less));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec(20, 5);
    /// assert_eq!(sinh.to_string(), "-0.30957079-0.44i");
    /// assert_eq!(cosh.to_string(), "-0.9628563-0.141i");
    /// assert_eq!(os_sinh, (Less, Less));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_prec(
        self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sinh_cosh_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the hyperbolic sine and cosine of a [`ComplexBigExponentFloat`] together, rounding
    /// the parts of both results: the real part to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is
    /// taken by reference. Two pairs of [`Ordering`]s are also returned, the first for the
    /// hyperbolic sine and the second for the hyperbolic cosine, indicating whether the real and
    /// imaginary parts of the rounded values are less than, equal to, or greater than those of the
    /// exact values. Whenever a part of a result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sinh_prec`] and [`ComplexBigExponentFloat::cosh_prec`].
    ///
    /// See [`ComplexBigExponentFloat::sinh_cosh_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sinh_cosh_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_ref(5, 20);
    /// assert_eq!(sinh.to_string(), "-0.31-0.43381453i");
    /// assert_eq!(cosh.to_string(), "-0.969-0.13947701i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Less));
    ///
    /// let (sinh, cosh, os_sinh, os_cosh) = x.sinh_cosh_prec_ref(20, 5);
    /// assert_eq!(sinh.to_string(), "-0.30957079-0.44i");
    /// assert_eq!(cosh.to_string(), "-0.9628563-0.141i");
    /// assert_eq!(os_sinh, (Less, Less));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_prec_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Self, (Ordering, Ordering), (Ordering, Ordering)) {
        sinh_cosh_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its hyperbolic sine, and writes its hyperbolic
    /// cosine to `cosh`, rounding the parts of both results: the real part to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. Two
    /// pairs of [`Ordering`]s are returned, the first for the hyperbolic sine and the second for
    /// the hyperbolic cosine, indicating whether the real and imaginary parts of the rounded values
    /// are less than, equal to, or greater than those of the exact values. Whenever a part of a
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// Each part of each result is rounded as described in the documentation of
    /// [`ComplexBigExponentFloat::sinh_prec`] and [`ComplexBigExponentFloat::cosh_prec`].
    ///
    /// See [`ComplexBigExponentFloat::sinh_cosh_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sinh_cosh_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::NaN;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cosh = ComplexBigExponentFloat::NAN;
    /// let (os_sinh, os_cosh) = x.sinh_cosh_prec_assign(&mut cosh, 5, 20);
    /// assert_eq!(x.to_string(), "-0.31-0.43381453i");
    /// assert_eq!(cosh.to_string(), "-0.969-0.13947701i");
    /// assert_eq!(os_sinh, (Less, Greater));
    /// assert_eq!(os_cosh, (Less, Less));
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let mut cosh = ComplexBigExponentFloat::NAN;
    /// let (os_sinh, os_cosh) = x.sinh_cosh_prec_assign(&mut cosh, 20, 5);
    /// assert_eq!(x.to_string(), "-0.30957079-0.44i");
    /// assert_eq!(cosh.to_string(), "-0.9628563-0.141i");
    /// assert_eq!(os_sinh, (Less, Less));
    /// assert_eq!(os_cosh, (Greater, Less));
    /// ```
    #[inline]
    pub fn sinh_cosh_prec_assign(
        &mut self,
        cosh: &mut Self,
        prec_re: u64,
        prec_im: u64,
    ) -> ((Ordering, Ordering), (Ordering, Ordering)) {
        let (sinh, new_cosh, os_sinh, os_cosh) =
            sinh_cosh_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = sinh;
        *cosh = new_cosh;
        (os_sinh, os_cosh)
    }
}
