// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::InnerFloat::Finite;
use crate::complex_float::arithmetic::square::square_helper;
use crate::complex_float::comparison::cmp_abs::{ComplexPart, abs_is_infinite};
use crate::float::arithmetic::mul_add_mul::mul_add_mul_helper;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use core::cmp::min;
use core::ops::{Mul, MulAssign};
use malachite_base::max;
use malachite_base::num::arithmetic::traits::Sign;
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, NegativeZero, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

// The parts of a finite nonzero value, whose exponents are `a_exponent` and `b_exponent`, as a
// Gaussian integer times 2^e; the Gaussian integer and e are returned. The result is `None` if the
// parts have fewer than `threshold` bits, or if their positions are so different that
// `GaussianInteger` arithmetic would not be faster than working with the parts.
pub(crate) fn gaussian_mantissa(
    (a_sign, a_exponent, a_significand): (bool, i64, &Natural),
    (b_sign, b_exponent, b_significand): (bool, i64, &Natural),
    threshold: u64,
) -> Option<(GaussianInteger, i64)> {
    const MAX_EXPONENT_GAP: u64 = 2 * 64;
    const MAX_PADDING: u64 = 4 * 64;
    let a_bits = a_significand.significant_bits();
    let b_bits = b_significand.significant_bits();
    if a_bits < threshold
        || b_bits < threshold
        || a_exponent.abs_diff(b_exponent) > MAX_EXPONENT_GAP
    {
        return None;
    }
    let a_low = a_exponent - i64::exact_from(a_bits);
    let b_low = b_exponent - i64::exact_from(b_bits);
    if a_low.abs_diff(b_low) > MAX_PADDING {
        return None;
    }
    let low = min(a_low, b_low);
    let part = |sign, significand: &Natural, part_low: i64| {
        Integer::from_sign_and_abs(sign, significand << part_low.abs_diff(low))
    };
    Some((
        GaussianInteger {
            real: part(a_sign, a_significand, a_low),
            imaginary: part(b_sign, b_significand, b_low),
        },
        low,
    ))
}

// `gaussian_mantissa` of a `ComplexFloat`, or `None` if a part is zero, infinite, or NaN.
pub(crate) fn complex_float_mantissa(
    z: &ComplexFloat,
    threshold: u64,
) -> Option<(GaussianInteger, i64)> {
    if let (
        Float(Finite {
            sign: a_sign,
            exponent: a_exponent,
            significand: a_significand,
            ..
        }),
        Float(Finite {
            sign: b_sign,
            exponent: b_exponent,
            significand: b_significand,
            ..
        }),
    ) = (&z.real, &z.imaginary)
    {
        gaussian_mantissa(
            (*a_sign, i64::from(*a_exponent), a_significand),
            (*b_sign, i64::from(*b_exponent), b_significand),
            threshold,
        )
    } else {
        None
    }
}

// m * 2^e, rounded once. A zero has the sign that an exact cancellation of nonzero values gives.
fn round_scaled_integer(m: Integer, e: i64, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    if m == 0u32 {
        return (
            if rm == Floor {
                Float::NEGATIVE_ZERO
            } else {
                Float::ZERO
            },
            Equal,
        );
    }
    let (mut x, o) = Float::from_integer_prec_round(m, prec, rm);
    let o = x.shl_prec_round_assign_helper(e, prec, rm, o);
    (x, o)
}

