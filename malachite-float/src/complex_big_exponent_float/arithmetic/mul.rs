// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::InnerBigExponentFloat::Finite;
use crate::big_exponent_float::arithmetic::add::round_optional;
use crate::big_exponent_float::arithmetic::mul_add_mul::mul_add_mul_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::square::square_helper;
use crate::complex_float::arithmetic::mul::{gaussian_mantissa, recover_infinite_product};
use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use alloc::borrow::Cow;
use core::cmp::Ordering::{self, *};
use core::ops::{Mul, MulAssign};
use malachite_base::num::arithmetic::traits::UnsignedAbs;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;

// How to round a part: to a precision, or, if this is `None`, not at all.
pub(crate) type PartRounding = Option<(u64, RoundingMode)>;

// The parts of a finite value with nonzero parts, as a Gaussian integer times 2^e, if they are
// large and balanced; see `gaussian_mantissa`.
pub(crate) fn complex_big_exponent_float_mantissa(
    z: &ComplexBigExponentFloat,
    threshold: u64,
) -> Option<(GaussianInteger, Integer)> {
    if let (
        BigExponentFloat(Finite {
            sign: a_sign,
            exponent: a_exponent,
            significand: a_significand,
        }),
        BigExponentFloat(Finite {
            sign: b_sign,
            exponent: b_exponent,
            significand: b_significand,
        }),
    ) = (&z.real, &z.imaginary)
    {
        // The exponents are taken relative to that of the real part.
        let (z, e) = gaussian_mantissa(
            (*a_sign, 0, a_significand),
            (
                *b_sign,
                i64::try_from(&(b_exponent - a_exponent)).ok()?,
                b_significand,
            ),
            threshold,
        )?;
        Some((z, a_exponent + Integer::from(e)))
    } else {
        None
    }
}

