// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_float::arithmetic::div::div_helper;
use crate::complex_float::arithmetic::mul::recover_infinite_product;
use crate::complex_float::arithmetic::mul_gaussian_rational::{mul_add_mul_div, sign_float};
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use core::cmp::Ordering::{self, *};
use core::ops::{Div, DivAssign};
use malachite_base::num::arithmetic::traits::{AbsSquared, UnsignedAbs};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::gaussian_rational::GaussianRational;

// If y = (c + di) / n, where c, d, and n are integers, then x / y = nx * (c - di) / (c^2 + d^2).
fn div_gaussian_rational_helper(
    x: &ComplexFloat,
    y: &GaussianRational,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    if *y == 0u32 {
        return div_helper(Some(x), &Natural::ONE, &ComplexFloat::ZERO, precs, rms);
    }
    let (a, b) = (&x.real, &x.imaginary);
    let numerator = y.numerator_ref();
    let norm = numerator.abs_squared().unsigned_abs();
    let n = Integer::from(y.denominator_ref());
    let (c, d) = (&numerator.real * &n, &numerator.imaginary * n);
    let (real, o_re) = mul_add_mul_div((a, &c), (b, &d), &norm, false, precs.0, rms.0);
    let (imaginary, o_im) = mul_add_mul_div((b, &c), (a, &d), &norm, true, precs.1, rms.1);
    if real.is_nan() && imaginary.is_nan() && abs_is_infinite(a, b) {
        let (real, imaginary) =
            recover_infinite_product((a, b), (&sign_float(&c), &sign_float(&-d)));
        return (ComplexFloat { real, imaginary }, Equal, Equal);
    }
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Both are taken by value. Two [`Ordering`]s are also returned, indicating whether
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
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::div_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.clone()
    ///         .div_gaussian_rational_prec_round(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.875-0.19556i");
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

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by value and the [`GaussianRational`] by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::div_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .div_gaussian_rational_prec_round_val_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.875-0.19556i");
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

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by reference and the [`GaussianRational`] by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::div_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.div_gaussian_rational_prec_round_ref_val(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.875-0.19556i");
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

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Both are taken by reference. Two [`Ordering`]s are also returned, indicating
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
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::div_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_prec_round_ref_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.875-0.19556i");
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

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`] in place, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`GaussianRational`] on the right-hand side is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::div_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_prec_round_assign(y.clone(), 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.875-0.19556i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`] in place, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`GaussianRational`] on the right-hand side is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec`] instead. If you want both parts to have the
    /// precision of the most precise part of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::div_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_prec_round_assign_ref(&y, 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.875-0.19556i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. Both are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded quotient are less than, equal to, or
    /// greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the [`ComplexFloat`], consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. The [`ComplexFloat`] is taken by value and the [`GaussianRational`] by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the [`ComplexFloat`], consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. The [`ComplexFloat`] is taken by reference and the [`GaussianRational`]
    /// by value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the [`ComplexFloat`], consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. Both are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded quotient are less than, equal
    /// to, or greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the [`ComplexFloat`], consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`] in place, rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. The [`GaussianRational`] on the right-hand side is taken
    /// by value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the [`ComplexFloat`], consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_prec_assign(y.clone(), 5, 10),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.844-0.19556i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`] in place, rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. The [`GaussianRational`] on the right-hand side is taken
    /// by reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec_round`] instead. If you want both parts to have
    /// the precision of the most precise part of the [`ComplexFloat`], consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_prec_assign_ref(&y, 5, 10),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.844-0.19556i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the result
    /// is the maximum of the precisions of the two parts of the [`ComplexFloat`]. Both are taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .div_gaussian_rational_round(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.8441631347-0.1955930572i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_round(y, Up, Down);
    /// assert_eq!(z.to_string(), "-0.8441631347-0.1955930572i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn div_gaussian_rational_round(
        self,
        other: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        div_gaussian_rational_helper(&self, &other, (prec, prec), (rm_re, rm_im))
    }

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the result
    /// is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The
    /// [`ComplexFloat`] is taken by value and the [`GaussianRational`] by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .div_gaussian_rational_round_val_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.8441631347-0.1955930572i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_round_val_ref(&y, Up, Down);
    /// assert_eq!(z.to_string(), "-0.8441631347-0.1955930572i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    pub fn div_gaussian_rational_round_val_ref(
        self,
        other: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        div_gaussian_rational_helper(&self, other, (prec, prec), (rm_re, rm_im))
    }

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the result
    /// is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The
    /// [`ComplexFloat`] is taken by reference and the [`GaussianRational`] by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_round_ref_val(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.8441631347-0.1955930572i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_round_ref_val(y, Up, Down);
    /// assert_eq!(z.to_string(), "-0.8441631347-0.1955930572i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn div_gaussian_rational_round_ref_val(
        &self,
        other: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        div_gaussian_rational_helper(self, &other, (prec, prec), (rm_re, rm_im))
    }

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the result
    /// is the maximum of the precisions of the two parts of the [`ComplexFloat`]. Both are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_round_ref_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.8441631347-0.1955930572i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_gaussian_rational_round_ref_ref(&y, Up, Down);
    /// assert_eq!(z.to_string(), "-0.8441631347-0.1955930572i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    pub fn div_gaussian_rational_round_ref_ref(
        &self,
        other: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        div_gaussian_rational_helper(self, other, (prec, prec), (rm_re, rm_im))
    }

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`] in place, rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the
    /// result is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The
    /// [`GaussianRational`] on the right-hand side is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded quotient are less
    /// than, equal to, or greater than those of the exact quotient. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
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
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_round_assign(y.clone(), Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.8441631347-0.1955930572i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_round_assign(y, Up, Down),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.8441631347-0.1955930572i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn div_gaussian_rational_round_assign(
        &mut self,
        other: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (result, o_re, o_im) =
            div_gaussian_rational_helper(self, &other, (prec, prec), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`] in place, rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the
    /// result is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The
    /// [`GaussianRational`] on the right-hand side is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded quotient are
    /// less than, equal to, or greater than those of the exact quotient. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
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
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = GaussianRational::from_str("1/3+22i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_round_assign_ref(&y, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.8441631347-0.1955930572i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_gaussian_rational_round_assign_ref(&y, Up, Down),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.8441631347-0.1955930572i");
    /// ```
    pub fn div_gaussian_rational_round_assign_ref(
        &mut self,
        other: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (result, o_re, o_im) =
            div_gaussian_rational_helper(self, other, (prec, prec), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }
}

