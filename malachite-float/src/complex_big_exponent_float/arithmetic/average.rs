// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::{Average, AverageAssign};
use malachite_base::rounding_modes::RoundingMode;

impl ComplexBigExponentFloat {
    /// Computes the average of two [`ComplexBigExponentFloat`]s, rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Both are taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded average are less than, equal to, or greater than
    /// those of the exact average. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((x+y)/2)|\rfloor-p_r+1}$.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$, $p_i$, and $m_i$ in place of
    ///   $\Re((x+y)/2)$, $p_r$, and $m_r$.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::average_prec_round`](crate::BigExponentFloat::average_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::average_prec`] instead. If you want the exact sum, consider using
    /// [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the average cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .average_prec_round(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.844+0.21167i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_round(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.8737736+0.22i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn average_prec_round(
        self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.average_prec_round(other.real, prec_re, rm_re);
        let (imaginary, o_im) = self
            .imaginary
            .average_prec_round(other.imaginary, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Computes the average of two [`ComplexBigExponentFloat`]s, rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The first is taken by value and the second by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded average are less
    /// than, equal to, or greater than those of the exact average. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((x+y)/2)|\rfloor-p_r+1}$.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$, $p_i$, and $m_i$ in place of
    ///   $\Re((x+y)/2)$, $p_r$, and $m_r$.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::average_prec_round`](crate::BigExponentFloat::average_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::average_prec`] instead. If you want the exact sum, consider using
    /// [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the average cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .average_prec_round_val_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.844+0.21167i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_round_val_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.8737736+0.22i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn average_prec_round_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self
            .real
            .average_prec_round_val_ref(&other.real, prec_re, rm_re);
        let (imaginary, o_im) =
            self.imaginary
                .average_prec_round_val_ref(&other.imaginary, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Computes the average of two [`ComplexBigExponentFloat`]s, rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The first is taken by reference and the second by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded average are less
    /// than, equal to, or greater than those of the exact average. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((x+y)/2)|\rfloor-p_r+1}$.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$, $p_i$, and $m_i$ in place of
    ///   $\Re((x+y)/2)$, $p_r$, and $m_r$.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::average_prec_round`](crate::BigExponentFloat::average_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::average_prec`] instead. If you want the exact sum, consider using
    /// [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the average cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) = x.average_prec_round_ref_val(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.844+0.21167i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_round_ref_val(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.8737736+0.22i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn average_prec_round_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self
            .real
            .average_prec_round_ref_val(other.real, prec_re, rm_re);
        let (imaginary, o_im) =
            self.imaginary
                .average_prec_round_ref_val(other.imaginary, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Computes the average of two [`ComplexBigExponentFloat`]s, rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Both are taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded average are less than, equal to, or
    /// greater than those of the exact average. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((x+y)/2)|\rfloor-p_r+1}$.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$, $p_i$, and $m_i$ in place of
    ///   $\Re((x+y)/2)$, $p_r$, and $m_r$.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::average_prec_round`](crate::BigExponentFloat::average_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::average_prec`] instead. If you want the exact sum, consider using
    /// [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the average cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) = x.average_prec_round_ref_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.844+0.21167i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_round_ref_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.8737736+0.22i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn average_prec_round_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self
            .real
            .average_prec_round_ref_ref(&other.real, prec_re, rm_re);
        let (imaginary, o_im) =
            self.imaginary
                .average_prec_round_ref_ref(&other.imaginary, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its average with another
    /// [`ComplexBigExponentFloat`], rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexBigExponentFloat`] on the right-hand side is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded average are
    /// less than, equal to, or greater than those of the exact average. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((x+y)/2)|\rfloor-p_r+1}$.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$, $p_i$, and $m_i$ in place of
    ///   $\Re((x+y)/2)$, $p_r$, and $m_r$.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::average_prec_round`](crate::BigExponentFloat::average_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::average_prec`] instead. If you want the exact sum, consider using
    /// [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the average cannot be represented exactly with the given precision.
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
    ///     x.average_prec_round_assign(y.clone(), 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.844+0.21167i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.average_prec_round_assign(y, 20, 5, Nearest, Up),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.8737736+0.22i");
    /// ```
    pub fn average_prec_round_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        (
            self.real
                .average_prec_round_assign(other.real, prec_re, rm_re),
            self.imaginary
                .average_prec_round_assign(other.imaginary, prec_im, rm_im),
        )
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its average with another
    /// [`ComplexBigExponentFloat`], rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexBigExponentFloat`] on the right-hand side is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded average
    /// are less than, equal to, or greater than those of the exact average. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((x+y)/2)|\rfloor-p_r+1}$.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$, $p_i$, and $m_i$ in place of
    ///   $\Re((x+y)/2)$, $p_r$, and $m_r$.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::average_prec_round`](crate::BigExponentFloat::average_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::average_prec`] instead. If you want the exact sum, consider using
    /// [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the average cannot be represented exactly with the given precision.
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
    ///     x.average_prec_round_assign_ref(&y, 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.844+0.21167i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.average_prec_round_assign_ref(&y, 20, 5, Nearest, Up),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.8737736+0.22i");
    /// ```
    pub fn average_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        (
            self.real
                .average_prec_round_assign_ref(&other.real, prec_re, rm_re),
            self.imaginary
                .average_prec_round_assign_ref(&other.imaginary, prec_im, rm_im),
        )
    }

    /// Computes the average of two [`ComplexBigExponentFloat`]s, rounding each part of the result
    /// to the nearest value of the specified precision: `prec_re` for the real part and `prec_im`
    /// for the imaginary part. Both are taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded average are less than, equal
    /// to, or greater than those of the exact average. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$ and $p_i$ in place of
    ///   $\Re((x+y)/2)$ and $p_r$.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::average_prec`](crate::BigExponentFloat::average_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::average_prec_round`] instead. If you want the exact sum, consider
    /// using [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self` and `other`.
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
    /// let (z, o_re, o_im) = x.clone().average_prec(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "0.88+0.21167i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "0.8737736+0.211i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn average_prec(
        self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.average_prec(other.real, prec_re);
        let (imaginary, o_im) = self.imaginary.average_prec(other.imaginary, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Computes the average of two [`ComplexBigExponentFloat`]s, rounding each part of the result
    /// to the nearest value of the specified precision: `prec_re` for the real part and `prec_im`
    /// for the imaginary part. The first is taken by value and the second by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded average are less than, equal to, or greater than those of the exact average.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$ and $p_i$ in place of
    ///   $\Re((x+y)/2)$ and $p_r$.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::average_prec`](crate::BigExponentFloat::average_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::average_prec_round`] instead. If you want the exact sum, consider
    /// using [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self` and `other`.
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
    /// let (z, o_re, o_im) = x.clone().average_prec_val_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "0.88+0.21167i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "0.8737736+0.211i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn average_prec_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.average_prec_val_ref(&other.real, prec_re);
        let (imaginary, o_im) = self
            .imaginary
            .average_prec_val_ref(&other.imaginary, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Computes the average of two [`ComplexBigExponentFloat`]s, rounding each part of the result
    /// to the nearest value of the specified precision: `prec_re` for the real part and `prec_im`
    /// for the imaginary part. The first is taken by reference and the second by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded average are less than, equal to, or greater than those of the exact average.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$ and $p_i$ in place of
    ///   $\Re((x+y)/2)$ and $p_r$.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::average_prec`](crate::BigExponentFloat::average_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::average_prec_round`] instead. If you want the exact sum, consider
    /// using [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self` and `other`.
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
    /// let (z, o_re, o_im) = x.average_prec_ref_val(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "0.88+0.21167i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "0.8737736+0.211i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn average_prec_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.average_prec_ref_val(other.real, prec_re);
        let (imaginary, o_im) = self
            .imaginary
            .average_prec_ref_val(other.imaginary, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Computes the average of two [`ComplexBigExponentFloat`]s, rounding each part of the result
    /// to the nearest value of the specified precision: `prec_re` for the real part and `prec_im`
    /// for the imaginary part. Both are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded average are less than, equal
    /// to, or greater than those of the exact average. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$ and $p_i$ in place of
    ///   $\Re((x+y)/2)$ and $p_r$.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::average_prec`](crate::BigExponentFloat::average_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::average_prec_round`] instead. If you want the exact sum, consider
    /// using [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self` and `other`.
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
    /// let (z, o_re, o_im) = x.average_prec_ref_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "0.88+0.21167i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "0.8737736+0.211i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn average_prec_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.average_prec_ref_ref(&other.real, prec_re);
        let (imaginary, o_im) = self
            .imaginary
            .average_prec_ref_ref(&other.imaginary, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its average with another
    /// [`ComplexBigExponentFloat`], rounding each part of the result to the nearest value of the
    /// specified precision: `prec_re` for the real part and `prec_im` for the imaginary part. The
    /// [`ComplexBigExponentFloat`] on the right-hand side is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded average are
    /// less than, equal to, or greater than those of the exact average. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$ and $p_i$ in place of
    ///   $\Re((x+y)/2)$ and $p_r$.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::average_prec`](crate::BigExponentFloat::average_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::average_prec_round`] instead. If you want the exact sum, consider
    /// using [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self` and `other`.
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
    /// assert_eq!(x.average_prec_assign(y.clone(), 5, 10), (Greater, Greater));
    /// assert_eq!(x.to_string(), "0.88+0.21167i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.average_prec_assign(y, 20, 5), (Greater, Less));
    /// assert_eq!(x.to_string(), "0.8737736+0.211i");
    /// ```
    pub fn average_prec_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        (
            self.real.average_prec_assign(other.real, prec_re),
            self.imaginary.average_prec_assign(other.imaginary, prec_im),
        )
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its average with another
    /// [`ComplexBigExponentFloat`], rounding each part of the result to the nearest value of the
    /// specified precision: `prec_re` for the real part and `prec_im` for the imaginary part. The
    /// [`ComplexBigExponentFloat`] on the right-hand side is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded average
    /// are less than, equal to, or greater than those of the exact average. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$ and $p_i$ in place of
    ///   $\Re((x+y)/2)$ and $p_r$.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as in
    /// [`BigExponentFloat::average_prec`](crate::BigExponentFloat::average_prec).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::average_prec_round`] instead. If you want the exact sum, consider
    /// using [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n, m) = O(n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum number of significant bits of the parts of `self` and `other`.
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
    /// assert_eq!(x.average_prec_assign_ref(&y, 5, 10), (Greater, Greater));
    /// assert_eq!(x.to_string(), "0.88+0.21167i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.average_prec_assign_ref(&y, 20, 5), (Greater, Less));
    /// assert_eq!(x.to_string(), "0.8737736+0.211i");
    /// ```
    pub fn average_prec_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        (
            self.real.average_prec_assign_ref(&other.real, prec_re),
            self.imaginary
                .average_prec_assign_ref(&other.imaginary, prec_im),
        )
    }
}

impl Average<Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the average of two [`ComplexBigExponentFloat`]s. Both are taken by value. The
    /// average is exact.
    ///
    /// $$
    /// f(x,y) = (x+y)/2.
    /// $$
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as by
    /// [`BigExponentFloat`](crate::BigExponentFloat)'s `average`.
    ///
    /// The significand of a part of the average spans the gap between the exponents of the
    /// corresponding parts of the inputs, so parts whose exponents are far apart give a large
    /// average. To bound its size, use [`ComplexBigExponentFloat::average_prec_round`] or
    /// [`ComplexBigExponentFloat::average_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`, plus the larger of the absolute differences of the
    /// exponents of the real parts and of the imaginary parts.
    ///
    /// # Panics
    /// Panics if the exponents of two corresponding parts differ by $2^{64}$ or more and both parts
    /// are finite and nonzero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Average;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .average(ComplexBigExponentFloat::from_str("0.5+3.0i").unwrap())
    ///         .to_string(),
    ///     "1.0+0.50i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .average(ComplexBigExponentFloat::from_str("-Infinity+1.0i").unwrap())
    ///         .to_string(),
    ///     "NaN+1.0i"
    /// );
    /// ```
    #[inline]
    fn average(self, other: Self) -> Self {
        Self {
            real: self.real.average(other.real),
            imaginary: self.imaginary.average(other.imaginary),
        }
    }
}

impl Average<&Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the average of two [`ComplexBigExponentFloat`]s. The first is taken by value and
    /// the second by reference. The average is exact.
    ///
    /// $$
    /// f(x,y) = (x+y)/2.
    /// $$
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as by
    /// [`BigExponentFloat`](crate::BigExponentFloat)'s `average`.
    ///
    /// The significand of a part of the average spans the gap between the exponents of the
    /// corresponding parts of the inputs, so parts whose exponents are far apart give a large
    /// average. To bound its size, use [`ComplexBigExponentFloat::average_prec_round`] or
    /// [`ComplexBigExponentFloat::average_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`, plus the larger of the absolute differences of the
    /// exponents of the real parts and of the imaginary parts.
    ///
    /// # Panics
    /// Panics if the exponents of two corresponding parts differ by $2^{64}$ or more and both parts
    /// are finite and nonzero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Average;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .average(&ComplexBigExponentFloat::from_str("0.5+3.0i").unwrap())
    ///         .to_string(),
    ///     "1.0+0.50i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .average(&ComplexBigExponentFloat::from_str("-Infinity+1.0i").unwrap())
    ///         .to_string(),
    ///     "NaN+1.0i"
    /// );
    /// ```
    #[inline]
    fn average(self, other: &Self) -> Self {
        Self {
            real: self.real.average(&other.real),
            imaginary: self.imaginary.average(&other.imaginary),
        }
    }
}

impl Average<ComplexBigExponentFloat> for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Computes the average of two [`ComplexBigExponentFloat`]s. The first is taken by reference
    /// and the second by value. The average is exact.
    ///
    /// $$
    /// f(x,y) = (x+y)/2.
    /// $$
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as by
    /// [`BigExponentFloat`](crate::BigExponentFloat)'s `average`.
    ///
    /// The significand of a part of the average spans the gap between the exponents of the
    /// corresponding parts of the inputs, so parts whose exponents are far apart give a large
    /// average. To bound its size, use [`ComplexBigExponentFloat::average_prec_round`] or
    /// [`ComplexBigExponentFloat::average_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`, plus the larger of the absolute differences of the
    /// exponents of the real parts and of the imaginary parts.
    ///
    /// # Panics
    /// Panics if the exponents of two corresponding parts differ by $2^{64}$ or more and both parts
    /// are finite and nonzero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Average;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap())
    ///         .average(ComplexBigExponentFloat::from_str("0.5+3.0i").unwrap())
    ///         .to_string(),
    ///     "1.0+0.50i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("Infinity+1.0i").unwrap())
    ///         .average(ComplexBigExponentFloat::from_str("-Infinity+1.0i").unwrap())
    ///         .to_string(),
    ///     "NaN+1.0i"
    /// );
    /// ```
    #[inline]
    fn average(self, other: ComplexBigExponentFloat) -> ComplexBigExponentFloat {
        ComplexBigExponentFloat {
            real: (&self.real).average(other.real),
            imaginary: (&self.imaginary).average(other.imaginary),
        }
    }
}

impl Average<&ComplexBigExponentFloat> for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Computes the average of two [`ComplexBigExponentFloat`]s. Both are taken by reference. The
    /// average is exact.
    ///
    /// $$
    /// f(x,y) = (x+y)/2.
    /// $$
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as by
    /// [`BigExponentFloat`](crate::BigExponentFloat)'s `average`.
    ///
    /// The significand of a part of the average spans the gap between the exponents of the
    /// corresponding parts of the inputs, so parts whose exponents are far apart give a large
    /// average. To bound its size, use [`ComplexBigExponentFloat::average_prec_round`] or
    /// [`ComplexBigExponentFloat::average_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`, plus the larger of the absolute differences of the
    /// exponents of the real parts and of the imaginary parts.
    ///
    /// # Panics
    /// Panics if the exponents of two corresponding parts differ by $2^{64}$ or more and both parts
    /// are finite and nonzero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Average;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap())
    ///         .average(&ComplexBigExponentFloat::from_str("0.5+3.0i").unwrap())
    ///         .to_string(),
    ///     "1.0+0.50i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("Infinity+1.0i").unwrap())
    ///         .average(&ComplexBigExponentFloat::from_str("-Infinity+1.0i").unwrap())
    ///         .to_string(),
    ///     "NaN+1.0i"
    /// );
    /// ```
    #[inline]
    fn average(self, other: &ComplexBigExponentFloat) -> ComplexBigExponentFloat {
        ComplexBigExponentFloat {
            real: (&self.real).average(&other.real),
            imaginary: (&self.imaginary).average(&other.imaginary),
        }
    }
}

impl AverageAssign<Self> for ComplexBigExponentFloat {
    /// Replaces a [`ComplexBigExponentFloat`] with its average with another
    /// [`ComplexBigExponentFloat`], taking the other [`ComplexBigExponentFloat`] by value. The
    /// average is exact.
    ///
    /// $$
    /// x \gets (x+y)/2.
    /// $$
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as by
    /// [`BigExponentFloat`](crate::BigExponentFloat)'s `average`.
    ///
    /// The significand of a part of the average spans the gap between the exponents of the
    /// corresponding parts of the inputs, so parts whose exponents are far apart give a large
    /// average. To bound its size, use [`ComplexBigExponentFloat::average_prec_round_assign`] or
    /// [`ComplexBigExponentFloat::average_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`, plus the larger of the absolute differences of the
    /// exponents of the real parts and of the imaginary parts.
    ///
    /// # Panics
    /// Panics if the exponents of two corresponding parts differ by $2^{64}$ or more and both parts
    /// are finite and nonzero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AverageAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x.average_assign(ComplexBigExponentFloat::from_str("0.5+3.0i").unwrap());
    /// assert_eq!(x.to_string(), "1.0+0.50i");
    /// ```
    #[inline]
    fn average_assign(&mut self, other: Self) {
        self.real.average_assign(other.real);
        self.imaginary.average_assign(other.imaginary);
    }
}

impl AverageAssign<&Self> for ComplexBigExponentFloat {
    /// Replaces a [`ComplexBigExponentFloat`] with its average with another
    /// [`ComplexBigExponentFloat`], taking the other [`ComplexBigExponentFloat`] by reference. The
    /// average is exact.
    ///
    /// $$
    /// x \gets (x+y)/2.
    /// $$
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases are handled as by
    /// [`BigExponentFloat`](crate::BigExponentFloat)'s `average`.
    ///
    /// The significand of a part of the average spans the gap between the exponents of the
    /// corresponding parts of the inputs, so parts whose exponents are far apart give a large
    /// average. To bound its size, use [`ComplexBigExponentFloat::average_prec_round_assign`] or
    /// [`ComplexBigExponentFloat::average_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`, plus the larger of the absolute differences of the
    /// exponents of the real parts and of the imaginary parts.
    ///
    /// # Panics
    /// Panics if the exponents of two corresponding parts differ by $2^{64}$ or more and both parts
    /// are finite and nonzero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AverageAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x.average_assign(&ComplexBigExponentFloat::from_str("0.5+3.0i").unwrap());
    /// assert_eq!(x.to_string(), "1.0+0.50i");
    /// ```
    #[inline]
    fn average_assign(&mut self, other: &Self) {
        self.real.average_assign(&other.real);
        self.imaginary.average_assign(&other.imaginary);
    }
}