pub(crate) fn round_scaled_gaussian_integer(
    z: GaussianInteger,
    e: &Integer,
    (rounding_re, rounding_im): (PartRounding, PartRounding),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    let round = |m: Integer, rounding| {
        let x = if m == 0u32 {
            BigExponentFloat::ZERO
        } else {
            let sign = m > 0u32;
            let m = m.unsigned_abs();
            BigExponentFloat::from_parts(sign, e + Integer::from(m.significant_bits()), m)
        };
        round_optional(x, rounding)
    };
    let (real, o_re) = round(z.real, rounding_re);
    let (imaginary, o_im) = round(z.imaginary, rounding_im);
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

// See the function of the same name for `ComplexFloat`s.
pub(crate) fn mul_helper(
    x: &ComplexBigExponentFloat,
    y: &ComplexBigExponentFloat,
    roundings: (PartRounding, PartRounding),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    if core::ptr::eq(x, y) {
        return square_helper(x, roundings);
    }
    if let Some((x, x_e)) = complex_big_exponent_float_mantissa(x, 0)
        && let Some((y, y_e)) = complex_big_exponent_float_mantissa(y, 0)
    {
        return round_scaled_gaussian_integer(x * y, &(x_e + y_e), roundings);
    }
    let [a, b, c, d] = [&x.real, &x.imaginary, &y.real, &y.imaginary].map(Cow::Borrowed);
    let (real, o_re) = mul_add_mul_helper(
        a.clone(),
        c.clone(),
        b.clone(),
        d.clone(),
        true,
        roundings.0,
    );
    let (imaginary, o_im) = mul_add_mul_helper(a, d, b, c, false, roundings.1);
    if real.is_nan()
        && imaginary.is_nan()
        && (abs_is_infinite(&x.real, &x.imaginary) || abs_is_infinite(&y.real, &y.imaginary))
    {
        let (real, imaginary) =
            recover_infinite_product((&x.real, &x.imaginary), (&y.real, &y.imaginary));
        return (ComplexBigExponentFloat { real, imaginary }, Equal, Equal);
    }
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Multiplies two [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Both
    /// are taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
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
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_prec`] instead. If you want the exact product, consider using
    /// `*` instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_prec_round(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "9.00-2.797i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_round(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "9.011139-2.88i");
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
        mul_helper(
            &self,
            &other,
            (Some((prec_re, rm_re)), Some((prec_im, rm_im))),
        )
    }

    /// Multiplies two [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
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
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_prec`] instead. If you want the exact product, consider using
    /// `*` instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_prec_round_val_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "9.00-2.797i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_round_val_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "9.011139-2.88i");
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
        mul_helper(
            &self,
            other,
            (Some((prec_re, rm_re)), Some((prec_im, rm_im))),
        )
    }

    /// Multiplies two [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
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
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_prec`] instead. If you want the exact product, consider using
    /// `*` instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_prec_round_ref_val(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "9.00-2.797i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_round_ref_val(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "9.011139-2.88i");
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
        mul_helper(
            self,
            &other,
            (Some((prec_re, rm_re)), Some((prec_im, rm_im))),
        )
    }

    /// Multiplies two [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Both
    /// are taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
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
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_prec`] instead. If you want the exact product, consider using
    /// `*` instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_prec_round_ref_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "9.00-2.797i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_round_ref_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "9.011139-2.88i");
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
        mul_helper(
            self,
            other,
            (Some((prec_re, rm_re)), Some((prec_im, rm_im))),
        )
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`ComplexBigExponentFloat`] in place, rounding
    /// each part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] on the right-hand side
    /// is taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded product are less than, equal to, or greater than those of the
    /// exact product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_prec`] instead. If you want the exact product, consider using
    /// `*` instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_prec_round_assign(y.clone(), 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "9.00-2.797i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_prec_round_assign(y, 20, 5, Nearest, Up),
    ///     (Greater, Less)
    /// );
    /// assert_eq!(x.to_string(), "9.011139-2.88i");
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
        let (result, o_re, o_im) = mul_helper(
            self,
            &other,
            (Some((prec_re, rm_re)), Some((prec_im, rm_im))),
        );
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`ComplexBigExponentFloat`] in place, rounding
    /// each part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] on the right-hand side
    /// is taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded product are less than, equal to, or greater than those of the
    /// exact product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_prec`] instead. If you want the exact product, consider using
    /// `*` instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_prec_round_assign_ref(&y, 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "9.00-2.797i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.mul_prec_round_assign_ref(&y, 20, 5, Nearest, Up),
    ///     (Greater, Less)
    /// );
    /// assert_eq!(x.to_string(), "9.011139-2.88i");
    /// ```
    pub fn mul_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = mul_helper(
            self,
            other,
            (Some((prec_re, rm_re)), Some((prec_im, rm_im))),
        );
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies two [`ComplexBigExponentFloat`]s, rounding each part of the result to the nearest
    /// value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. Both are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded product are less than, equal to, or
    /// greater than those of the exact product. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::mul_prec_round`] instead. If you want the exact product, consider
    /// using `*` instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_prec(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "9.00-2.797i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "9.011139-2.75i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_prec(self, other: Self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        mul_helper(
            &self,
            &other,
            (Some((prec_re, Nearest)), Some((prec_im, Nearest))),
        )
    }

    /// Multiplies two [`ComplexBigExponentFloat`]s, rounding each part of the result to the nearest
    /// value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. The first is taken by value and the second by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded product
    /// are less than, equal to, or greater than those of the exact product. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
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
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::mul_prec_round`] instead. If you want the exact product, consider
    /// using `*` instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().mul_prec_val_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "9.00-2.797i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "9.011139-2.75i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[inline]
    pub fn mul_prec_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_helper(
            &self,
            other,
            (Some((prec_re, Nearest)), Some((prec_im, Nearest))),
        )
    }

    /// Multiplies two [`ComplexBigExponentFloat`]s, rounding each part of the result to the nearest
    /// value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. The first is taken by reference and the second by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded product
    /// are less than, equal to, or greater than those of the exact product. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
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
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::mul_prec_round`] instead. If you want the exact product, consider
    /// using `*` instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_prec_ref_val(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "9.00-2.797i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "9.011139-2.75i");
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
        mul_helper(
            self,
            &other,
            (Some((prec_re, Nearest)), Some((prec_im, Nearest))),
        )
    }

    /// Multiplies two [`ComplexBigExponentFloat`]s, rounding each part of the result to the nearest
    /// value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. Both are taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded product are less than, equal to, or
    /// greater than those of the exact product. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::mul_prec_round`] instead. If you want the exact product, consider
    /// using `*` instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.mul_prec_ref_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "9.00-2.797i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.mul_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "9.011139-2.75i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[inline]
    pub fn mul_prec_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_helper(
            self,
            other,
            (Some((prec_re, Nearest)), Some((prec_im, Nearest))),
        )
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`ComplexBigExponentFloat`] in place, rounding
    /// each part of the result to the nearest value of the specified precision: `prec_re` for the
    /// real part and `prec_im` for the imaginary part. The [`ComplexBigExponentFloat`] on the
    /// right-hand side is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded product are less than, equal to, or greater than
    /// those of the exact product. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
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
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::mul_prec_round`] instead. If you want the exact product, consider
    /// using `*` instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.mul_prec_assign(y.clone(), 5, 10), (Less, Greater));
    /// assert_eq!(x.to_string(), "9.00-2.797i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.mul_prec_assign(y, 20, 5), (Greater, Greater));
    /// assert_eq!(x.to_string(), "9.011139-2.75i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_prec_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = mul_helper(
            self,
            &other,
            (Some((prec_re, Nearest)), Some((prec_im, Nearest))),
        );
        *self = result;
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by a [`ComplexBigExponentFloat`] in place, rounding
    /// each part of the result to the nearest value of the specified precision: `prec_re` for the
    /// real part and `prec_im` for the imaginary part. The [`ComplexBigExponentFloat`] on the
    /// right-hand side is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded product are less than, equal to, or
    /// greater than those of the exact product. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::mul_prec_round`] instead. If you want the exact product, consider
    /// using `*` instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.mul_prec_assign_ref(&y, 5, 10), (Less, Greater));
    /// assert_eq!(x.to_string(), "9.00-2.797i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.mul_prec_assign_ref(&y, 20, 5), (Greater, Greater));
    /// assert_eq!(x.to_string(), "9.011139-2.75i");
    /// ```
    pub fn mul_prec_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = mul_helper(
            self,
            other,
            (Some((prec_re, Nearest)), Some((prec_im, Nearest))),
        );
        *self = result;
        (o_re, o_im)
    }
}