impl Div<GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], taking both by value. The precision of
    /// both parts of the result is the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::div_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::div_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::div_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         / GaussianRational::from_str("i/2").unwrap())
    ///     .to_string(),
    ///     "-4.0-3.0i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("0.33333333").unwrap()
    ///         / GaussianRational::from_str("1/3+i/7").unwrap())
    ///     .to_string(),
    ///     "0.8448275700-0.3620689586i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         / GaussianRational::from_str("1/3").unwrap())
    ///     .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn div(self, other: GaussianRational) -> Self {
        self.div_gaussian_rational_round(other, Nearest, Nearest).0
    }
}

impl Div<&GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], taking the first by value and the
    /// second by reference. The precision of both parts of the result is the maximum of the
    /// precisions of the two parts of the [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::div_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::div_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::div_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         / &GaussianRational::from_str("i/2").unwrap())
    ///         .to_string(),
    ///     "-4.0-3.0i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("0.33333333").unwrap()
    ///         / &GaussianRational::from_str("1/3+i/7").unwrap())
    ///         .to_string(),
    ///     "0.8448275700-0.3620689586i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         / &GaussianRational::from_str("1/3").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn div(self, other: &GaussianRational) -> Self {
        self.div_gaussian_rational_round_val_ref(other, Nearest, Nearest)
            .0
    }
}

impl Div<GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], taking the first by reference and the
    /// second by value. The precision of both parts of the result is the maximum of the precisions
    /// of the two parts of the [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::div_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::div_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::div_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         / GaussianRational::from_str("i/2").unwrap())
    ///     .to_string(),
    ///     "-4.0-3.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333").unwrap()
    ///         / GaussianRational::from_str("1/3+i/7").unwrap())
    ///     .to_string(),
    ///     "0.8448275700-0.3620689586i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         / GaussianRational::from_str("1/3").unwrap())
    ///     .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn div(self, other: GaussianRational) -> ComplexFloat {
        self.div_gaussian_rational_round_ref_val(other, Nearest, Nearest)
            .0
    }
}

impl Div<&GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Divides a [`ComplexFloat`] by a [`GaussianRational`], taking both by reference. The
    /// precision of both parts of the result is the maximum of the precisions of the two parts of
    /// the [`ComplexFloat`]. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::div_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::div_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::div_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.5-2.0i").unwrap()
    ///         / &GaussianRational::from_str("i/2").unwrap())
    ///         .to_string(),
    ///     "-4.0-3.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333").unwrap()
    ///         / &GaussianRational::from_str("1/3+i/7").unwrap())
    ///         .to_string(),
    ///     "0.8448275700-0.3620689586i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         / &GaussianRational::from_str("1/3").unwrap())
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn div(self, other: &GaussianRational) -> ComplexFloat {
        self.div_gaussian_rational_round_ref_ref(other, Nearest, Nearest)
            .0
    }
}

impl DivAssign<GaussianRational> for ComplexFloat {
    /// Divides a [`ComplexFloat`] by a [`GaussianRational`] in place, taking the
    /// [`GaussianRational`] on the right-hand side by value. The precision of both parts of the
    /// result is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The parts
    /// are rounded to nearest.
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
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::div_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::div_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::div_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// x /= GaussianRational::from_str("i/2").unwrap();
    /// assert_eq!(x.to_string(), "-4.0-3.0i");
    /// ```
    #[inline]
    fn div_assign(&mut self, other: GaussianRational) {
        self.div_gaussian_rational_round_assign(other, Nearest, Nearest);
    }
}

impl DivAssign<&GaussianRational> for ComplexFloat {
    /// Divides a [`ComplexFloat`] by a [`GaussianRational`] in place, taking the
    /// [`GaussianRational`] on the right-hand side by reference. The precision of both parts of the
    /// result is the maximum of the precisions of the two parts of the [`ComplexFloat`]. The parts
    /// are rounded to nearest.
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
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the
    /// [`ComplexFloat`].
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity. Dividing by zero multiplies the parts of the dividend by an infinity
    /// with the sign of $c$, so a zero part of the dividend gives a NaN. A zero part of the
    /// [`GaussianRational`] is treated as a positive zero.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::div_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::div_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::div_gaussian_rational_prec_round`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of the [`ComplexFloat`] and of the [`GaussianRational`].
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// x /= &GaussianRational::from_str("i/2").unwrap();
    /// assert_eq!(x.to_string(), "-4.0-3.0i");
    /// ```
    #[inline]
    fn div_assign(&mut self, other: &GaussianRational) {
        self.div_gaussian_rational_round_assign_ref(other, Nearest, Nearest);
    }
}
