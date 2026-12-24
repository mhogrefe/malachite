// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode;
use malachite_q::gaussian_rational::GaussianRational;

impl ComplexBigExponentFloat {
    /// Subtracts a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. Both are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded difference are less than, equal to, or
    /// greater than those of the exact difference. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x-y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-y)|\rfloor-p_r+1}$.
    /// - If $\Re(x-y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-y)$, $p_r$, and $m_r$.
    ///
    /// The parts are subtracted separately, so an infinite or NaN part does not affect the other
    /// part of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::sub_rational_prec_round`](
    /// crate::BigExponentFloat::sub_rational_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`]
    /// and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the difference cannot be represented exactly with the given precision.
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
    ///         .sub_gaussian_rational_prec_round(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-5.12e-9-5.859i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.sub_gaussian_rational_prec_round(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-4.9670561e-9-6.0i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    pub fn sub_gaussian_rational_prec_round(
        self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (other_re, other_im) = other.into_real_and_imaginary();
        let (real, o_re) = self.real.sub_rational_prec_round(other_re, prec_re, rm_re);
        let (imaginary, o_im) = self
            .imaginary
            .sub_rational_prec_round(other_im, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Subtracts a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The complex float is taken by value and the [`GaussianRational`] by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded difference are less than, equal to, or greater than those of the exact
    /// difference. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x-y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-y)|\rfloor-p_r+1}$.
    /// - If $\Re(x-y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-y)$, $p_r$, and $m_r$.
    ///
    /// The parts are subtracted separately, so an infinite or NaN part does not affect the other
    /// part of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::sub_rational_prec_round`](
    /// crate::BigExponentFloat::sub_rational_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`]
    /// and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the difference cannot be represented exactly with the given precision.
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
    ///     .sub_gaussian_rational_prec_round_val_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-5.12e-9-5.859i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.sub_gaussian_rational_prec_round_val_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-4.9670561e-9-6.0i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    pub fn sub_gaussian_rational_prec_round_val_ref(
        self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self
            .real
            .sub_rational_prec_round(other.real(), prec_re, rm_re);
        let (imaginary, o_im) =
            self.imaginary
                .sub_rational_prec_round(other.imaginary(), prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Subtracts a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The complex float is taken by reference and the [`GaussianRational`] by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded difference are less than, equal to, or greater than those of the exact
    /// difference. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x-y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-y)|\rfloor-p_r+1}$.
    /// - If $\Re(x-y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-y)$, $p_r$, and $m_r$.
    ///
    /// The parts are subtracted separately, so an infinite or NaN part does not affect the other
    /// part of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::sub_rational_prec_round`](
    /// crate::BigExponentFloat::sub_rational_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`]
    /// and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the difference cannot be represented exactly with the given precision.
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
    ///     x.sub_gaussian_rational_prec_round_ref_val(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-5.12e-9-5.859i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.sub_gaussian_rational_prec_round_ref_val(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-4.9670561e-9-6.0i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    pub fn sub_gaussian_rational_prec_round_ref_val(
        &self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (other_re, other_im) = other.into_real_and_imaginary();
        let (real, o_re) = self
            .real
            .sub_rational_prec_round_ref_val(other_re, prec_re, rm_re);
        let (imaginary, o_im) = self
            .imaginary
            .sub_rational_prec_round_ref_val(other_im, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Subtracts a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. Both are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded difference are less than,
    /// equal to, or greater than those of the exact difference. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x-y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-y)|\rfloor-p_r+1}$.
    /// - If $\Re(x-y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-y)$, $p_r$, and $m_r$.
    ///
    /// The parts are subtracted separately, so an infinite or NaN part does not affect the other
    /// part of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::sub_rational_prec_round`](
    /// crate::BigExponentFloat::sub_rational_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`]
    /// and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the difference cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) = x.sub_gaussian_rational_prec_round_ref_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-5.12e-9-5.859i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.sub_gaussian_rational_prec_round_ref_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-4.9670561e-9-6.0i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    pub fn sub_gaussian_rational_prec_round_ref_ref(
        &self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self
            .real
            .sub_rational_prec_round_ref_val(other.real(), prec_re, rm_re);
        let (imaginary, o_im) =
            self.imaginary
                .sub_rational_prec_round_ref_val(other.imaginary(), prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Subtracts a [`ComplexBigExponentFloat`] by a [`GaussianRational`] in place, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded difference
    /// are less than, equal to, or greater than those of the exact difference. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x-y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-y)|\rfloor-p_r+1}$.
    /// - If $\Re(x-y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-y)$, $p_r$, and $m_r$.
    ///
    /// The parts are subtracted separately, so an infinite or NaN part does not affect the other
    /// part of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::sub_rational_prec_round`](
    /// crate::BigExponentFloat::sub_rational_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`]
    /// and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the difference cannot be represented exactly with the given precision.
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
    ///     x.sub_gaussian_rational_prec_round_assign(y.clone(), 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-5.12e-9-5.859i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.sub_gaussian_rational_prec_round_assign(y, 20, 5, Nearest, Up),
    ///     (Less, Less)
    /// );
    /// assert_eq!(x.to_string(), "-4.9670561e-9-6.0i");
    /// ```
    pub fn sub_gaussian_rational_prec_round_assign(
        &mut self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (other_re, other_im) = other.into_real_and_imaginary();
        (
            self.real
                .sub_rational_prec_round_assign(other_re, prec_re, rm_re),
            self.imaginary
                .sub_rational_prec_round_assign(other_im, prec_im, rm_im),
        )
    }

    /// Subtracts a [`ComplexBigExponentFloat`] by a [`GaussianRational`] in place, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded difference are less than, equal to, or greater than those of the exact difference.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x-y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-y)|\rfloor-p_r+1}$.
    /// - If $\Re(x-y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-y)$, $p_r$, and $m_r$.
    ///
    /// The parts are subtracted separately, so an infinite or NaN part does not affect the other
    /// part of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::sub_rational_prec_round`](
    /// crate::BigExponentFloat::sub_rational_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`]
    /// and of the [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the difference cannot be represented exactly with the given precision.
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
    ///     x.sub_gaussian_rational_prec_round_assign_ref(&y, 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-5.12e-9-5.859i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.sub_gaussian_rational_prec_round_assign_ref(&y, 20, 5, Nearest, Up),
    ///     (Less, Less)
    /// );
    /// assert_eq!(x.to_string(), "-4.9670561e-9-6.0i");
    /// ```
    pub fn sub_gaussian_rational_prec_round_assign_ref(
        &mut self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        (
            self.real
                .sub_rational_prec_round_assign(other.real(), prec_re, rm_re),
            self.imaginary
                .sub_rational_prec_round_assign(other.imaginary(), prec_im, rm_im),
        )
    }

    /// Subtracts a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. Both are taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded difference are less
    /// than, equal to, or greater than those of the exact difference. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x-y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-y)$ and $p_i$ in place of $\Re(x-y)$ and
    ///   $p_r$.
    ///
    /// The parts are subtracted separately, so an infinite or NaN part does not affect the other
    /// part of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::sub_rational_prec`](crate::BigExponentFloat::sub_rational_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::sub_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`]
    /// and of the [`GaussianRational`].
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
    /// let (z, o_re, o_im) = x.clone().sub_gaussian_rational_prec(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "-4.89e-9-5.859i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    ///
    /// let (z, o_re, o_im) = x.sub_gaussian_rational_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "-4.9670561e-9-5.75i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    pub fn sub_gaussian_rational_prec(
        self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (other_re, other_im) = other.into_real_and_imaginary();
        let (real, o_re) = self.real.sub_rational_prec(other_re, prec_re);
        let (imaginary, o_im) = self.imaginary.sub_rational_prec(other_im, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Subtracts a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. The complex float is taken by value and the
    /// [`GaussianRational`] by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded difference are less than, equal to, or greater
    /// than those of the exact difference. Whenever a part of the result is NaN, its [`Ordering`]
    /// is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x-y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-y)$ and $p_i$ in place of $\Re(x-y)$ and
    ///   $p_r$.
    ///
    /// The parts are subtracted separately, so an infinite or NaN part does not affect the other
    /// part of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::sub_rational_prec`](crate::BigExponentFloat::sub_rational_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::sub_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`]
    /// and of the [`GaussianRational`].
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
    /// let (z, o_re, o_im) = x.clone().sub_gaussian_rational_prec_val_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "-4.89e-9-5.859i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    ///
    /// let (z, o_re, o_im) = x.sub_gaussian_rational_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-4.9670561e-9-5.75i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    pub fn sub_gaussian_rational_prec_val_ref(
        self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.sub_rational_prec(other.real(), prec_re);
        let (imaginary, o_im) = self.imaginary.sub_rational_prec(other.imaginary(), prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Subtracts a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. The complex float is taken by reference and the
    /// [`GaussianRational`] by value. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded difference are less than, equal to, or greater than
    /// those of the exact difference. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x-y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-y)$ and $p_i$ in place of $\Re(x-y)$ and
    ///   $p_r$.
    ///
    /// The parts are subtracted separately, so an infinite or NaN part does not affect the other
    /// part of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::sub_rational_prec`](crate::BigExponentFloat::sub_rational_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::sub_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`]
    /// and of the [`GaussianRational`].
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
    /// let (z, o_re, o_im) = x.sub_gaussian_rational_prec_ref_val(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "-4.89e-9-5.859i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    ///
    /// let (z, o_re, o_im) = x.sub_gaussian_rational_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "-4.9670561e-9-5.75i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    pub fn sub_gaussian_rational_prec_ref_val(
        &self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (other_re, other_im) = other.into_real_and_imaginary();
        let (real, o_re) = self.real.sub_rational_prec_ref_val(other_re, prec_re);
        let (imaginary, o_im) = self.imaginary.sub_rational_prec_ref_val(other_im, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Subtracts a [`ComplexBigExponentFloat`] by a [`GaussianRational`], rounding each part of the
    /// result to the nearest value of the specified precision: `prec_re` for the real part and
    /// `prec_im` for the imaginary part. Both are taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded difference are less
    /// than, equal to, or greater than those of the exact difference. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x-y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-y)$ and $p_i$ in place of $\Re(x-y)$ and
    ///   $p_r$.
    ///
    /// The parts are subtracted separately, so an infinite or NaN part does not affect the other
    /// part of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::sub_rational_prec`](crate::BigExponentFloat::sub_rational_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::sub_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`]
    /// and of the [`GaussianRational`].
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
    /// let (z, o_re, o_im) = x.sub_gaussian_rational_prec_ref_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "-4.89e-9-5.859i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    ///
    /// let (z, o_re, o_im) = x.sub_gaussian_rational_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-4.9670561e-9-5.75i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    pub fn sub_gaussian_rational_prec_ref_ref(
        &self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.sub_rational_prec_ref_val(other.real(), prec_re);
        let (imaginary, o_im) = self
            .imaginary
            .sub_rational_prec_ref_val(other.imaginary(), prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Subtracts a [`ComplexBigExponentFloat`] by a [`GaussianRational`] in place, rounding each
    /// part of the result to the nearest value of the specified precision: `prec_re` for the real
    /// part and `prec_im` for the imaginary part. The [`GaussianRational`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded difference are less than, equal to, or greater than those of the exact difference.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x-y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-y)$ and $p_i$ in place of $\Re(x-y)$ and
    ///   $p_r$.
    ///
    /// The parts are subtracted separately, so an infinite or NaN part does not affect the other
    /// part of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::sub_rational_prec`](crate::BigExponentFloat::sub_rational_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::sub_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`]
    /// and of the [`GaussianRational`].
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
    ///     x.sub_gaussian_rational_prec_assign(y.clone(), 5, 10),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-4.89e-9-5.859i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.sub_gaussian_rational_prec_assign(y, 20, 5),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-4.9670561e-9-5.75i");
    /// ```
    pub fn sub_gaussian_rational_prec_assign(
        &mut self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (other_re, other_im) = other.into_real_and_imaginary();
        (
            self.real.sub_rational_prec_assign(other_re, prec_re),
            self.imaginary.sub_rational_prec_assign(other_im, prec_im),
        )
    }

    /// Subtracts a [`ComplexBigExponentFloat`] by a [`GaussianRational`] in place, rounding each
    /// part of the result to the nearest value of the specified precision: `prec_re` for the real
    /// part and `prec_im` for the imaginary part. The [`GaussianRational`] is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded difference are less than, equal to, or greater than those of the exact difference.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x-y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-y)$ and $p_i$ in place of $\Re(x-y)$ and
    ///   $p_r$.
    ///
    /// The parts are subtracted separately, so an infinite or NaN part does not affect the other
    /// part of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::sub_rational_prec`](crate::BigExponentFloat::sub_rational_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::sub_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexBigExponentFloat`]
    /// and of the [`GaussianRational`].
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
    ///     x.sub_gaussian_rational_prec_assign_ref(&y, 5, 10),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-4.89e-9-5.859i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.sub_gaussian_rational_prec_assign_ref(&y, 20, 5),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-4.9670561e-9-5.75i");
    /// ```
    pub fn sub_gaussian_rational_prec_assign_ref(
        &mut self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        (
            self.real.sub_rational_prec_assign(other.real(), prec_re),
            self.imaginary
                .sub_rational_prec_assign(other.imaginary(), prec_im),
        )
    }
}