impl Mul<Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Multiplies two [`ComplexBigExponentFloat`]s, taking both by value. The product is exact.
    ///
    /// $$
    /// f(x,y) = xy.
    /// $$
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and the product of an
    /// infinity and a value that is neither zero nor NaN always has an infinite part. When the
    /// formula makes both parts of such a product NaN, some of the parts are replaced by infinities
    /// whose signs are chosen as if every infinite part were $\pm 1$, and every finite part of the
    /// infinite factor zero.
    ///
    /// The significand of a part of the product can span the gap between the exponents of the two
    /// products that it is made of, so parts whose exponents are far apart may give a large
    /// product. To bound its size, use [`ComplexBigExponentFloat::mul_prec_round`] or
    /// [`ComplexBigExponentFloat::mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`, plus the largest difference between the
    /// exponents of $ac$ and $bd$, and of $ad$ and $bc$.
    ///
    /// # Panics
    /// Panics if the exponents of $ac$ and $bd$, and of $ad$ and $bc$ differ by $2^{64}$ or more,
    /// unless one of the products is zero, infinite, or NaN.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap()
    ///         * ComplexBigExponentFloat::from_str("0.5+3.0i").unwrap())
    ///     .to_string(),
    ///     "6.75+3.5i"
    /// );
    /// assert_eq!(
    ///     (ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap()
    ///         * ComplexBigExponentFloat::from_str("1.0+2.0i").unwrap())
    ///     .to_string(),
    ///     "Infinity+Infinity*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: Self) -> Self {
        mul_helper(&self, &other, (None, None)).0
    }
}