pub(crate) fn round_scaled_gaussian_integer(
    z: GaussianInteger,
    e: i64,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let (real, o_re) = round_scaled_integer(z.real, e, prec_re, rm_re);
    let (imaginary, o_im) = round_scaled_integer(z.imaginary, e, prec_im, rm_im);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

// The product of a + bi and c + di, at least one of which has an infinite part, when both parts of
// the product are NaN according to the formula (ac - bd) + (ad + bc)i. This is the algorithm in
// section G.5.1 of the C99 standard, as in `mul_infinite` from `mul.c`, MPC 1.4.1. The parts of an
// infinite operand are replaced by 1 or 0, depending on whether they are infinite, with their
// signs; in the other operand, a NaN is replaced by 0. The infinities of the product have the signs
// of the parts of the product of the resulting values, and a zero there becomes a NaN here.
pub(crate) fn recover_infinite_product<T: ComplexPart + Infinity + NaN + NegativeInfinity>(
    (a, b): (&T, &T),
    (c, d): (&T, &T),
) -> (T, T) {
    let signs = |x: &T, y: &T| {
        let infinite = abs_is_infinite(x, y);
        [x, y].map(|p| {
            if p.part_is_nan() || p.part_is_zero() || infinite && !p.part_is_infinite() {
                0i8
            } else if p.part_is_negative() {
                -1
            } else {
                1
            }
        })
    };
    let [a, b] = signs(a, b);
    let [c, d] = signs(c, d);
    let part = |s: i8| match s.sign() {
        Less => T::NEGATIVE_INFINITY,
        Equal => T::NAN,
        Greater => T::INFINITY,
    };
    (part(a * c - b * d), part(a * d + b * c))
}

// This is equivalent to `mpc_mul` from `mul.c`, MPC 1.4.1, except that MPC multiplies infinities
// incorrectly in some cases: its product depends on the order of the factors.
pub(crate) fn mul_helper(
    x: &ComplexFloat,
    y: &ComplexFloat,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    if core::ptr::eq(x, y) {
        return square_helper(x, precs, rms);
    }
    // Multiplying as Gaussian integers is usually faster even when the parts are small and
    // `GaussianInteger` uses four multiplications, so there is no threshold.
    if let Some((x, x_e)) = complex_float_mantissa(x, 0)
        && let Some((y, y_e)) = complex_float_mantissa(y, 0)
    {
        return round_scaled_gaussian_integer(x * y, x_e + y_e, precs, rms);
    }
    let (a, b) = (&x.real, &x.imaginary);
    let (c, d) = (&y.real, &y.imaginary);
    let (real, o_re) = mul_add_mul_helper(a, c, b, d, true, precs.0, rms.0);
    let (imaginary, o_im) = mul_add_mul_helper(a, d, b, c, false, precs.1, rms.1);
    if real.is_nan() && imaginary.is_nan() && (abs_is_infinite(a, b) || abs_is_infinite(c, d)) {
        let (real, imaginary) = recover_infinite_product((a, b), (c, d));
        return (ComplexFloat { real, imaginary }, Equal, Equal);
    }
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

// The precision of both parts of the product of two `ComplexFloat`s when none is specified. Each
// part of the product depends on all of the parts of the factors.
pub(crate) fn product_prec(x: &ComplexFloat, y: &ComplexFloat) -> u64 {
    max!(
        x.real.significant_bits(),
        x.imaginary.significant_bits(),
        y.real.significant_bits(),
        y.imaginary.significant_bits()
    )
}

impl ComplexFloat {
    /// Multiplies two [`ComplexFloat`]s, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Both are
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded product are less than, equal to, or greater than those of the
    /// exact product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::mul_round`] instead. If both of
    /// these things are true, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_prec_round(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "9.00-2.7969i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_round(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "9.0111389-2.88i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_prec_round(
        self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_helper(&self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Multiplies two [`ComplexFloat`]s, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// first is taken by value and the second by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded product are less than, equal
    /// to, or greater than those of the exact product. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::mul_round`] instead. If both of
    /// these things are true, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_prec_round_val_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "9.00-2.7969i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_round_val_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "9.0111389-2.88i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    #[inline]
    pub fn mul_prec_round_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_helper(&self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Multiplies two [`ComplexFloat`]s, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// first is taken by reference and the second by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded product are less than, equal
    /// to, or greater than those of the exact product. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::mul_round`] instead. If both of
    /// these things are true, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_prec_round_ref_val(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "9.00-2.7969i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_round_ref_val(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "9.0111389-2.88i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_prec_round_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Multiplies two [`ComplexFloat`]s, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Both are
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded product are less than, equal to, or greater than those of the
    /// exact product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::mul_round`] instead. If both of
    /// these things are true, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_prec_round_ref_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "9.00-2.7969i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_round_ref_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "9.0111389-2.88i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    #[inline]
    pub fn mul_prec_round_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_helper(self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Multiplies a [`ComplexFloat`] by a [`ComplexFloat`] in place, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexFloat`] on the right-hand side is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded product are less than, equal to, or greater than those of the exact product.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::mul_round`] instead. If both of
    /// these things are true, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_prec_round_assign(y.clone(), 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "9.00-2.7969i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_prec_round_assign(y, 20, 5, Nearest, Up),
    ///     (Greater, Less)
    /// );
    /// assert_eq!(x.to_string(), "9.0111389-2.88i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_prec_round_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = mul_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by a [`ComplexFloat`] in place, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexFloat`] on the right-hand side is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded product are less than, equal to, or greater than those of the exact product.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::mul_round`] instead. If both of
    /// these things are true, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_prec_round_assign_ref(&y, 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "9.00-2.7969i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_prec_round_assign_ref(&y, 20, 5, Nearest, Up),
    ///     (Greater, Less)
    /// );
    /// assert_eq!(x.to_string(), "9.0111389-2.88i");
    /// ```
    pub fn mul_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = mul_helper(self, other, (prec_re, prec_im), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies two [`ComplexFloat`]s, rounding each part of the result to the nearest value of
    /// the specified precision: `prec_re` for the real part and `prec_im` for the imaginary part.
    /// Both are taken by value. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded product are less than, equal to, or greater than those of
    /// the exact product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::mul_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the
    /// inputs, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_prec(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "9.00-2.7969i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "9.0111389-2.75i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_prec(self, other: Self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        mul_helper(&self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Multiplies two [`ComplexFloat`]s, rounding each part of the result to the nearest value of
    /// the specified precision: `prec_re` for the real part and `prec_im` for the imaginary part.
    /// The first is taken by value and the second by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded product are less
    /// than, equal to, or greater than those of the exact product. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::mul_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the
    /// inputs, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_prec_val_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "9.00-2.7969i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "9.0111389-2.75i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[inline]
    pub fn mul_prec_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_helper(&self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Multiplies two [`ComplexFloat`]s, rounding each part of the result to the nearest value of
    /// the specified precision: `prec_re` for the real part and `prec_im` for the imaginary part.
    /// The first is taken by reference and the second by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded product are less
    /// than, equal to, or greater than those of the exact product. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::mul_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the
    /// inputs, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_prec_ref_val(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "9.00-2.7969i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "9.0111389-2.75i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_prec_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Multiplies two [`ComplexFloat`]s, rounding each part of the result to the nearest value of
    /// the specified precision: `prec_re` for the real part and `prec_im` for the imaginary part.
    /// Both are taken by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded product are less than, equal to, or greater than
    /// those of the exact product. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::mul_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the
    /// inputs, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_prec_ref_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "9.00-2.7969i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "9.0111389-2.75i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[inline]
    pub fn mul_prec_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_helper(self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Multiplies a [`ComplexFloat`] by a [`ComplexFloat`] in place, rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. The [`ComplexFloat`] on the right-hand side is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded product are less than, equal to, or greater than those of the exact product.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::mul_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the
    /// inputs, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.mul_prec_assign(y.clone(), 5, 10), (Less, Greater));
    /// assert_eq!(x.to_string(), "9.00-2.7969i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.mul_prec_assign(y, 20, 5), (Greater, Greater));
    /// assert_eq!(x.to_string(), "9.0111389-2.75i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_prec_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = mul_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest));
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by a [`ComplexFloat`] in place, rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. The [`ComplexFloat`] on the right-hand side is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded product are less than, equal to, or greater than those of the exact
    /// product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::mul_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the
    /// inputs, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.mul_prec_assign_ref(&y, 5, 10), (Less, Greater));
    /// assert_eq!(x.to_string(), "9.00-2.7969i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.mul_prec_assign_ref(&y, 20, 5), (Greater, Greater));
    /// assert_eq!(x.to_string(), "9.0111389-2.75i");
    /// ```
    pub fn mul_prec_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = mul_helper(self, other, (prec_re, prec_im), (Nearest, Nearest));
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies two [`ComplexFloat`]s, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. The precision of both parts of the result is the maximum of the
    /// precisions of all the parts of the inputs. Both are taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded product are
    /// less than, equal to, or greater than those of the exact product. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_round(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "9.011138797-2.797033519i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_round(y, Up, Down);
    /// assert_eq!(z.to_string(), "9.011138916-2.797033519i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_round(
        self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = product_prec(&self, &other);
        mul_helper(&self, &other, (prec, prec), (rm_re, rm_im))
    }

    /// Multiplies two [`ComplexFloat`]s, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. The precision of both parts of the result is the maximum of the
    /// precisions of all the parts of the inputs. The first is taken by value and the second by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded product are less than, equal to, or greater than those of the exact
    /// product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_round_val_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "9.011138797-2.797033519i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_round_val_ref(&y, Up, Down);
    /// assert_eq!(z.to_string(), "9.011138916-2.797033519i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    pub fn mul_round_val_ref(
        self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = product_prec(&self, other);
        mul_helper(&self, other, (prec, prec), (rm_re, rm_im))
    }

    /// Multiplies two [`ComplexFloat`]s, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. The precision of both parts of the result is the maximum of the
    /// precisions of all the parts of the inputs. The first is taken by reference and the second by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded product are less than, equal to, or greater than those of the exact product.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_round_ref_val(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "9.011138797-2.797033519i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_round_ref_val(y, Up, Down);
    /// assert_eq!(z.to_string(), "9.011138916-2.797033519i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_round_ref_val(
        &self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = product_prec(self, &other);
        mul_helper(self, &other, (prec, prec), (rm_re, rm_im))
    }

    /// Multiplies two [`ComplexFloat`]s, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. The precision of both parts of the result is the maximum of the
    /// precisions of all the parts of the inputs. Both are taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded product
    /// are less than, equal to, or greater than those of the exact product. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_round_ref_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "9.011138797-2.797033519i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_round_ref_ref(&y, Up, Down);
    /// assert_eq!(z.to_string(), "9.011138916-2.797033519i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    pub fn mul_round_ref_ref(
        &self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = product_prec(self, other);
        mul_helper(self, other, (prec, prec), (rm_re, rm_im))
    }

    /// Multiplies a [`ComplexFloat`] by a [`ComplexFloat`] in place, rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the
    /// result is the maximum of the precisions of all the parts of the inputs. The [`ComplexFloat`]
    /// on the right-hand side is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded product are less than, equal to, or
    /// greater than those of the exact product. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_round_assign(y.clone(), Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "9.011138797-2.797033519i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.mul_round_assign(y, Up, Down), (Greater, Greater));
    /// assert_eq!(x.to_string(), "9.011138916-2.797033519i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_round_assign(
        &mut self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = product_prec(self, &other);
        let (result, o_re, o_im) = mul_helper(self, &other, (prec, prec), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by a [`ComplexFloat`] in place, rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the
    /// result is the maximum of the precisions of all the parts of the inputs. The [`ComplexFloat`]
    /// on the right-hand side is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded product are less than, equal
    /// to, or greater than those of the exact product. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r+1}$.
    /// - If $\Re(xy)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using `*` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.mul_round_assign_ref(&y, Floor, Ceiling), (Less, Greater));
    /// assert_eq!(x.to_string(), "9.011138797-2.797033519i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.mul_round_assign_ref(&y, Up, Down), (Greater, Greater));
    /// assert_eq!(x.to_string(), "9.011138916-2.797033519i");
    /// ```
    pub fn mul_round_assign_ref(
        &mut self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = product_prec(self, other);
        let (result, o_re, o_im) = mul_helper(self, other, (prec, prec), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }
}

impl Mul<Self> for ComplexFloat {
    type Output = Self;

    /// Multiplies two [`ComplexFloat`]s, taking both by value. The precision of both parts of the
    /// result is the maximum of the precisions of all the parts of the inputs. The parts are
    /// rounded to nearest.
    ///
    /// $$
    /// f(x,y) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::mul_round`] instead.
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         * ComplexFloat::from_str("0.5+3.0i").unwrap())
    ///     .to_string(),
    ///     "6.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         * ComplexFloat::from_str("1.0+2.0i").unwrap())
    ///     .to_string(),
    ///     "Infinity+Infinity*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: Self) -> Self {
        self.mul_round(other, Nearest, Nearest).0
    }
}

impl Mul<&Self> for ComplexFloat {
    type Output = Self;

    /// Multiplies two [`ComplexFloat`]s, taking the first by value and the second by reference. The
    /// precision of both parts of the result is the maximum of the precisions of all the parts of
    /// the inputs. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::mul_round`] instead.
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         * &ComplexFloat::from_str("0.5+3.0i").unwrap())
    ///         .to_string(),
    ///     "6.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         * &ComplexFloat::from_str("1.0+2.0i").unwrap())
    ///         .to_string(),
    ///     "Infinity+Infinity*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: &Self) -> Self {
        self.mul_round_val_ref(other, Nearest, Nearest).0
    }
}

impl Mul<ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Multiplies two [`ComplexFloat`]s, taking the first by reference and the second by value. The
    /// precision of both parts of the result is the maximum of the precisions of all the parts of
    /// the inputs. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::mul_round`] instead.
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         * ComplexFloat::from_str("0.5+3.0i").unwrap())
    ///     .to_string(),
    ///     "6.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         * ComplexFloat::from_str("1.0+2.0i").unwrap())
    ///     .to_string(),
    ///     "Infinity+Infinity*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: ComplexFloat) -> ComplexFloat {
        self.mul_round_ref_val(other, Nearest, Nearest).0
    }
}

