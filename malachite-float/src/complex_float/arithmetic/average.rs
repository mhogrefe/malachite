// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::{Average, AverageAssign};
use malachite_base::rounding_modes::RoundingMode;

impl ComplexFloat {
    /// Computes the average of two [`ComplexFloat`]s, rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// Both are taken by value. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded average are less than, equal to, or greater than those of
    /// the exact average. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_prec_round`](crate::Float::average_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::average_prec`] instead. If you want each part to have the maximum of the
    /// precisions of the corresponding parts of the inputs, consider using
    /// [`ComplexFloat::average_round`] instead. If both of these things are true, consider using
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .average_prec_round(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.844+0.21167i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_round(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.87377357+0.219i");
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

    /// Computes the average of two [`ComplexFloat`]s, rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// The first is taken by value and the second by reference. Two [`Ordering`]s are also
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
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_prec_round`](crate::Float::average_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::average_prec`] instead. If you want each part to have the maximum of the
    /// precisions of the corresponding parts of the inputs, consider using
    /// [`ComplexFloat::average_round`] instead. If both of these things are true, consider using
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .average_prec_round_val_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.844+0.21167i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_round_val_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.87377357+0.219i");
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

    /// Computes the average of two [`ComplexFloat`]s, rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// The first is taken by reference and the second by value. Two [`Ordering`]s are also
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
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_prec_round`](crate::Float::average_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::average_prec`] instead. If you want each part to have the maximum of the
    /// precisions of the corresponding parts of the inputs, consider using
    /// [`ComplexFloat::average_round`] instead. If both of these things are true, consider using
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.average_prec_round_ref_val(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.844+0.21167i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_round_ref_val(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.87377357+0.219i");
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

    /// Computes the average of two [`ComplexFloat`]s, rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// Both are taken by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded average are less than, equal to, or greater than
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
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_prec_round`](crate::Float::average_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::average_prec`] instead. If you want each part to have the maximum of the
    /// precisions of the corresponding parts of the inputs, consider using
    /// [`ComplexFloat::average_round`] instead. If both of these things are true, consider using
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.average_prec_round_ref_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.844+0.21167i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_round_ref_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.87377357+0.219i");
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

    /// Replaces a [`ComplexFloat`] with its average with another [`ComplexFloat`], rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexFloat`] on the right-hand side is taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded average are less than, equal to, or greater than those of the exact average.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_prec_round`](crate::Float::average_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::average_prec`] instead. If you want each part to have the maximum of the
    /// precisions of the corresponding parts of the inputs, consider using
    /// [`ComplexFloat::average_round`] instead. If both of these things are true, consider using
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.average_prec_round_assign(y.clone(), 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.844+0.21167i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.average_prec_round_assign(y, 20, 5, Nearest, Up),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.87377357+0.219i");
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

    /// Replaces a [`ComplexFloat`] with its average with another [`ComplexFloat`], rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexFloat`] on the right-hand side is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded average are less than, equal to, or greater than those of the exact
    /// average. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_prec_round`](crate::Float::average_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::average_prec`] instead. If you want each part to have the maximum of the
    /// precisions of the corresponding parts of the inputs, consider using
    /// [`ComplexFloat::average_round`] instead. If both of these things are true, consider using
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.average_prec_round_assign_ref(&y, 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.844+0.21167i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.average_prec_round_assign_ref(&y, 20, 5, Nearest, Up),
    ///     (Greater, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.87377357+0.219i");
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

    /// Computes the average of two [`ComplexFloat`]s, rounding each part of the result to the
    /// nearest value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. Both are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded average are less than, equal to, or
    /// greater than those of the exact average. Whenever a part of the result is NaN, its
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
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_prec`](crate::Float::average_prec).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::average_prec_round`]
    /// instead. If you want each part to have the maximum of the precisions of the corresponding
    /// parts of the inputs, consider using [`average`](Average::average) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().average_prec(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "0.875+0.21167i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "0.87377357+0.211i");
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

    /// Computes the average of two [`ComplexFloat`]s, rounding each part of the result to the
    /// nearest value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. The first is taken by value and the second by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded average
    /// are less than, equal to, or greater than those of the exact average. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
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
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_prec`](crate::Float::average_prec).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::average_prec_round`]
    /// instead. If you want each part to have the maximum of the precisions of the corresponding
    /// parts of the inputs, consider using [`average`](Average::average) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().average_prec_val_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "0.875+0.21167i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "0.87377357+0.211i");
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

    /// Computes the average of two [`ComplexFloat`]s, rounding each part of the result to the
    /// nearest value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. The first is taken by reference and the second by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded average
    /// are less than, equal to, or greater than those of the exact average. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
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
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_prec`](crate::Float::average_prec).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::average_prec_round`]
    /// instead. If you want each part to have the maximum of the precisions of the corresponding
    /// parts of the inputs, consider using [`average`](Average::average) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.average_prec_ref_val(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "0.875+0.21167i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "0.87377357+0.211i");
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