impl Mul<&Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Multiplies two [`ComplexBigExponentFloat`]s, taking the first by value and the second by
    /// reference. The product is exact.
    ///
    /// $$
    /// f(x,y) = xy.
    /// $$
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and the product of an
    /// infinity and a value that is neither zero nor NaN always has an infinite part. When the
    /// formula makes both parts of such a product NaN, some of the parts are replaced by infinities
    /// whose signs are chosen as if every infinite part were $\pm 1$, and every finite part of the
    /// infinite factor zero.
    ///
    /// The significand of a part of the product can span the gap between the exponents of the two
    /// products that it is made of, so parts whose exponents are far apart may give a large
    /// product. To bound its size, use [`ComplexBigExponentFloat::mul_prec_round`] or
    /// [`ComplexBigExponentFloat::mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`, plus the largest difference between the
    /// exponents of $ac$ and $bd$, and of $ad$ and $bc$.
    ///
    /// # Panics
    /// Panics if the exponents of $ac$ and $bd$, and of $ad$ and $bc$ differ by $2^{64}$ or more,
    /// unless one of the products is zero, infinite, or NaN.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap()
    ///         * &ComplexBigExponentFloat::from_str("0.5+3.0i").unwrap())
    ///         .to_string(),
    ///     "6.75+3.5i"
    /// );
    /// assert_eq!(
    ///     (ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap()
    ///         * &ComplexBigExponentFloat::from_str("1.0+2.0i").unwrap())
    ///         .to_string(),
    ///     "Infinity+Infinity*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: &Self) -> Self {
        mul_helper(&self, other, (None, None)).0
    }
}

impl Mul<ComplexBigExponentFloat> for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Multiplies two [`ComplexBigExponentFloat`]s, taking the first by reference and the second by
    /// value. The product is exact.
    ///
    /// $$
    /// f(x,y) = xy.
    /// $$
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and the product of an
    /// infinity and a value that is neither zero nor NaN always has an infinite part. When the
    /// formula makes both parts of such a product NaN, some of the parts are replaced by infinities
    /// whose signs are chosen as if every infinite part were $\pm 1$, and every finite part of the
    /// infinite factor zero.
    ///
    /// The significand of a part of the product can span the gap between the exponents of the two
    /// products that it is made of, so parts whose exponents are far apart may give a large
    /// product. To bound its size, use [`ComplexBigExponentFloat::mul_prec_round`] or
    /// [`ComplexBigExponentFloat::mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`, plus the largest difference between the
    /// exponents of $ac$ and $bd$, and of $ad$ and $bc$.
    ///
    /// # Panics
    /// Panics if the exponents of $ac$ and $bd$, and of $ad$ and $bc$ differ by $2^{64}$ or more,
    /// unless one of the products is zero, infinite, or NaN.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap()
    ///         * ComplexBigExponentFloat::from_str("0.5+3.0i").unwrap())
    ///     .to_string(),
    ///     "6.75+3.5i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap()
    ///         * ComplexBigExponentFloat::from_str("1.0+2.0i").unwrap())
    ///     .to_string(),
    ///     "Infinity+Infinity*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: ComplexBigExponentFloat) -> ComplexBigExponentFloat {
        mul_helper(self, &other, (None, None)).0
    }
}

