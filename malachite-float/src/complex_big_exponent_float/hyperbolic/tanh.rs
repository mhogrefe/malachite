// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh::unrounded_real;
use crate::complex_big_exponent_float::rounding::{is_decisive, nudged, working_prec};
use core::cmp::Ordering::{self, *};
use core::cmp::{max, min};
use malachite_base::num::arithmetic::traits::PowerOf2;
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{NaN, One, Two, Zero};
use malachite_base::num::conversion::traits::SaturatingFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::platform::Limb;

// The real and imaginary parts of tanh(a + bi). If S = sinh(a), C = cosh(a), s = sin(b), c =
// cos(b), and D = S^2 + c^2, they are SC / D and sc / D. D is never 0, since cos(b) isn't.
//
// They are also the parts of the tangent: tan(b + ai) = Im(tanh(a + bi)) + Re(tanh(a + bi)) i.
pub(crate) type TanhParts<T> = [T; 2];

// If |a|, |b| < 2^e, where e < 0, and a and b are nonzero, the parts are a (1 + d_0 / 3 + r_0) and
// b (1 + d_1 / 3 + r_1), where d_0 = 3b^2 - a^2, d_1 = b^2 - 3a^2, and |r_0|, |r_1| < (a^2 + b^2)^2
// < 2^(4e + 2). So the factors differ from 1 by less than 2 (a^2 + b^2) < 2^(2e + 2).
//
// Given a or b as v, the sign and the exponent of the corresponding d, and e, this function returns
// a number that rounds to `prec` bits, with any rounding mode, in the same way as the part; or
// `None`, if the part isn't close enough to v, or if d is too small to determine on which side of v
// the part is. In the latter case |d| < 2^(4e + 4), so the squares cancel, and the precision of a
// or b is at least about -e.
pub(crate) fn tiny_part(
    v: BigExponentFloat,
    d_sign: Ordering,
    d_exponent: &Integer,
    e: &Integer,
    prec: u64,
) -> Option<BigExponentFloat> {
    if *d_exponent > (e + Integer::ONE) << 2u32 {
        nudged(v, d_sign == Less, &((e << 1u32) + Integer::TWO), prec)
    } else {
        None
    }
}

// The parts that are extremely close to a or b, because both of them are tiny. See `tiny_part`.
fn tiny_parts(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    precs: TanhParts<u64>,
) -> TanhParts<Option<BigExponentFloat>> {
    let e = max(a.get_exponent(), b.get_exponent()).unwrap();
    if !are_tiny(e, precs) {
        return [None, None];
    }
    let three = const { BigExponentFloat::const_from_unsigned(3) };
    let part = |v: &BigExponentFloat, x: BigExponentFloat, y: BigExponentFloat, prec: u64| {
        // d = ax + by. It isn't 0, since 3 isn't the square of a rational number.
        let d = BigExponentFloat::dot_prec_round(&[a.clone(), b.clone()], &[x, y], 10, Down).0;
        let d_sign = d.partial_cmp(&0u32).unwrap();
        tiny_part(v.clone(), d_sign, d.get_exponent().unwrap(), e, prec)
    };
    [part(a, -a, b * &three, precs[0]), part(b, -(a * three), b.clone(), precs[1])]
}

// Whether `tiny_part` can succeed for any of the parts.
pub(crate) fn are_tiny(e: &Integer, precs: TanhParts<u64>) -> bool {
    *e < 0u32 && (e << 1u32) + Integer::TWO <= -Integer::from(min(precs[0], precs[1]))
}

