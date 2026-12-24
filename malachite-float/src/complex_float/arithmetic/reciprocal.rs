// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_float::arithmetic::div::div_helper;
use crate::complex_float::arithmetic::square::square_prec_of;
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::{Reciprocal, ReciprocalAssign};
use malachite_base::num::basic::traits::One;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;

impl ComplexFloat {
    /// Takes the reciprocal of a [`ComplexFloat`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded reciprocal are less than, equal to, or greater
    /// than those of the exact reciprocal. Whenever a part of the result is NaN, its [`Ordering`]
    /// is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 1/x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(1/x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(1/x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(1/x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/x)$, $p_r$, and $m_r$.
    ///
    /// If the input is $a+bi$, the real part of the reciprocal is $a/(a^2+b^2)$ and the imaginary
    /// part is $-b/(a^2+b^2)$. Each part is rounded only once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its reciprocal is zero. If the input is zero, the real part of the result is an
    /// infinity with the sign of $a$, and the imaginary part is NaN. If neither part of a value is
    /// NaN, then the reciprocal of its conjugate is the conjugate of its reciprocal, even when some
    /// of the parts are zeros.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::reciprocal_prec`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::reciprocal_round`]
    /// instead. If both of these things are true, consider using
    /// [`reciprocal`](malachite_base::num::arithmetic::traits::Reciprocal::reciprocal) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the reciprocal cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().reciprocal_prec_round(5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.0430+0.36279i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.reciprocal_prec_round(20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.044443429+0.375i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[inline]
    pub fn reciprocal_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        div_helper(
            None,
            &Natural::ONE,
            &self,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Takes the reciprocal of a [`ComplexFloat`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded reciprocal are less than, equal to, or
    /// greater than those of the exact reciprocal. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 1/x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(1/x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(1/x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(1/x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/x)$, $p_r$, and $m_r$.
    ///
    /// If the input is $a+bi$, the real part of the reciprocal is $a/(a^2+b^2)$ and the imaginary
    /// part is $-b/(a^2+b^2)$. Each part is rounded only once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its reciprocal is zero. If the input is zero, the real part of the result is an
    /// infinity with the sign of $a$, and the imaginary part is NaN. If neither part of a value is
    /// NaN, then the reciprocal of its conjugate is the conjugate of its reciprocal, even when some
    /// of the parts are zeros.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::reciprocal_prec`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::reciprocal_round`]
    /// instead. If both of these things are true, consider using
    /// [`reciprocal`](malachite_base::num::arithmetic::traits::Reciprocal::reciprocal) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the reciprocal cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.reciprocal_prec_round_ref(5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.0430+0.36279i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.reciprocal_prec_round_ref(20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.044443429+0.375i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[inline]
    pub fn reciprocal_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        div_helper(
            None,
            &Natural::ONE,
            self,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Replaces a [`ComplexFloat`] with its reciprocal, rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded reciprocal are less than, equal to, or greater than those of the exact reciprocal.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets 1/x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(1/x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(1/x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(1/x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/x)$, $p_r$, and $m_r$.
    ///
    /// If the input is $a+bi$, the real part of the reciprocal is $a/(a^2+b^2)$ and the imaginary
    /// part is $-b/(a^2+b^2)$. Each part is rounded only once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its reciprocal is zero. If the input is zero, the real part of the result is an
    /// infinity with the sign of $a$, and the imaginary part is NaN. If neither part of a value is
    /// NaN, then the reciprocal of its conjugate is the conjugate of its reciprocal, even when some
    /// of the parts are zeros.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::reciprocal_prec`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::reciprocal_round`]
    /// instead. If both of these things are true, consider using
    /// [`reciprocal`](malachite_base::num::arithmetic::traits::Reciprocal::reciprocal) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the reciprocal cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.reciprocal_prec_round_assign(5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.0430+0.36279i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.reciprocal_prec_round_assign(20, 5, Nearest, Up),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.044443429+0.375i");
    /// ```
    pub fn reciprocal_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = div_helper(
            None,
            &Natural::ONE,
            self,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = result;
        (o_re, o_im)
    }

    /// Takes the reciprocal of a [`ComplexFloat`], rounding each part of the result to the nearest
    /// value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded reciprocal are less than,
    /// equal to, or greater than those of the exact reciprocal. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = 1/x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(1/x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/x)$ and $p_i$ in place of $\Re(1/x)$ and
    ///   $p_r$.
    ///
    /// If the input is $a+bi$, the real part of the reciprocal is $a/(a^2+b^2)$ and the imaginary
    /// part is $-b/(a^2+b^2)$. Each part is rounded only once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its reciprocal is zero. If the input is zero, the real part of the result is an
    /// infinity with the sign of $a$, and the imaginary part is NaN. If neither part of a value is
    /// NaN, then the reciprocal of its conjugate is the conjugate of its reciprocal, even when some
    /// of the parts are zeros.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::reciprocal_prec_round`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`reciprocal`](malachite_base::num::arithmetic::traits::Reciprocal::reciprocal) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    ///
    /// let (z, o_re, o_im) = x.clone().reciprocal_prec(5, 10);
    /// assert_eq!(z.to_string(), "0.0449+0.36230i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    ///
    /// let (z, o_re, o_im) = x.reciprocal_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.044443429+0.359i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[inline]
    pub fn reciprocal_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        div_helper(
            None,
            &Natural::ONE,
            &self,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Takes the reciprocal of a [`ComplexFloat`], rounding each part of the result to the nearest
    /// value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded reciprocal are less
    /// than, equal to, or greater than those of the exact reciprocal. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = 1/x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(1/x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/x)$ and $p_i$ in place of $\Re(1/x)$ and
    ///   $p_r$.
    ///
    /// If the input is $a+bi$, the real part of the reciprocal is $a/(a^2+b^2)$ and the imaginary
    /// part is $-b/(a^2+b^2)$. Each part is rounded only once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its reciprocal is zero. If the input is zero, the real part of the result is an
    /// infinity with the sign of $a$, and the imaginary part is NaN. If neither part of a value is
    /// NaN, then the reciprocal of its conjugate is the conjugate of its reciprocal, even when some
    /// of the parts are zeros.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::reciprocal_prec_round`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`reciprocal`](malachite_base::num::arithmetic::traits::Reciprocal::reciprocal) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    ///
    /// let (z, o_re, o_im) = x.reciprocal_prec_ref(5, 10);
    /// assert_eq!(z.to_string(), "0.0449+0.36230i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    ///
    /// let (z, o_re, o_im) = x.reciprocal_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "0.044443429+0.359i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[inline]
    pub fn reciprocal_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        div_helper(
            None,
            &Natural::ONE,
            self,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Replaces a [`ComplexFloat`] with its reciprocal, rounding each part of the result to the
    /// nearest value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded reciprocal are less than, equal to, or greater than those of
    /// the exact reciprocal. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets 1/x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(1/x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/x)$ and $p_i$ in place of $\Re(1/x)$ and
    ///   $p_r$.
    ///
    /// If the input is $a+bi$, the real part of the reciprocal is $a/(a^2+b^2)$ and the imaginary
    /// part is $-b/(a^2+b^2)$. Each part is rounded only once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its reciprocal is zero. If the input is zero, the real part of the result is an
    /// infinity with the sign of $a$, and the imaginary part is NaN. If neither part of a value is
    /// NaN, then the reciprocal of its conjugate is the conjugate of its reciprocal, even when some
    /// of the parts are zeros.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::reciprocal_prec_round`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`reciprocal`](malachite_base::num::arithmetic::traits::Reciprocal::reciprocal) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.reciprocal_prec_assign(5, 10), (Greater, Less));
    /// assert_eq!(x.to_string(), "0.0449+0.36230i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.reciprocal_prec_assign(20, 5), (Less, Less));
    /// assert_eq!(x.to_string(), "0.044443429+0.359i");
    /// ```
    pub fn reciprocal_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = div_helper(
            None,
            &Natural::ONE,
            self,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = result;
        (o_re, o_im)
    }

    /// Takes the reciprocal of a [`ComplexFloat`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the result is
    /// the maximum of the precisions of the two parts of the input. The [`ComplexFloat`] is taken
    /// by value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded reciprocal are less than, equal to, or greater than those of the exact
    /// reciprocal. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = 1/x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(1/x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(1/x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(1/x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the input.
    ///
    /// If the input is $a+bi$, the real part of the reciprocal is $a/(a^2+b^2)$ and the imaginary
    /// part is $-b/(a^2+b^2)$. Each part is rounded only once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its reciprocal is zero. If the input is zero, the real part of the result is an
    /// infinity with the sign of $a$, and the imaginary part is NaN. If neither part of a value is
    /// NaN, then the reciprocal of its conjugate is the conjugate of its reciprocal, even when some
    /// of the parts are zeros.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::reciprocal_prec_round`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using
    /// [`reciprocal`](malachite_base::num::arithmetic::traits::Reciprocal::reciprocal) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the reciprocal cannot be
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
    ///
    /// let (z, o_re, o_im) = x.clone().reciprocal_round(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.04444345366+0.3624295034i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.reciprocal_round(Up, Down);
    /// assert_eq!(z.to_string(), "0.04444345413+0.3624294996i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    pub fn reciprocal_round(
        self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        div_helper(None, &Natural::ONE, &self, (prec, prec), (rm_re, rm_im))
    }

    /// Takes the reciprocal of a [`ComplexFloat`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the result is
    /// the maximum of the precisions of the two parts of the input. The [`ComplexFloat`] is taken
    /// by reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded reciprocal are less than, equal to, or greater than those of the exact
    /// reciprocal. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_i) = 1/x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(1/x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(1/x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(1/x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the input.
    ///
    /// If the input is $a+bi$, the real part of the reciprocal is $a/(a^2+b^2)$ and the imaginary
    /// part is $-b/(a^2+b^2)$. Each part is rounded only once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its reciprocal is zero. If the input is zero, the real part of the result is an
    /// infinity with the sign of $a$, and the imaginary part is NaN. If neither part of a value is
    /// NaN, then the reciprocal of its conjugate is the conjugate of its reciprocal, even when some
    /// of the parts are zeros.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::reciprocal_prec_round`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using
    /// [`reciprocal`](malachite_base::num::arithmetic::traits::Reciprocal::reciprocal) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the reciprocal cannot be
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
    ///
    /// let (z, o_re, o_im) = x.reciprocal_round_ref(Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.04444345366+0.3624295034i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.reciprocal_round_ref(Up, Down);
    /// assert_eq!(z.to_string(), "0.04444345413+0.3624294996i");
    /// assert_eq!((o_re, o_im), (Greater, Less));
    /// ```
    pub fn reciprocal_round_ref(
        &self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        div_helper(None, &Natural::ONE, self, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with its reciprocal, rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the result is
    /// the maximum of the precisions of the two parts of the input. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded reciprocal are less
    /// than, equal to, or greater than those of the exact reciprocal. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets 1/x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(1/x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(1/x)|\rfloor-p_r+1}$.
    /// - If $\Re(1/x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(1/x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(1/x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the input.
    ///
    /// If the input is $a+bi$, the real part of the reciprocal is $a/(a^2+b^2)$ and the imaginary
    /// part is $-b/(a^2+b^2)$. Each part is rounded only once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its reciprocal is zero. If the input is zero, the real part of the result is an
    /// infinity with the sign of $a$, and the imaginary part is NaN. If neither part of a value is
    /// NaN, then the reciprocal of its conjugate is the conjugate of its reciprocal, even when some
    /// of the parts are zeros.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::reciprocal_prec_round`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using
    /// [`reciprocal`](malachite_base::num::arithmetic::traits::Reciprocal::reciprocal) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the reciprocal cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.reciprocal_round_assign(Floor, Ceiling), (Less, Greater));
    /// assert_eq!(x.to_string(), "0.04444345366+0.3624295034i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.reciprocal_round_assign(Up, Down), (Greater, Less));
    /// assert_eq!(x.to_string(), "0.04444345413+0.3624294996i");
    /// ```
    pub fn reciprocal_round_assign(
        &mut self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (result, o_re, o_im) =
            div_helper(None, &Natural::ONE, self, (prec, prec), (rm_re, rm_im));
        *self = result;
        (o_re, o_im)
    }
}

impl Reciprocal for ComplexFloat {
    type Output = Self;

    /// Takes the reciprocal of a [`ComplexFloat`], taking it by value. The precision of both parts
    /// of the result is the maximum of the precisions of the two parts of the input. The parts are
    /// rounded to nearest.
    ///
    /// $$
    /// f(x) = 1/x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(1/x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/x)$ and $p_i$ in place of $\Re(1/x)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the input.
    ///
    /// If the input is $a+bi$, the real part of the reciprocal is $a/(a^2+b^2)$ and the imaginary
    /// part is $-b/(a^2+b^2)$. Each part is rounded only once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its reciprocal is zero. If the input is zero, the real part of the result is an
    /// infinity with the sign of $a$, and the imaginary part is NaN. If neither part of a value is
    /// NaN, then the reciprocal of its conjugate is the conjugate of its reciprocal, even when some
    /// of the parts are zeros.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::reciprocal_round`]
    /// instead. If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::reciprocal_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::reciprocal_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Reciprocal;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.0-1.0i")
    ///         .unwrap()
    ///         .reciprocal()
    ///         .to_string(),
    ///     "0.50+0.50i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("Infinity+NaN*i")
    ///         .unwrap()
    ///         .reciprocal()
    ///         .to_string(),
    ///     "-0.0i"
    /// );
    /// ```
    #[inline]
    fn reciprocal(self) -> Self {
        self.reciprocal_round(Nearest, Nearest).0
    }
}

impl Reciprocal for &ComplexFloat {
    type Output = ComplexFloat;

    /// Takes the reciprocal of a [`ComplexFloat`], taking it by reference. The precision of both
    /// parts of the result is the maximum of the precisions of the two parts of the input. The
    /// parts are rounded to nearest.
    ///
    /// $$
    /// f(x) = 1/x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(1/x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/x)$ and $p_i$ in place of $\Re(1/x)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the input.
    ///
    /// If the input is $a+bi$, the real part of the reciprocal is $a/(a^2+b^2)$ and the imaginary
    /// part is $-b/(a^2+b^2)$. Each part is rounded only once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its reciprocal is zero. If the input is zero, the real part of the result is an
    /// infinity with the sign of $a$, and the imaginary part is NaN. If neither part of a value is
    /// NaN, then the reciprocal of its conjugate is the conjugate of its reciprocal, even when some
    /// of the parts are zeros.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::reciprocal_round`]
    /// instead. If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::reciprocal_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::reciprocal_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Reciprocal;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.0-1.0i").unwrap())
    ///         .reciprocal()
    ///         .to_string(),
    ///     "0.50+0.50i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///         .reciprocal()
    ///         .to_string(),
    ///     "-0.0i"
    /// );
    /// ```
    #[inline]
    fn reciprocal(self) -> ComplexFloat {
        self.reciprocal_round_ref(Nearest, Nearest).0
    }
}

impl ReciprocalAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its reciprocal. The precision of both parts of the result
    /// is the maximum of the precisions of the two parts of the input. The parts are rounded to
    /// nearest.
    ///
    /// $$
    /// x \gets 1/x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(1/x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(1/x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(1/x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(1/x)$ and $p_i$ in place of $\Re(1/x)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the two parts of the input.
    ///
    /// If the input is $a+bi$, the real part of the reciprocal is $a/(a^2+b^2)$ and the imaginary
    /// part is $-b/(a^2+b^2)$. Each part is rounded only once. Infinities are handled as in Annex G
    /// of the C99 standard: a value with an infinite part is an infinity, even if its other part is
    /// NaN, and its reciprocal is zero. If the input is zero, the real part of the result is an
    /// infinity with the sign of $a$, and the imaginary part is NaN. If neither part of a value is
    /// NaN, then the reciprocal of its conjugate is the conjugate of its reciprocal, even when some
    /// of the parts are zeros.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::reciprocal_round`]
    /// instead. If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::reciprocal_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::reciprocal_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::ReciprocalAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("1.0-1.0i").unwrap();
    /// x.reciprocal_assign();
    /// assert_eq!(x.to_string(), "0.50+0.50i");
    /// ```
    #[inline]
    fn reciprocal_assign(&mut self) {
        self.reciprocal_round_assign(Nearest, Nearest);
    }
}
