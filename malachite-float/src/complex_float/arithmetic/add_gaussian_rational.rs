// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use core::cmp::Ordering;
use core::ops::{Add, AddAssign};
use malachite_base::rounding_modes::RoundingMode::{self, Nearest};
use malachite_q::gaussian_rational::GaussianRational;

// The precisions of the parts of the result of an operator that acts on the parts of a
// `ComplexFloat` and a `GaussianRational` separately. Each is that of the corresponding part of the
// `ComplexFloat`, but a zero has no precision, and uses that of the other part. Otherwise, one part
// of the result would have hardly any accuracy when the `ComplexFloat` is purely real or purely
// imaginary.
pub(crate) fn part_precs(z: &ComplexFloat) -> (u64, u64) {
    let prec_re = z.real.get_prec();
    let prec_im = z.imaginary.get_prec();
    (
        prec_re.or(prec_im).unwrap_or(1),
        prec_im.or(prec_re).unwrap_or(1),
    )
}

impl ComplexFloat {
    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Both are taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded sum are less than, equal to, or greater than
    /// those of the exact sum. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r+1}$.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+y)$, $p_r$, and $m_r$.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec_round`](crate::Float::add_rational_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec`] instead. If you want the result to have the
    /// precisions of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `+` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the sum cannot be represented exactly with the given precision.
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
    ///         .add_gaussian_rational_prec_round(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.656+0.42480i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.add_gaussian_rational_prec_round(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.66666698+0.438i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    pub fn add_gaussian_rational_prec_round(
        self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (other_re, other_im) = other.into_real_and_imaginary();
        let (real, o_re) = self.real.add_rational_prec_round(other_re, prec_re, rm_re);
        let (imaginary, o_im) = self
            .imaginary
            .add_rational_prec_round(other_im, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The complex float is taken by value and the [`GaussianRational`] by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded sum are less than, equal to, or greater than those of the exact sum. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r+1}$.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+y)$, $p_r$, and $m_r$.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec_round`](crate::Float::add_rational_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec`] instead. If you want the result to have the
    /// precisions of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `+` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the sum cannot be represented exactly with the given precision.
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
    ///     .add_gaussian_rational_prec_round_val_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.656+0.42480i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.add_gaussian_rational_prec_round_val_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.66666698+0.438i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    pub fn add_gaussian_rational_prec_round_val_ref(
        self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self
            .real
            .add_rational_prec_round(other.real(), prec_re, rm_re);
        let (imaginary, o_im) =
            self.imaginary
                .add_rational_prec_round(other.imaginary(), prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The complex float is taken by reference and the [`GaussianRational`] by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded sum are less than, equal to, or greater than those of the exact sum. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r+1}$.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+y)$, $p_r$, and $m_r$.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec_round`](crate::Float::add_rational_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec`] instead. If you want the result to have the
    /// precisions of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `+` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the sum cannot be represented exactly with the given precision.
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
    ///     x.add_gaussian_rational_prec_round_ref_val(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.656+0.42480i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.add_gaussian_rational_prec_round_ref_val(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.66666698+0.438i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    pub fn add_gaussian_rational_prec_round_ref_val(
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
            .add_rational_prec_round_ref_val(other_re, prec_re, rm_re);
        let (imaginary, o_im) = self
            .imaginary
            .add_rational_prec_round_ref_val(other_im, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Both are taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded sum are less than, equal to, or greater
    /// than those of the exact sum. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r+1}$.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+y)$, $p_r$, and $m_r$.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec_round`](crate::Float::add_rational_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec`] instead. If you want the result to have the
    /// precisions of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `+` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the sum cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) = x.add_gaussian_rational_prec_round_ref_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.656+0.42480i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.add_gaussian_rational_prec_round_ref_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.66666698+0.438i");
    /// assert_eq!((o_re, o_im), (Greater, Greater));
    /// ```
    pub fn add_gaussian_rational_prec_round_ref_ref(
        &self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self
            .real
            .add_rational_prec_round_ref_val(other.real(), prec_re, rm_re);
        let (imaginary, o_im) =
            self.imaginary
                .add_rational_prec_round_ref_val(other.imaginary(), prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Adds a [`GaussianRational`] to a [`ComplexFloat`] in place, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`GaussianRational`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded sum are less than,
    /// equal to, or greater than those of the exact sum. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r+1}$.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+y)$, $p_r$, and $m_r$.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec_round`](crate::Float::add_rational_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec`] instead. If you want the result to have the
    /// precisions of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `+` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the sum cannot be represented exactly with the given precision.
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
    ///     x.add_gaussian_rational_prec_round_assign(y.clone(), 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.656+0.42480i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.add_gaussian_rational_prec_round_assign(y, 20, 5, Nearest, Up),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.66666698+0.438i");
    /// ```
    pub fn add_gaussian_rational_prec_round_assign(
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
                .add_rational_prec_round_assign(other_re, prec_re, rm_re),
            self.imaginary
                .add_rational_prec_round_assign(other_im, prec_im, rm_im),
        )
    }

    /// Adds a [`GaussianRational`] to a [`ComplexFloat`] in place, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`GaussianRational`] is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded sum are less
    /// than, equal to, or greater than those of the exact sum. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r+1}$.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+y)$, $p_r$, and $m_r$.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec_round`](crate::Float::add_rational_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec`] instead. If you want the result to have the
    /// precisions of the [`ComplexFloat`], consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using `+` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
    /// [`GaussianRational`].
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the sum cannot be represented exactly with the given precision.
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
    ///     x.add_gaussian_rational_prec_round_assign_ref(&y, 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.656+0.42480i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.add_gaussian_rational_prec_round_assign_ref(&y, 20, 5, Nearest, Up),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.66666698+0.438i");
    /// ```
    pub fn add_gaussian_rational_prec_round_assign_ref(
        &mut self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        (
            self.real
                .add_rational_prec_round_assign(other.real(), prec_re, rm_re),
            self.imaginary
                .add_rational_prec_round_assign(other.imaginary(), prec_im, rm_im),
        )
    }

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result to the
    /// nearest value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. Both are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded sum are less than, equal to, or greater
    /// than those of the exact sum. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec`](crate::Float::add_rational_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round`] instead. If you want the result to have
    /// the precisions of the [`ComplexFloat`], consider using `+` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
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
    /// let (z, o_re, o_im) = x.clone().add_gaussian_rational_prec(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "0.656+0.42480i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.add_gaussian_rational_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "0.66666698+0.422i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    pub fn add_gaussian_rational_prec(
        self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (other_re, other_im) = other.into_real_and_imaginary();
        let (real, o_re) = self.real.add_rational_prec(other_re, prec_re);
        let (imaginary, o_im) = self.imaginary.add_rational_prec(other_im, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result to the
    /// nearest value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. The complex float is taken by value and the [`GaussianRational`] by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded sum are less than, equal to, or greater than those of the exact sum.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec`](crate::Float::add_rational_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round`] instead. If you want the result to have
    /// the precisions of the [`ComplexFloat`], consider using `+` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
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
    /// let (z, o_re, o_im) = x.clone().add_gaussian_rational_prec_val_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "0.656+0.42480i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.add_gaussian_rational_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "0.66666698+0.422i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    pub fn add_gaussian_rational_prec_val_ref(
        self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.add_rational_prec(other.real(), prec_re);
        let (imaginary, o_im) = self.imaginary.add_rational_prec(other.imaginary(), prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result to the
    /// nearest value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. The complex float is taken by reference and the [`GaussianRational`] by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded sum are less than, equal to, or greater than those of the exact sum. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec`](crate::Float::add_rational_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round`] instead. If you want the result to have
    /// the precisions of the [`ComplexFloat`], consider using `+` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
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
    /// let (z, o_re, o_im) = x.add_gaussian_rational_prec_ref_val(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "0.656+0.42480i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.add_gaussian_rational_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "0.66666698+0.422i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    pub fn add_gaussian_rational_prec_ref_val(
        &self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (other_re, other_im) = other.into_real_and_imaginary();
        let (real, o_re) = self.real.add_rational_prec_ref_val(other_re, prec_re);
        let (imaginary, o_im) = self.imaginary.add_rational_prec_ref_val(other_im, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result to the
    /// nearest value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. Both are taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded sum are less than, equal to, or greater
    /// than those of the exact sum. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec`](crate::Float::add_rational_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round`] instead. If you want the result to have
    /// the precisions of the [`ComplexFloat`], consider using `+` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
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
    /// let (z, o_re, o_im) = x.add_gaussian_rational_prec_ref_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "0.656+0.42480i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.add_gaussian_rational_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "0.66666698+0.422i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    pub fn add_gaussian_rational_prec_ref_ref(
        &self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.add_rational_prec_ref_val(other.real(), prec_re);
        let (imaginary, o_im) = self
            .imaginary
            .add_rational_prec_ref_val(other.imaginary(), prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Adds a [`GaussianRational`] to a [`ComplexFloat`] in place, rounding each part of the result
    /// to the nearest value of the specified precision: `prec_re` for the real part and `prec_im`
    /// for the imaginary part. The [`GaussianRational`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded sum are less
    /// than, equal to, or greater than those of the exact sum. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec`](crate::Float::add_rational_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round`] instead. If you want the result to have
    /// the precisions of the [`ComplexFloat`], consider using `+` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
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
    ///     x.add_gaussian_rational_prec_assign(y.clone(), 5, 10),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.656+0.42480i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.add_gaussian_rational_prec_assign(y, 20, 5),
    ///     (Greater, Less)
    /// );
    /// assert_eq!(x.to_string(), "0.66666698+0.422i");
    /// ```
    pub fn add_gaussian_rational_prec_assign(
        &mut self,
        other: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (other_re, other_im) = other.into_real_and_imaginary();
        (
            self.real.add_rational_prec_assign(other_re, prec_re),
            self.imaginary.add_rational_prec_assign(other_im, prec_im),
        )
    }

    /// Adds a [`GaussianRational`] to a [`ComplexFloat`] in place, rounding each part of the result
    /// to the nearest value of the specified precision: `prec_re` for the real part and `prec_im`
    /// for the imaginary part. The [`GaussianRational`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded sum are
    /// less than, equal to, or greater than those of the exact sum. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec`](crate::Float::add_rational_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round`] instead. If you want the result to have
    /// the precisions of the [`ComplexFloat`], consider using `+` instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m \log m \log\log m + n)$
    ///
    /// $M(n, m) = O(m \log m + n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the [`ComplexFloat`] and of the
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
    ///     x.add_gaussian_rational_prec_assign_ref(&y, 5, 10),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.656+0.42480i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.add_gaussian_rational_prec_assign_ref(&y, 20, 5),
    ///     (Greater, Less)
    /// );
    /// assert_eq!(x.to_string(), "0.66666698+0.422i");
    /// ```
    pub fn add_gaussian_rational_prec_assign_ref(
        &mut self,
        other: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        (
            self.real.add_rational_prec_assign(other.real(), prec_re),
            self.imaginary
                .add_rational_prec_assign(other.imaginary(), prec_im),
        )
    }

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The precision of each part of the result
    /// is the precision of the corresponding part of the [`ComplexFloat`]. If that part is zero,
    /// and so has no precision, the precision of the other part is used instead, or 1 if the other
    /// part has no precision either. Both are taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded sum are less than, equal to,
    /// or greater than those of the exact sum. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r+1}$.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec_round`](crate::Float::add_rational_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `+` instead.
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
    /// Panics if a rounding mode is `Exact` but the corresponding part of the sum cannot be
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
    ///     .add_gaussian_rational_round(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.6666666567+0.4245753400i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.add_gaussian_rational_round(y, Up, Down);
    /// assert_eq!(z.to_string(), "0.6666666642+0.4245753363i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    pub fn add_gaussian_rational_round(
        self,
        other: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (prec_re, prec_im) = part_precs(&self);
        let (other_re, other_im) = other.into_real_and_imaginary();
        let (real, o_re) = self.real.add_rational_prec_round(other_re, prec_re, rm_re);
        let (imaginary, o_im) = self
            .imaginary
            .add_rational_prec_round(other_im, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The precision of each part of the result
    /// is the precision of the corresponding part of the [`ComplexFloat`]. If that part is zero,
    /// and so has no precision, the precision of the other part is used instead, or 1 if the other
    /// part has no precision either. The complex float is taken by value and the
    /// [`GaussianRational`] by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded sum are less than, equal to, or greater than
    /// those of the exact sum. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r+1}$.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec_round`](crate::Float::add_rational_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `+` instead.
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
    /// Panics if a rounding mode is `Exact` but the corresponding part of the sum cannot be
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
    ///     .add_gaussian_rational_round_val_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.6666666567+0.4245753400i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.add_gaussian_rational_round_val_ref(&y, Up, Down);
    /// assert_eq!(z.to_string(), "0.6666666642+0.4245753363i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    pub fn add_gaussian_rational_round_val_ref(
        self,
        other: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (prec_re, prec_im) = part_precs(&self);
        let (real, o_re) = self
            .real
            .add_rational_prec_round(other.real(), prec_re, rm_re);
        let (imaginary, o_im) =
            self.imaginary
                .add_rational_prec_round(other.imaginary(), prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The precision of each part of the result
    /// is the precision of the corresponding part of the [`ComplexFloat`]. If that part is zero,
    /// and so has no precision, the precision of the other part is used instead, or 1 if the other
    /// part has no precision either. The complex float is taken by reference and the
    /// [`GaussianRational`] by value. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded sum are less than, equal to, or greater than those
    /// of the exact sum. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r+1}$.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec_round`](crate::Float::add_rational_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `+` instead.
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
    /// Panics if a rounding mode is `Exact` but the corresponding part of the sum cannot be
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
    /// let (z, o_re, o_im) = x.add_gaussian_rational_round_ref_val(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.6666666567+0.4245753400i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.add_gaussian_rational_round_ref_val(y, Up, Down);
    /// assert_eq!(z.to_string(), "0.6666666642+0.4245753363i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    pub fn add_gaussian_rational_round_ref_val(
        &self,
        other: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (prec_re, prec_im) = part_precs(self);
        let (other_re, other_im) = other.into_real_and_imaginary();
        let (real, o_re) = self
            .real
            .add_rational_prec_round_ref_val(other_re, prec_re, rm_re);
        let (imaginary, o_im) = self
            .imaginary
            .add_rational_prec_round_ref_val(other_im, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. The precision of each part of the result
    /// is the precision of the corresponding part of the [`ComplexFloat`]. If that part is zero,
    /// and so has no precision, the precision of the other part is used instead, or 1 if the other
    /// part has no precision either. Both are taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded sum are less than,
    /// equal to, or greater than those of the exact sum. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r+1}$.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec_round`](crate::Float::add_rational_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `+` instead.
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
    /// Panics if a rounding mode is `Exact` but the corresponding part of the sum cannot be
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
    /// let (z, o_re, o_im) = x.add_gaussian_rational_round_ref_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.6666666567+0.4245753400i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.add_gaussian_rational_round_ref_ref(&y, Up, Down);
    /// assert_eq!(z.to_string(), "0.6666666642+0.4245753363i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    pub fn add_gaussian_rational_round_ref_ref(
        &self,
        other: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (prec_re, prec_im) = part_precs(self);
        let (real, o_re) = self
            .real
            .add_rational_prec_round_ref_val(other.real(), prec_re, rm_re);
        let (imaginary, o_im) =
            self.imaginary
                .add_rational_prec_round_ref_val(other.imaginary(), prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Adds a [`GaussianRational`] to a [`ComplexFloat`] in place, rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The precision of each part of the
    /// result is the precision of the corresponding part of the [`ComplexFloat`]. If that part is
    /// zero, and so has no precision, the precision of the other part is used instead, or 1 if the
    /// other part has no precision either. The [`GaussianRational`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded sum are less than, equal to, or greater than those of the exact sum. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r+1}$.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec_round`](crate::Float::add_rational_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `+` instead.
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
    /// Panics if a rounding mode is `Exact` but the corresponding part of the sum cannot be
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
    ///     x.add_gaussian_rational_round_assign(y.clone(), Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.6666666567+0.4245753400i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.add_gaussian_rational_round_assign(y, Up, Down),
    ///     (Greater, Less)
    /// );
    /// assert_eq!(x.to_string(), "0.6666666642+0.4245753363i");
    /// ```
    pub fn add_gaussian_rational_round_assign(
        &mut self,
        other: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (prec_re, prec_im) = part_precs(self);
        let (other_re, other_im) = other.into_real_and_imaginary();
        (
            self.real
                .add_rational_prec_round_assign(other_re, prec_re, rm_re),
            self.imaginary
                .add_rational_prec_round_assign(other_im, prec_im, rm_im),
        )
    }

    /// Adds a [`GaussianRational`] to a [`ComplexFloat`] in place, rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The precision of each part of the
    /// result is the precision of the corresponding part of the [`ComplexFloat`]. If that part is
    /// zero, and so has no precision, the precision of the other part is used instead, or 1 if the
    /// other part has no precision either. The [`GaussianRational`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded sum are less than, equal to, or greater than those of the exact sum. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r+1}$.
    /// - If $\Re(x+y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::add_rational_prec_round`](crate::Float::add_rational_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using `+` instead.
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
    /// Panics if a rounding mode is `Exact` but the corresponding part of the sum cannot be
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
    ///     x.add_gaussian_rational_round_assign_ref(&y, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.6666666567+0.4245753400i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.add_gaussian_rational_round_assign_ref(&y, Up, Down),
    ///     (Greater, Less)
    /// );
    /// assert_eq!(x.to_string(), "0.6666666642+0.4245753363i");
    /// ```
    pub fn add_gaussian_rational_round_assign_ref(
        &mut self,
        other: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (prec_re, prec_im) = part_precs(self);
        (
            self.real
                .add_rational_prec_round_assign(other.real(), prec_re, rm_re),
            self.imaginary
                .add_rational_prec_round_assign(other.imaginary(), prec_im, rm_im),
        )
    }
}

impl Add<GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], taking both by value. The precision of
    /// each part of the result is the precision of the corresponding part of the [`ComplexFloat`].
    /// If that part is zero, and so has no precision, the precision of the other part is used
    /// instead, or 1 if the other part has no precision either. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as by
    /// [`Float`](crate::Float)'s `+`.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::add_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::add_gaussian_rational_prec_round`]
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
    ///         + GaussianRational::from_str("1/2+3i").unwrap())
    ///     .to_string(),
    ///     "2.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("0.33333333").unwrap()
    ///         + GaussianRational::from_str("1/3+i/7").unwrap())
    ///     .to_string(),
    ///     "0.6666666642+0.1428571437i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("Infinity+1.0i").unwrap()
    ///         + GaussianRational::from_str("1/3").unwrap())
    ///     .to_string(),
    ///     "Infinity+1.0i"
    /// );
    /// ```
    #[inline]
    fn add(self, other: GaussianRational) -> Self {
        self.add_gaussian_rational_round(other, Nearest, Nearest).0
    }
}

impl Add<&GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], taking the first by value and the second
    /// by reference. The precision of each part of the result is the precision of the corresponding
    /// part of the [`ComplexFloat`]. If that part is zero, and so has no precision, the precision
    /// of the other part is used instead, or 1 if the other part has no precision either. The parts
    /// are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as by
    /// [`Float`](crate::Float)'s `+`.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::add_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::add_gaussian_rational_prec_round`]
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
    ///         + &GaussianRational::from_str("1/2+3i").unwrap())
    ///         .to_string(),
    ///     "2.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("0.33333333").unwrap()
    ///         + &GaussianRational::from_str("1/3+i/7").unwrap())
    ///         .to_string(),
    ///     "0.6666666642+0.1428571437i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("Infinity+1.0i").unwrap()
    ///         + &GaussianRational::from_str("1/3").unwrap())
    ///         .to_string(),
    ///     "Infinity+1.0i"
    /// );
    /// ```
    #[inline]
    fn add(self, other: &GaussianRational) -> Self {
        self.add_gaussian_rational_round_val_ref(other, Nearest, Nearest)
            .0
    }
}

impl Add<GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], taking the first by reference and the
    /// second by value. The precision of each part of the result is the precision of the
    /// corresponding part of the [`ComplexFloat`]. If that part is zero, and so has no precision,
    /// the precision of the other part is used instead, or 1 if the other part has no precision
    /// either. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as by
    /// [`Float`](crate::Float)'s `+`.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::add_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::add_gaussian_rational_prec_round`]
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
    ///         + GaussianRational::from_str("1/2+3i").unwrap())
    ///     .to_string(),
    ///     "2.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333").unwrap()
    ///         + GaussianRational::from_str("1/3+i/7").unwrap())
    ///     .to_string(),
    ///     "0.6666666642+0.1428571437i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap()
    ///         + GaussianRational::from_str("1/3").unwrap())
    ///     .to_string(),
    ///     "Infinity+1.0i"
    /// );
    /// ```
    #[inline]
    fn add(self, other: GaussianRational) -> ComplexFloat {
        self.add_gaussian_rational_round_ref_val(other, Nearest, Nearest)
            .0
    }
}

impl Add<&GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Adds a [`ComplexFloat`] and a [`GaussianRational`], taking both by reference. The precision
    /// of each part of the result is the precision of the corresponding part of the
    /// [`ComplexFloat`]. If that part is zero, and so has no precision, the precision of the other
    /// part is used instead, or 1 if the other part has no precision either. The parts are rounded
    /// to nearest.
    ///
    /// $$
    /// f(x,y) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as by
    /// [`Float`](crate::Float)'s `+`.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::add_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::add_gaussian_rational_prec_round`]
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
    ///         + &GaussianRational::from_str("1/2+3i").unwrap())
    ///         .to_string(),
    ///     "2.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333").unwrap()
    ///         + &GaussianRational::from_str("1/3+i/7").unwrap())
    ///         .to_string(),
    ///     "0.6666666642+0.1428571437i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap()
    ///         + &GaussianRational::from_str("1/3").unwrap())
    ///         .to_string(),
    ///     "Infinity+1.0i"
    /// );
    /// ```
    #[inline]
    fn add(self, other: &GaussianRational) -> ComplexFloat {
        self.add_gaussian_rational_round_ref_ref(other, Nearest, Nearest)
            .0
    }
}

impl Add<ComplexFloat> for GaussianRational {
    type Output = ComplexFloat;

    /// Adds a [`GaussianRational`] and a [`ComplexFloat`], taking both by value. The precision of
    /// each part of the result is the precision of the corresponding part of the [`ComplexFloat`].
    /// If that part is zero, and so has no precision, the precision of the other part is used
    /// instead, or 1 if the other part has no precision either. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as by
    /// [`Float`](crate::Float)'s `+`.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::add_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::add_gaussian_rational_prec_round`]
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
    ///     (GaussianRational::from_str("1/2+3i").unwrap()
    ///         + ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///     .to_string(),
    ///     "2.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/3+i/7").unwrap()
    ///         + ComplexFloat::from_str("0.33333333").unwrap())
    ///     .to_string(),
    ///     "0.6666666642+0.1428571437i"
    /// );
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/3").unwrap()
    ///         + ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///     .to_string(),
    ///     "Infinity+1.0i"
    /// );
    /// ```
    #[inline]
    fn add(self, other: ComplexFloat) -> ComplexFloat {
        other + self
    }
}

impl Add<&ComplexFloat> for GaussianRational {
    type Output = ComplexFloat;

    /// Adds a [`GaussianRational`] and a [`ComplexFloat`], taking the first by value and the second
    /// by reference. The precision of each part of the result is the precision of the corresponding
    /// part of the [`ComplexFloat`]. If that part is zero, and so has no precision, the precision
    /// of the other part is used instead, or 1 if the other part has no precision either. The parts
    /// are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as by
    /// [`Float`](crate::Float)'s `+`.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::add_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::add_gaussian_rational_prec_round`]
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
    ///     (GaussianRational::from_str("1/2+3i").unwrap()
    ///         + &ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///         .to_string(),
    ///     "2.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/3+i/7").unwrap()
    ///         + &ComplexFloat::from_str("0.33333333").unwrap())
    ///         .to_string(),
    ///     "0.6666666642+0.1428571437i"
    /// );
    /// assert_eq!(
    ///     (GaussianRational::from_str("1/3").unwrap()
    ///         + &ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .to_string(),
    ///     "Infinity+1.0i"
    /// );
    /// ```
    #[inline]
    fn add(self, other: &ComplexFloat) -> ComplexFloat {
        other + self
    }
}

impl Add<ComplexFloat> for &GaussianRational {
    type Output = ComplexFloat;

    /// Adds a [`GaussianRational`] and a [`ComplexFloat`], taking the first by reference and the
    /// second by value. The precision of each part of the result is the precision of the
    /// corresponding part of the [`ComplexFloat`]. If that part is zero, and so has no precision,
    /// the precision of the other part is used instead, or 1 if the other part has no precision
    /// either. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as by
    /// [`Float`](crate::Float)'s `+`.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::add_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::add_gaussian_rational_prec_round`]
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
    ///     (&GaussianRational::from_str("1/2+3i").unwrap()
    ///         + ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///     .to_string(),
    ///     "2.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/3+i/7").unwrap()
    ///         + ComplexFloat::from_str("0.33333333").unwrap())
    ///     .to_string(),
    ///     "0.6666666642+0.1428571437i"
    /// );
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/3").unwrap()
    ///         + ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///     .to_string(),
    ///     "Infinity+1.0i"
    /// );
    /// ```
    #[inline]
    fn add(self, other: ComplexFloat) -> ComplexFloat {
        other + self
    }
}

impl Add<&ComplexFloat> for &GaussianRational {
    type Output = ComplexFloat;

    /// Adds a [`GaussianRational`] and a [`ComplexFloat`], taking both by reference. The precision
    /// of each part of the result is the precision of the corresponding part of the
    /// [`ComplexFloat`]. If that part is zero, and so has no precision, the precision of the other
    /// part is used instead, or 1 if the other part has no precision either. The parts are rounded
    /// to nearest.
    ///
    /// $$
    /// f(x,y) = x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as by
    /// [`Float`](crate::Float)'s `+`.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_round`] instead. If you want to specify the precisions
    /// of the result, consider using [`ComplexFloat::add_gaussian_rational_prec`] instead. If you
    /// want both of these things, consider using [`ComplexFloat::add_gaussian_rational_prec_round`]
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
    ///     (&GaussianRational::from_str("1/2+3i").unwrap()
    ///         + &ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///         .to_string(),
    ///     "2.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/3+i/7").unwrap()
    ///         + &ComplexFloat::from_str("0.33333333").unwrap())
    ///         .to_string(),
    ///     "0.6666666642+0.1428571437i"
    /// );
    /// assert_eq!(
    ///     (&GaussianRational::from_str("1/3").unwrap()
    ///         + &ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .to_string(),
    ///     "Infinity+1.0i"
    /// );
    /// ```
    #[inline]
    fn add(self, other: &ComplexFloat) -> ComplexFloat {
        other + self
    }
}

impl AddAssign<GaussianRational> for ComplexFloat {
    /// Adds a [`GaussianRational`] to a [`ComplexFloat`] in place, taking the [`GaussianRational`]
    /// by value. The precision of each part of the result is the precision of the corresponding
    /// part of the [`ComplexFloat`]. If that part is zero, and so has no precision, the precision
    /// of the other part is used instead, or 1 if the other part has no precision either. The parts
    /// are rounded to nearest.
    ///
    /// $$
    /// x \gets x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as by
    /// [`Float`](crate::Float)'s `+`.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_round_assign`] instead. If you want to specify the
    /// precisions of the result, consider using [`ComplexFloat::add_gaussian_rational_prec_assign`]
    /// instead. If you want both of these things, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round_assign`] instead.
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
    /// x += GaussianRational::from_str("1/2+3i").unwrap();
    /// assert_eq!(x.to_string(), "2.0+1.0i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333").unwrap();
    /// x += GaussianRational::from_str("1/3+i/7").unwrap();
    /// assert_eq!(x.to_string(), "0.6666666642+0.1428571437i");
    /// ```
    #[inline]
    fn add_assign(&mut self, other: GaussianRational) {
        self.add_gaussian_rational_round_assign(other, Nearest, Nearest);
    }
}

impl AddAssign<&GaussianRational> for ComplexFloat {
    /// Adds a [`GaussianRational`] to a [`ComplexFloat`] in place, taking the [`GaussianRational`]
    /// by reference. The precision of each part of the result is the precision of the corresponding
    /// part of the [`ComplexFloat`]. If that part is zero, and so has no precision, the precision
    /// of the other part is used instead, or 1 if the other part has no precision either. The parts
    /// are rounded to nearest.
    ///
    /// $$
    /// x \gets x+y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+y)$ and $p_i$ in place of $\Re(x+y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the real and imaginary parts of the result.
    ///
    /// The parts are added separately, so an infinite or NaN part does not affect the other part of
    /// the result. For each part, special cases, overflow, and underflow are handled as by
    /// [`Float`](crate::Float)'s `+`.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::add_gaussian_rational_round_assign`] instead. If you want to specify the
    /// precisions of the result, consider using [`ComplexFloat::add_gaussian_rational_prec_assign`]
    /// instead. If you want both of these things, consider using
    /// [`ComplexFloat::add_gaussian_rational_prec_round_assign`] instead.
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
    /// x += &GaussianRational::from_str("1/2+3i").unwrap();
    /// assert_eq!(x.to_string(), "2.0+1.0i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333").unwrap();
    /// x += &GaussianRational::from_str("1/3+i/7").unwrap();
    /// assert_eq!(x.to_string(), "0.6666666642+0.1428571437i");
    /// ```
    #[inline]
    fn add_assign(&mut self, other: &GaussianRational) {
        self.add_gaussian_rational_round_assign_ref(other, Nearest, Nearest);
    }
}