// If 2^(e - 1) <= |a| < 2^e, where e >= 2, the real part is extremely close to 1 or -1. If a > 0,
// it is 1 - (e^(-2a) + cos(2b)) / (cosh(2a) + cos(2b)), which differs from 1 by less than 4e^(-2a)
// < 2^(2 - 2^e), and is less than 1 if and only if cos(2b) + e^(-2a) > 0.
//
// This function returns a number that rounds to `prec` bits, with any rounding mode, in the same
// way as the real part; or `None`, if it isn't close enough to 1 or -1, or if cos(2b) is too small
// to determine on which side of 1 or -1 it is. In the latter case the precision of b is at least
// about 2^e. `cos_2b` is cos(2b) with a low precision.
pub(crate) fn real_part_beside_1<F: FnOnce() -> BigExponentFloat>(
    a_is_positive: bool,
    a_exponent: &Integer,
    cos_2b: F,
    prec: u64,
) -> Option<BigExponentFloat> {
    if *a_exponent < 2u32 {
        return None;
    }
    let g = Integer::TWO - Integer::power_of_2(min(64, u64::saturating_from(a_exponent)));
    if g > -Integer::from(prec) {
        return None;
    }
    let cos_2b = cos_2b();
    // If this holds, |cos(2b)| >= 2^(g - 1) > 2e^(-2|a|).
    if *cos_2b.get_exponent().unwrap() < g {
        return None;
    }
    let one = if a_is_positive {
        BigExponentFloat::ONE
    } else {
        -BigExponentFloat::ONE
    };
    nudged(one, cos_2b > 0u32, &g, prec)
}

// Two quotients (x_i y_i) / (S^2 + z^2) with S = sinh(a), given as the factors x_i and y_i of each
// numerator, and z. The factors and z are values of the hyperbolic functions of a and the
// trigonometric functions of b.
pub(crate) type HyperbolicQuotients<'a> = (
    TanhParts<(&'a BigExponentFloat, &'a BigExponentFloat)>,
    &'a BigExponentFloat,
);

const fn tanh_quotients<'a>(
    sinh: &'a BigExponentFloat,
    cosh: &'a BigExponentFloat,
    sin: &'a BigExponentFloat,
    cos: &'a BigExponentFloat,
) -> HyperbolicQuotients<'a> {
    ([(sinh, cosh), (sin, cos)], cos)
}

// `refine_quotients` for the hyperbolic tangent.
//
// The loop ends, because no part is a dyadic rational. If a part q were algebraic, then 1, e^(2a),
// e^(-2a), e^(2bi), and e^(-2bi) would be linearly dependent over the algebraic numbers, which
// contradicts the Lindemann-Weierstrass theorem.
pub(crate) fn refine_parts<
    F: Fn(u64) -> (BigExponentFloat, BigExponentFloat),
    G: Fn(u64) -> (BigExponentFloat, BigExponentFloat),
>(
    parts: TanhParts<Option<BigExponentFloat>>,
    precs: TanhParts<u64>,
    sinh_cosh: F,
    sin_cos: G,
) -> TanhParts<BigExponentFloat> {
    refine_quotients(parts, precs, tanh_quotients, sinh_cosh, sin_cos)
}

// Computes the parts that aren't known yet in a Ziv loop. `quotients` gives the parts in terms of
// sinh(a), cosh(a), sin(b), and cos(b). `sinh_cosh` and `sin_cos` compute the functions of a and b,
// rounded to the nearest value with a given precision. a and b must be nonzero, and no part may be
// a dyadic rational.
pub(crate) fn refine_quotients<
    Q: for<'a> Fn(
        &'a BigExponentFloat,
        &'a BigExponentFloat,
        &'a BigExponentFloat,
        &'a BigExponentFloat,
    ) -> HyperbolicQuotients<'a>,
    F: Fn(u64) -> (BigExponentFloat, BigExponentFloat),
    G: Fn(u64) -> (BigExponentFloat, BigExponentFloat),
>(
    mut parts: TanhParts<Option<BigExponentFloat>>,
    precs: TanhParts<u64>,
    quotients: Q,
    sinh_cosh: F,
    sin_cos: G,
) -> TanhParts<BigExponentFloat> {
    let mut w = working_prec(max(precs[0], precs[1]));
    let mut increment = Limb::WIDTH;
    while parts.iter().any(Option::is_none) {
        let (sinh, cosh) = sinh_cosh(w);
        let (sin, cos) = sin_cos(w);
        let (factors, z) = quotients(&sinh, &cosh, &sin, &cos);
        // Nothing cancels in the sum of squares, so its relative error is slightly over 3 * 2^-w at
        // most.
        let d = sinh.mul_add_mul_prec_ref_ref_ref_ref(&sinh, z, z, w).0;
        for ((part, prec), (x, y)) in parts.iter_mut().zip(precs).zip(factors) {
            if part.is_none() {
                // The relative error is slightly over 7 * 2^-w at most.
                let q = x.mul_prec_ref_ref(y, w).0.div_prec_val_ref(&d, w).0;
                if is_decisive(&q, prec, w - 3) {
                    *part = Some(q);
                }
            }
        }
        w += increment;
        increment = w >> 1;
    }
    parts.map(Option::unwrap)
}