    /// Computes the average of two [`ComplexFloat`]s, rounding each part of the result to the
    /// nearest value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. Both are taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded average are less than, equal to, or
    /// greater than those of the exact average. Whenever a part of the result is NaN, its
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
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_prec`](crate::Float::average_prec).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::average_prec_round`]
    /// instead. If you want each part to have the maximum of the precisions of the corresponding
    /// parts of the inputs, consider using [`average`](Average::average) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.average_prec_ref_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "0.875+0.21167i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.average_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "0.87377357+0.211i");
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

    /// Replaces a [`ComplexFloat`] with its average with another [`ComplexFloat`], rounding each
    /// part of the result to the nearest value of the specified precision: `prec_re` for the real
    /// part and `prec_im` for the imaginary part. The [`ComplexFloat`] on the right-hand side is
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded average are less than, equal to, or greater than those of the
    /// exact average. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_prec`](crate::Float::average_prec).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::average_prec_round`]
    /// instead. If you want each part to have the maximum of the precisions of the corresponding
    /// parts of the inputs, consider using [`average`](Average::average) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.average_prec_assign(y.clone(), 5, 10), (Greater, Greater));
    /// assert_eq!(x.to_string(), "0.875+0.21167i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.average_prec_assign(y, 20, 5), (Greater, Less));
    /// assert_eq!(x.to_string(), "0.87377357+0.211i");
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

    /// Replaces a [`ComplexFloat`] with its average with another [`ComplexFloat`], rounding each
    /// part of the result to the nearest value of the specified precision: `prec_re` for the real
    /// part and `prec_im` for the imaginary part. The [`ComplexFloat`] on the right-hand side is
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded average are less than, equal to, or greater than those of the
    /// exact average. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_prec`](crate::Float::average_prec).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::average_prec_round`]
    /// instead. If you want each part to have the maximum of the precisions of the corresponding
    /// parts of the inputs, consider using [`average`](Average::average) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.average_prec_assign_ref(&y, 5, 10), (Greater, Greater));
    /// assert_eq!(x.to_string(), "0.875+0.21167i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.average_prec_assign_ref(&y, 20, 5), (Greater, Less));
    /// assert_eq!(x.to_string(), "0.87377357+0.211i");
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

    /// Computes the average of two [`ComplexFloat`]s, rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The precision of each part of the result is the
    /// maximum of the precisions of the corresponding parts of the inputs. Both are taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded average are less than, equal to, or greater than those of the exact average.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ is the maximum of the precisions of the real parts of the inputs, and $p_i$ the
    /// maximum of the precisions of the imaginary parts.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_round`](crate::Float::average_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::average_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the average cannot be
    /// represented exactly with the maximum of the precisions of the corresponding parts of the
    /// inputs.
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
    /// let (z, o_re, o_im) = x.clone().average_round(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.8737734631+0.2116554528i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let (z, o_re, o_im) = x.average_round(y, Up, Down);
    /// assert_eq!(z.to_string(), "0.8737734631+0.2116554528i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn average_round(
        self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.average_round(other.real, rm_re);
        let (imaginary, o_im) = self.imaginary.average_round(other.imaginary, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Computes the average of two [`ComplexFloat`]s, rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The precision of each part of the result is the
    /// maximum of the precisions of the corresponding parts of the inputs. The first is taken by
    /// value and the second by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded average are less than, equal to, or greater than
    /// those of the exact average. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ is the maximum of the precisions of the real parts of the inputs, and $p_i$ the
    /// maximum of the precisions of the imaginary parts.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_round`](crate::Float::average_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::average_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the average cannot be
    /// represented exactly with the maximum of the precisions of the corresponding parts of the
    /// inputs.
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
    /// let (z, o_re, o_im) = x.clone().average_round_val_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.8737734631+0.2116554528i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let (z, o_re, o_im) = x.average_round_val_ref(&y, Up, Down);
    /// assert_eq!(z.to_string(), "0.8737734631+0.2116554528i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn average_round_val_ref(
        self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.average_round_val_ref(&other.real, rm_re);
        let (imaginary, o_im) = self
            .imaginary
            .average_round_val_ref(&other.imaginary, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Computes the average of two [`ComplexFloat`]s, rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The precision of each part of the result is the
    /// maximum of the precisions of the corresponding parts of the inputs. The first is taken by
    /// reference and the second by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded average are less than, equal to, or greater than
    /// those of the exact average. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ is the maximum of the precisions of the real parts of the inputs, and $p_i$ the
    /// maximum of the precisions of the imaginary parts.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_round`](crate::Float::average_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::average_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the average cannot be
    /// represented exactly with the maximum of the precisions of the corresponding parts of the
    /// inputs.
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
    /// let (z, o_re, o_im) = x.average_round_ref_val(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.8737734631+0.2116554528i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let (z, o_re, o_im) = x.average_round_ref_val(y, Up, Down);
    /// assert_eq!(z.to_string(), "0.8737734631+0.2116554528i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn average_round_ref_val(
        &self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.average_round_ref_val(other.real, rm_re);
        let (imaginary, o_im) = self.imaginary.average_round_ref_val(other.imaginary, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Computes the average of two [`ComplexFloat`]s, rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The precision of each part of the result is the
    /// maximum of the precisions of the corresponding parts of the inputs. Both are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded average are less than, equal to, or greater than those of the exact
    /// average. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ is the maximum of the precisions of the real parts of the inputs, and $p_i$ the
    /// maximum of the precisions of the imaginary parts.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_round`](crate::Float::average_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::average_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the average cannot be
    /// represented exactly with the maximum of the precisions of the corresponding parts of the
    /// inputs.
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
    /// let (z, o_re, o_im) = x.average_round_ref_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.8737734631+0.2116554528i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let (z, o_re, o_im) = x.average_round_ref_ref(&y, Up, Down);
    /// assert_eq!(z.to_string(), "0.8737734631+0.2116554528i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn average_round_ref_ref(
        &self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = self.real.average_round_ref_ref(&other.real, rm_re);
        let (imaginary, o_im) = self
            .imaginary
            .average_round_ref_ref(&other.imaginary, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Replaces a [`ComplexFloat`] with its average with another [`ComplexFloat`], rounding the
    /// real part of the result with `rm_re` and the imaginary part with `rm_im`. The precision of
    /// each part of the result is the maximum of the precisions of the corresponding parts of the
    /// inputs. The [`ComplexFloat`] on the right-hand side is taken by value. Two [`Ordering`]s are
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
    /// Here $p_r$ is the maximum of the precisions of the real parts of the inputs, and $p_i$ the
    /// maximum of the precisions of the imaginary parts.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_round`](crate::Float::average_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::average_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the average cannot be
    /// represented exactly with the maximum of the precisions of the corresponding parts of the
    /// inputs.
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
    ///     x.average_round_assign(y.clone(), Floor, Ceiling),
    ///     (Equal, Equal)
    /// );
    /// assert_eq!(x.to_string(), "0.8737734631+0.2116554528i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.average_round_assign(y, Up, Down), (Equal, Equal));
    /// assert_eq!(x.to_string(), "0.8737734631+0.2116554528i");
    /// ```
    pub fn average_round_assign(
        &mut self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        (
            self.real.average_round_assign(other.real, rm_re),
            self.imaginary.average_round_assign(other.imaginary, rm_im),
        )
    }

    /// Replaces a [`ComplexFloat`] with its average with another [`ComplexFloat`], rounding the
    /// real part of the result with `rm_re` and the imaginary part with `rm_im`. The precision of
    /// each part of the result is the maximum of the precisions of the corresponding parts of the
    /// inputs. The [`ComplexFloat`] on the right-hand side is taken by reference. Two [`Ordering`]s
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
    /// Here $p_r$ is the maximum of the precisions of the real parts of the inputs, and $p_i$ the
    /// maximum of the precisions of the imaginary parts.
    ///
    /// The parts are averaged separately, so an infinite or NaN part does not affect the other part
    /// of the result. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::average_round`](crate::Float::average_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::average_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`average`](Average::average) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the average cannot be
    /// represented exactly with the maximum of the precisions of the corresponding parts of the
    /// inputs.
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
    ///     x.average_round_assign_ref(&y, Floor, Ceiling),
    ///     (Equal, Equal)
    /// );
    /// assert_eq!(x.to_string(), "0.8737734631+0.2116554528i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.average_round_assign_ref(&y, Up, Down), (Equal, Equal));
    /// assert_eq!(x.to_string(), "0.8737734631+0.2116554528i");
    /// ```
    pub fn average_round_assign_ref(
        &mut self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        (
            self.real.average_round_assign_ref(&other.real, rm_re),
            self.imaginary
                .average_round_assign_ref(&other.imaginary, rm_im),
        )
    }
}

impl Average<Self> for ComplexFloat {
    type Output = Self;

    /// Computes the average of two [`ComplexFloat`]s. Both are taken by value. The parts are
    /// averaged separately, following the rule for [`Float`](crate::Float)s: if a part of the
    /// result has a precision, it is the maximum of the precisions of the corresponding parts of
    /// the inputs, and it is rounded to nearest.
    ///
    /// $$
    /// f(x,y) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$ and $p_i$ in place of
    ///   $\Re((x+y)/2)$ and $p_r$.
    ///
    /// Here $p_r$ is the maximum of the precisions of the real parts of the inputs, and $p_i$ the
    /// maximum of the precisions of the imaginary parts.
    ///
    /// An infinite or NaN part does not affect the other part of the result. For each part, special
    /// cases, overflow, and underflow are handled as by [`Float`](crate::Float)'s `average`.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::average_round`]
    /// instead. If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::average_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::average_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Average;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .average(ComplexFloat::from_str("0.5+3.0i").unwrap())
    ///         .to_string(),
    ///     "1.0+0.50i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .average(ComplexFloat::from_str("-Infinity+1.0i").unwrap())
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

impl Average<&Self> for ComplexFloat {
    type Output = Self;

    /// Computes the average of two [`ComplexFloat`]s. The first is taken by value and the second by
    /// reference. The parts are averaged separately, following the rule for
    /// [`Float`](crate::Float)s: if a part of the result has a precision, it is the maximum of the
    /// precisions of the corresponding parts of the inputs, and it is rounded to nearest.
    ///
    /// $$
    /// f(x,y) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$ and $p_i$ in place of
    ///   $\Re((x+y)/2)$ and $p_r$.
    ///
    /// Here $p_r$ is the maximum of the precisions of the real parts of the inputs, and $p_i$ the
    /// maximum of the precisions of the imaginary parts.
    ///
    /// An infinite or NaN part does not affect the other part of the result. For each part, special
    /// cases, overflow, and underflow are handled as by [`Float`](crate::Float)'s `average`.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::average_round`]
    /// instead. If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::average_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::average_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Average;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .average(&ComplexFloat::from_str("0.5+3.0i").unwrap())
    ///         .to_string(),
    ///     "1.0+0.50i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+1.0i")
    ///         .unwrap()
    ///         .average(&ComplexFloat::from_str("-Infinity+1.0i").unwrap())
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

impl Average<ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the average of two [`ComplexFloat`]s. The first is taken by reference and the
    /// second by value. The parts are averaged separately, following the rule for
    /// [`Float`](crate::Float)s: if a part of the result has a precision, it is the maximum of the
    /// precisions of the corresponding parts of the inputs, and it is rounded to nearest.
    ///
    /// $$
    /// f(x,y) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$ and $p_i$ in place of
    ///   $\Re((x+y)/2)$ and $p_r$.
    ///
    /// Here $p_r$ is the maximum of the precisions of the real parts of the inputs, and $p_i$ the
    /// maximum of the precisions of the imaginary parts.
    ///
    /// An infinite or NaN part does not affect the other part of the result. For each part, special
    /// cases, overflow, and underflow are handled as by [`Float`](crate::Float)'s `average`.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::average_round`]
    /// instead. If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::average_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::average_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Average;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///         .average(ComplexFloat::from_str("0.5+3.0i").unwrap())
    ///         .to_string(),
    ///     "1.0+0.50i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .average(ComplexFloat::from_str("-Infinity+1.0i").unwrap())
    ///         .to_string(),
    ///     "NaN+1.0i"
    /// );
    /// ```
    #[inline]
    fn average(self, other: ComplexFloat) -> ComplexFloat {
        ComplexFloat {
            real: (&self.real).average(other.real),
            imaginary: (&self.imaginary).average(other.imaginary),
        }
    }
}

impl Average<&ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the average of two [`ComplexFloat`]s. Both are taken by reference. The parts are
    /// averaged separately, following the rule for [`Float`](crate::Float)s: if a part of the
    /// result has a precision, it is the maximum of the precisions of the corresponding parts of
    /// the inputs, and it is rounded to nearest.
    ///
    /// $$
    /// f(x,y) = (x+y)/2+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((x+y)/2)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((x+y)/2)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((x+y)/2)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((x+y)/2)$ and $p_i$ in place of
    ///   $\Re((x+y)/2)$ and $p_r$.
    ///
    /// Here $p_r$ is the maximum of the precisions of the real parts of the inputs, and $p_i$ the
    /// maximum of the precisions of the imaginary parts.
    ///
    /// An infinite or NaN part does not affect the other part of the result. For each part, special
    /// cases, overflow, and underflow are handled as by [`Float`](crate::Float)'s `average`.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::average_round`]
    /// instead. If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::average_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::average_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Average;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///         .average(&ComplexFloat::from_str("0.5+3.0i").unwrap())
    ///         .to_string(),
    ///     "1.0+0.50i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+1.0i").unwrap())
    ///         .average(&ComplexFloat::from_str("-Infinity+1.0i").unwrap())
    ///         .to_string(),
    ///     "NaN+1.0i"
    /// );
    /// ```
    #[inline]
    fn average(self, other: &ComplexFloat) -> ComplexFloat {
        ComplexFloat {
            real: (&self.real).average(&other.real),
            imaginary: (&self.imaginary).average(&other.imaginary),
        }
    }
}

impl AverageAssign<Self> for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its average with another [`ComplexFloat`], taking the other
    /// [`ComplexFloat`] by value. The parts are averaged separately, following the rule for
    /// [`Float`](crate::Float)s: if a part of the result has a precision, it is the maximum of the
    /// precisions of the corresponding parts of the inputs, and it is rounded to nearest.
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
    /// Here $p_r$ is the maximum of the precisions of the real parts of the inputs, and $p_i$ the
    /// maximum of the precisions of the imaginary parts.
    ///
    /// An infinite or NaN part does not affect the other part of the result. For each part, special
    /// cases, overflow, and underflow are handled as by [`Float`](crate::Float)'s `average`.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::average_round_assign`] instead. If you want to specify the precisions of the
    /// result, consider using [`ComplexFloat::average_prec_assign`] instead. If you want both of
    /// these things, consider using [`ComplexFloat::average_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AverageAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// x.average_assign(ComplexFloat::from_str("0.5+3.0i").unwrap());
    /// assert_eq!(x.to_string(), "1.0+0.50i");
    /// ```
    #[inline]
    fn average_assign(&mut self, other: Self) {
        self.real.average_assign(other.real);
        self.imaginary.average_assign(other.imaginary);
    }
}

impl AverageAssign<&Self> for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its average with another [`ComplexFloat`], taking the other
    /// [`ComplexFloat`] by reference. The parts are averaged separately, following the rule for
    /// [`Float`](crate::Float)s: if a part of the result has a precision, it is the maximum of the
    /// precisions of the corresponding parts of the inputs, and it is rounded to nearest.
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
    /// Here $p_r$ is the maximum of the precisions of the real parts of the inputs, and $p_i$ the
    /// maximum of the precisions of the imaginary parts.
    ///
    /// An infinite or NaN part does not affect the other part of the result. For each part, special
    /// cases, overflow, and underflow are handled as by [`Float`](crate::Float)'s `average`.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::average_round_assign`] instead. If you want to specify the precisions of the
    /// result, consider using [`ComplexFloat::average_prec_assign`] instead. If you want both of
    /// these things, consider using [`ComplexFloat::average_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AverageAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// x.average_assign(&ComplexFloat::from_str("0.5+3.0i").unwrap());
    /// assert_eq!(x.to_string(), "1.0+0.50i");
    /// ```
    #[inline]
    fn average_assign(&mut self, other: &Self) {
        self.real.average_assign(&other.real);
        self.imaginary.average_assign(&other.imaginary);
    }
}