impl Mul<&ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Multiplies two [`ComplexFloat`]s, taking both by reference. The precision of both parts of
    /// the result is the maximum of the precisions of all the parts of the inputs. The parts are
    /// rounded to nearest.
    ///
    /// $$
    /// f(x,y) = xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::mul_round`] instead.
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         * &ComplexFloat::from_str("0.5+3.0i").unwrap())
    ///         .to_string(),
    ///     "6.0+4.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         * &ComplexFloat::from_str("1.0+2.0i").unwrap())
    ///         .to_string(),
    ///     "Infinity+Infinity*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: &ComplexFloat) -> ComplexFloat {
        self.mul_round_ref_ref(other, Nearest, Nearest).0
    }
}

impl MulAssign<Self> for ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by a [`ComplexFloat`] in place, taking the [`ComplexFloat`] on
    /// the right-hand side by value. The precision of both parts of the result is the maximum of
    /// the precisions of all the parts of the inputs. The parts are rounded to nearest.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::mul_round`] instead.
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// x *= ComplexFloat::from_str("0.5+3.0i").unwrap();
    /// assert_eq!(x.to_string(), "6.0+4.0i");
    /// ```
    #[inline]
    fn mul_assign(&mut self, other: Self) {
        self.mul_round_assign(other, Nearest, Nearest);
    }
}

impl MulAssign<&Self> for ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by a [`ComplexFloat`] in place, taking the [`ComplexFloat`] on
    /// the right-hand side by reference. The precision of both parts of the result is the maximum
    /// of the precisions of all the parts of the inputs. The parts are rounded to nearest.
    ///
    /// $$
    /// x \gets xy+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $\Re(xy)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy)$ and $p_i$ in place of $\Re(xy)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Each part is computed exactly and rounded once. Infinities are
    /// handled as in Annex G of the C99 standard: a value with an infinite part is an infinity,
    /// even if its other part is NaN, and the product of an infinity and a value that is neither
    /// zero nor NaN always has an infinite part. When the formula makes both parts of such a
    /// product NaN, some of the parts are replaced by infinities whose signs are chosen as if every
    /// infinite part were $\pm 1$, and every finite part of the infinite factor zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::mul_round`] instead.
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::mul_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// x *= &ComplexFloat::from_str("0.5+3.0i").unwrap();
    /// assert_eq!(x.to_string(), "6.0+4.0i");
    /// ```
    #[inline]
    fn mul_assign(&mut self, other: &Self) {
        self.mul_round_assign_ref(other, Nearest, Nearest);
    }
}