// The parts of tanh(a + bi), not yet rounded: rounding a part to the corresponding precision, with
// any rounding mode, gives the same value and `Ordering` as rounding the exact part. a and b are
// finite.
pub(crate) fn unrounded_tanh(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    precs: TanhParts<u64>,
) -> TanhParts<BigExponentFloat> {
    if *b == 0u32 {
        [unrounded_real(precs[0], |p| a.tanh_prec_round_ref(p, Down)), BigExponentFloat::ZERO]
    } else if *a == 0u32 {
        [BigExponentFloat::ZERO, unrounded_real(precs[1], |p| b.tan_prec_round_ref(p, Down))]
    } else {
        let mut parts = tiny_parts(a, b, precs);
        if parts[0].is_none() {
            parts[0] = real_part_beside_1(
                *a > 0u32,
                a.get_exponent().unwrap(),
                || (b << 1u32).cos_prec(10).0,
                precs[0],
            );
        }
        refine_parts(
            parts,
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

// The parts of tanh(a + bi) if a or b is infinite or NaN, or the parts that are zero if both are
// finite. Each part comes with a `bool` that indicates whether it is negative, which matters if it
// is zero. The parts that are finite and nonzero for a finite a and b are unspecified. The sign
// bits of a and b must also be given, since they may be zero.
//
// A zero part stays zero, even if the other part is infinite or NaN. If a is infinite, the real
// part is 1 or -1, and the imaginary part is a zero with the sign of sin(2b), where the sine of an
// infinity has the sign of the infinity, and the sign of a NaN is positive. Otherwise the parts are
// NaN.
//
// These are the special values of `ctanh` in section G.6.2.6 of the C17 standard. They differ from
// those of C99 if a is zero and b is infinite or NaN; there the real part was NaN.
pub(crate) fn special_tanh(
    (a, a_is_negative): (&BigExponentFloat, bool),
    (b, b_is_negative): (&BigExponentFloat, bool),
) -> TanhParts<(BigExponentFloat, bool)> {
    let nan = (BigExponentFloat::NAN, false);
    let real = if *a == 0u32 {
        (BigExponentFloat::ZERO, a_is_negative)
    } else if a.is_infinite() {
        let one = BigExponentFloat::ONE;
        (if a_is_negative { -one } else { one }, a_is_negative)
    } else {
        nan.clone()
    };
    let imaginary = if *b == 0u32 {
        (BigExponentFloat::ZERO, b_is_negative)
    } else if a.is_infinite() {
        let is_negative = if b.is_finite() {
            (b << 1u32).sin_prec(1).0 < 0u32
        } else {
            b_is_negative && !b.is_nan()
        };
        (BigExponentFloat::ZERO, is_negative)
    } else {
        nan
    };
    [real, imaginary]
}

// The parts of tanh(a + bi), correctly rounded.
pub(crate) fn tanh_parts(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    precs: TanhParts<u64>,
    rms: TanhParts<RoundingMode>,
) -> TanhParts<(BigExponentFloat, Ordering)> {
    assert!(!precs.contains(&0));
    let [real, imaginary] = if a.is_finite() && b.is_finite() {
        unrounded_tanh(a, b, precs)
    } else {
        special_tanh((a, *a < 0u32), (b, *b < 0u32)).map(|(x, _)| x)
    };
    [real.round_to_prec_round(precs[0], rms[0]), imaginary.round_to_prec_round(precs[1], rms[1])]
}

fn tanh_helper(
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    let [(real, o_re), (imaginary, o_im)] =
        tanh_parts(&x.real, &x.imaginary, [prec_re, prec_im], [rm_re, rm_im]);
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Computes the hyperbolic tangent of a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded hyperbolic
    /// tangent are less than, equal to, or greater than those of the exact hyperbolic tangent.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tanh x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the hyperbolic tangent is $(\sinh(a)\cosh a+\sin(b)\cos(b)i)/(\sinh^2 a+\cos^2
    /// b)$. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a)=\tanh a$, even if $a$ is infinite or NaN
    /// - $f(bi)=\text{NaN}i$ if $b$ is infinite or NaN
    /// - $f(\pm\infty+bi)=\pm1.0$ if $b$ is nonzero, even if it is infinite or NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// These are the special cases, up to the signs of zeros, of `ctanh` in Annex G of the C17
    /// standard. (C99 has a NaN instead of the zero real part if $a$ is zero and $b$ is infinite or
    /// NaN.)
    ///
    /// Warning: if $a$ or $b$ has an exponent $e > 0$, it is reduced modulo $\log 2$ or $\pi/2$,
    /// which takes about $e$ bits of $\log 2$ or $\pi$. The time and memory needed therefore grow
    /// with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::tanh_prec`] instead.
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
    /// let (z, o_re, o_im) = x.clone().tanh_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.38+0.3956738i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tanh_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.3788290+0.391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tanh_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the hyperbolic tangent of a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded hyperbolic
    /// tangent are less than, equal to, or greater than those of the exact hyperbolic tangent.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tanh x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the hyperbolic tangent is $(\sinh(a)\cosh a+\sin(b)\cos(b)i)/(\sinh^2 a+\cos^2
    /// b)$. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a)=\tanh a$, even if $a$ is infinite or NaN
    /// - $f(bi)=\text{NaN}i$ if $b$ is infinite or NaN
    /// - $f(\pm\infty+bi)=\pm1.0$ if $b$ is nonzero, even if it is infinite or NaN
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is infinite or NaN
    ///
    /// These are the special cases, up to the signs of zeros, of `ctanh` in Annex G of the C17
    /// standard. (C99 has a NaN instead of the zero real part if $a$ is zero and $b$ is infinite or
    /// NaN.)
    ///
    /// Warning: if $a$ or $b$ has an exponent $e > 0$, it is reduced modulo $\log 2$ or $\pi/2$,
    /// which takes about $e$ bits of $\log 2$ or $\pi$. The time and memory needed therefore grow
    /// with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::tanh_prec_ref`] instead.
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
    /// let (z, o_re, o_im) = x.tanh_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.38+0.3956738i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.tanh_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.3788290+0.391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tanh_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its hyperbolic tangent, rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded hyperbolic tangent are less than, equal to, or greater than
    /// those of the exact hyperbolic tangent. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tanh x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::tanh_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::tanh_prec_assign`] instead.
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
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tanh_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.38+0.3956738i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tanh_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.3788290+0.391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = tanh_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes the hyperbolic tangent of a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded hyperbolic tangent are less than, equal to, or greater than those of the exact
    /// hyperbolic tangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $p_i$ in place of $\Re(\tanh
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::tanh_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::tanh_prec_round`] instead.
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
    /// let (z, o_re, o_im) = x.clone().tanh_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.38+0.39567327i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.tanh_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.3788290+0.391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        tanh_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the hyperbolic tangent of a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded hyperbolic tangent are less than, equal to, or greater than those of
    /// the exact hyperbolic tangent. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $p_i$ in place of $\Re(\tanh
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::tanh_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::tanh_prec_round_ref`] instead.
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
    /// let (z, o_re, o_im) = x.tanh_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "0.38+0.39567327i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.tanh_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.3788290+0.391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        tanh_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its hyperbolic tangent, rounding each part of
    /// the result: the real part to the nearest value with `prec_re` bits, and the imaginary part
    /// to the nearest value with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether
    /// the real and imaginary parts of the rounded hyperbolic tangent are less than, equal to, or
    /// greater than those of the exact hyperbolic tangent. Whenever a part of the result is NaN,
    /// its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// x \gets \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $p_i$ in place of $\Re(\tanh
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::tanh_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::tanh_prec_round_assign`] instead.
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
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tanh_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "0.38+0.39567327i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.tanh_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "0.3788290+0.391i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn tanh_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = tanh_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }
}
