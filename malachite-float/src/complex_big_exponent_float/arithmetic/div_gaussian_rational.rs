// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::div::div_helper;
use crate::complex_big_exponent_float::arithmetic::mul_gaussian_rational::add_div;
use crate::complex_float::arithmetic::mul::recover_infinite_product;
use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::{AbsSquared, UnsignedAbs};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::gaussian_rational::GaussianRational;

// See the function of the same name for `ComplexFloat`s.
fn div_gaussian_rational_helper(
    x: &ComplexBigExponentFloat,
    y: &GaussianRational,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    if *y == 0u32 {
        return div_helper(
            Some(x),
            &Natural::ONE,
            &ComplexBigExponentFloat::ZERO,
            precs,
            rms,
        );
    }
    let (a, b) = (&x.real, &x.imaginary);
    let numerator = y.numerator_ref();
    let norm = numerator.abs_squared().unsigned_abs();
    let n = Integer::from(y.denominator_ref());
    let c = &BigExponentFloat::from(&numerator.real * &n);
    let d = &BigExponentFloat::from(&numerator.imaginary * n);
    let (real, o_re) = add_div(a * c, b * d, &norm, false, precs.0, rms.0);
    let (imaginary, o_im) = add_div(b * c, a * d, &norm, true, precs.1, rms.1);
    if real.is_nan() && imaginary.is_nan() && abs_is_infinite(a, b) {
        let (real, imaginary) = recover_infinite_product((a, b), (c, &-d));
        return (ComplexBigExponentFloat { real, imaginary }, Equal, Equal);
    }
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Divides a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. Both are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded quotient are less than, equal to, or
    /// greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Since there is no negative zero, dividing by zero makes both parts
    /// NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::div_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.clone()
    ///         .div_gaussian_rational_prec_round(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.88-0.19556i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_prec_round(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-0.84416294-0.203i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn div_gaussian_rational_prec_round(
        self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        div_gaussian_rational_helper(&self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Divides a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value and the
    /// [`GaussianRational`] by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded quotient are less than, equal to, or greater
    /// than those of the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Since there is no negative zero, dividing by zero makes both parts
    /// NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::div_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .div_gaussian_rational_prec_round_val_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.88-0.19556i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_prec_round_val_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-0.84416294-0.203i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    #[inline]
    pub fn div_gaussian_rational_prec_round_val_ref(
        self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        div_gaussian_rational_helper(&self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Divides a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference and the
    /// [`GaussianRational`] by value. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded quotient are less than, equal to, or greater than
    /// those of the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Since there is no negative zero, dividing by zero makes both parts
    /// NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::div_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.div_gaussian_rational_prec_round_ref_val(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.88-0.19556i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_prec_round_ref_val(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-0.84416294-0.203i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn div_gaussian_rational_prec_round_ref_val(
        &self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        div_gaussian_rational_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Divides a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. Both are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded quotient are less than, equal
    /// to, or greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Since there is no negative zero, dividing by zero makes both parts
    /// NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::div_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_prec_round_ref_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.88-0.19556i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_prec_round_ref_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-0.84416294-0.203i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    #[inline]
    pub fn div_gaussian_rational_prec_round_ref_ref(
        &self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        div_gaussian_rational_helper(self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Divides a [`ComplexBigExponentFloat`] by a [`GaussianRational`] in place, rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianRational`] on the right-hand side is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Since there is no negative zero, dividing by zero makes both parts
    /// NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::div_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_prec_round_assign(y.clone(), 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.88-0.19556i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_prec_round_assign(y, 20, 5, Nearest, Up),
    ///     (Greater, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.84416294-0.203i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn div_gaussian_rational_prec_round_assign(
        &mut self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) =
            div_gaussian_rational_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }

    /// Divides a [`ComplexBigExponentFloat`] by a [`GaussianRational`] in place, rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianRational`] on the right-hand side is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Since there is no negative zero, dividing by zero makes both parts
    /// NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::div_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_prec_round_assign_ref(&y, 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.88-0.19556i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_prec_round_assign_ref(&y, 20, 5, Nearest, Up),
    ///     (Greater, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.84416294-0.203i");
    /// ```
    pub fn div_gaussian_rational_prec_round_assign_ref(
        &mut self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) =
            div_gaussian_rational_helper(self, other, (prec_re, prec_im), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }

    /// Divides a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. Both are taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded quotient are less
    /// than, equal to, or greater than those of the exact quotient. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Since there is no negative zero, dividing by zero makes both parts
    /// NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::div_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().div_gaussian_rational_prec(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "-0.844-0.19556i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.84416294-0.195i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn div_gaussian_rational_prec(
        self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        div_gaussian_rational_helper(&self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Divides a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. The [`ComplexBigExponentFloat`] is taken by value and the
    /// [`GaussianRational`] by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded quotient are less than, equal to, or greater
    /// than those of the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Since there is no negative zero, dividing by zero makes both parts
    /// NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::div_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().div_gaussian_rational_prec_val_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "-0.844-0.19556i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.84416294-0.195i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[inline]
    pub fn div_gaussian_rational_prec_val_ref(
        self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        div_gaussian_rational_helper(&self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Divides a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. The [`ComplexBigExponentFloat`] is taken by reference and
    /// the [`GaussianRational`] by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded quotient are less than, equal to, or greater
    /// than those of the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Since there is no negative zero, dividing by zero makes both parts
    /// NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::div_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_prec_ref_val(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "-0.844-0.19556i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.84416294-0.195i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn div_gaussian_rational_prec_ref_val(
        &self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        div_gaussian_rational_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Divides a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. Both are taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded quotient are less
    /// than, equal to, or greater than those of the exact quotient. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Since there is no negative zero, dividing by zero makes both parts
    /// NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::div_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_prec_ref_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "-0.844-0.19556i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.84416294-0.195i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    #[inline]
    pub fn div_gaussian_rational_prec_ref_ref(
        &self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        div_gaussian_rational_helper(self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Divides a [`ComplexBigExponentFloat`] by a [`GaussianRational`] in place, rounding each part
    /// of the result to the nearest value of the specified precision: `prec_re` for the real part
    /// and `prec_im` for the imaginary part. The [`GaussianRational`] on the right-hand side is
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded quotient are less than, equal to, or greater than those of
    /// the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Since there is no negative zero, dividing by zero makes both parts
    /// NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::div_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_prec_assign(y.clone(), 5, 10),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.844-0.19556i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_prec_assign(y, 20, 5),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.84416294-0.195i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn div_gaussian_rational_prec_assign(
        &mut self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) =
            div_gaussian_rational_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest));
        *self = result;
        (o_re, o_im)
    }

    /// Divides a [`ComplexBigExponentFloat`] by a [`GaussianRational`] in place, rounding each part
    /// of the result to the nearest value of the specified precision: `prec_re` for the real part
    /// and `prec_im` for the imaginary part. The [`GaussianRational`] on the right-hand side is
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded quotient are less than, equal to, or greater than those of
    /// the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Since there is no negative zero, dividing by zero makes both parts
    /// NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::div_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`] and of
    /// the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_prec_assign_ref(&y, 5, 10),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.844-0.19556i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_prec_assign_ref(&y, 20, 5),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.84416294-0.195i");
    /// ```
    pub fn div_gaussian_rational_prec_assign_ref(
        &mut self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) =
            div_gaussian_rational_helper(self, other, (prec_re, prec_im), (Nearest, Nearest));
        *self = result;
        (o_re, o_im)
    }
}