impl Mul<&ComplexBigExponentFloat> for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Multiplies two [`ComplexBigExponentFloat`]s, taking both by reference. The product is exact.
    ///
    /// $$
    /// f(x,y) = xy.
    /// $$
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and the product of an
    /// infinity and a value that is neither zero nor NaN always has an infinite part. When the
    /// formula makes both parts of such a product NaN, some of the parts are replaced by infinities
    /// whose signs are chosen as if every infinite part were $\pm 1$, and every finite part of the
    /// infinite factor zero.
    ///
    /// The significand of a part of the product can span the gap between the exponents of the two
    /// products that it is made of, so parts whose exponents are far apart may give a large
    /// product. To bound its size, use [`ComplexBigExponentFloat::mul_prec_round`] or
    /// [`ComplexBigExponentFloat::mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`, plus the largest difference between the
    /// exponents of $ac$ and $bd$, and of $ad$ and $bc$.
    ///
    /// # Panics
    /// Panics if the exponents of $ac$ and $bd$, and of $ad$ and $bc$ differ by $2^{64}$ or more,
    /// unless one of the products is zero, infinite, or NaN.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap()
    ///         * &ComplexBigExponentFloat::from_str("0.5+3.0i").unwrap())
    ///         .to_string(),
    ///     "6.75+3.5i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap()
    ///         * &ComplexBigExponentFloat::from_str("1.0+2.0i").unwrap())
    ///         .to_string(),
    ///     "Infinity+Infinity*i"
    /// );
    /// ```
    #[inline]
    fn mul(self, other: &ComplexBigExponentFloat) -> ComplexBigExponentFloat {
        mul_helper(self, other, (None, None)).0
    }
}

impl MulAssign<Self> for ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by a [`ComplexBigExponentFloat`] in place, taking
    /// the [`ComplexBigExponentFloat`] on the right-hand side by value. The product is exact.
    ///
    /// $$
    /// x \gets xy.
    /// $$
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and the product of an
    /// infinity and a value that is neither zero nor NaN always has an infinite part. When the
    /// formula makes both parts of such a product NaN, some of the parts are replaced by infinities
    /// whose signs are chosen as if every infinite part were $\pm 1$, and every finite part of the
    /// infinite factor zero.
    ///
    /// The significand of a part of the product can span the gap between the exponents of the two
    /// products that it is made of, so parts whose exponents are far apart may give a large
    /// product. To bound its size, use [`ComplexBigExponentFloat::mul_prec_round`] or
    /// [`ComplexBigExponentFloat::mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`, plus the largest difference between the
    /// exponents of $ac$ and $bd$, and of $ad$ and $bc$.
    ///
    /// # Panics
    /// Panics if the exponents of $ac$ and $bd$, and of $ad$ and $bc$ differ by $2^{64}$ or more,
    /// unless one of the products is zero, infinite, or NaN.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x *= ComplexBigExponentFloat::from_str("0.5+3.0i").unwrap();
    /// assert_eq!(x.to_string(), "6.75+3.5i");
    /// ```
    #[inline]
    fn mul_assign(&mut self, other: Self) {
        *self = &*self * &other;
    }
}

impl MulAssign<&Self> for ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by a [`ComplexBigExponentFloat`] in place, taking
    /// the [`ComplexBigExponentFloat`] on the right-hand side by reference. The product is exact.
    ///
    /// $$
    /// x \gets xy.
    /// $$
    ///
    /// If the factors are $a+bi$ and $c+di$, the real part of the product is $ac-bd$ and the
    /// imaginary part is $ad+bc$. Infinities are handled as in Annex G of the C99 standard: a value
    /// with an infinite part is an infinity, even if its other part is NaN, and the product of an
    /// infinity and a value that is neither zero nor NaN always has an infinite part. When the
    /// formula makes both parts of such a product NaN, some of the parts are replaced by infinities
    /// whose signs are chosen as if every infinite part were $\pm 1$, and every finite part of the
    /// infinite factor zero.
    ///
    /// The significand of a part of the product can span the gap between the exponents of the two
    /// products that it is made of, so parts whose exponents are far apart may give a large
    /// product. To bound its size, use [`ComplexBigExponentFloat::mul_prec_round`] or
    /// [`ComplexBigExponentFloat::mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`, plus the largest difference between the
    /// exponents of $ac$ and $bd$, and of $ad$ and $bc$.
    ///
    /// # Panics
    /// Panics if the exponents of $ac$ and $bd$, and of $ad$ and $bc$ differ by $2^{64}$ or more,
    /// unless one of the products is zero, infinite, or NaN.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x *= &ComplexBigExponentFloat::from_str("0.5+3.0i").unwrap();
    /// assert_eq!(x.to_string(), "6.75+3.5i");
    /// ```
    #[inline]
    fn mul_assign(&mut self, other: &Self) {
        *self = &*self * other;
    }
}
