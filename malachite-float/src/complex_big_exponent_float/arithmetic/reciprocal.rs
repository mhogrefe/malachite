// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::div::div_helper;
use core::cmp::Ordering;
use malachite_base::num::basic::traits::One;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;

impl ComplexBigExponentFloat {
    /// Takes the reciprocal of a [`ComplexBigExponentFloat`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded reciprocal are less
    /// than, equal to, or greater than those of the exact reciprocal. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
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
    /// NaN, and its reciprocal is zero. Since there is no negative zero, the parts of the
    /// reciprocal of zero are both NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::reciprocal_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().reciprocal_prec_round(5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.0430+0.36279i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.reciprocal_prec_round(20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.044443429+0.38i");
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

    /// Takes the reciprocal of a [`ComplexBigExponentFloat`], rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded reciprocal are less
    /// than, equal to, or greater than those of the exact reciprocal. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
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
    /// NaN, and its reciprocal is zero. Since there is no negative zero, the parts of the
    /// reciprocal of zero are both NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::reciprocal_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.reciprocal_prec_round_ref(5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.0430+0.36279i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.reciprocal_prec_round_ref(20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "0.044443429+0.38i");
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

    /// Replaces a [`ComplexBigExponentFloat`] with its reciprocal, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded reciprocal are less than, equal to, or greater than those of
    /// the exact reciprocal. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// NaN, and its reciprocal is zero. Since there is no negative zero, the parts of the
    /// reciprocal of zero are both NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::reciprocal_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.reciprocal_prec_round_assign(5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.0430+0.36279i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.reciprocal_prec_round_assign(20, 5, Nearest, Up),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "0.044443429+0.38i");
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

    /// Takes the reciprocal of a [`ComplexBigExponentFloat`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded reciprocal are
    /// less than, equal to, or greater than those of the exact reciprocal. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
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
    /// NaN, and its reciprocal is zero. Since there is no negative zero, the parts of the
    /// reciprocal of zero are both NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::reciprocal_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().reciprocal_prec(5, 10);
    /// assert_eq!(z.to_string(), "0.0449+0.3623i");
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

    /// Takes the reciprocal of a [`ComplexBigExponentFloat`], rounding each part of the result to
    /// the nearest value of the specified precision: `prec_re` for the real part and `prec_im` for
    /// the imaginary part. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded reciprocal
    /// are less than, equal to, or greater than those of the exact reciprocal. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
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
    /// NaN, and its reciprocal is zero. Since there is no negative zero, the parts of the
    /// reciprocal of zero are both NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::reciprocal_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.reciprocal_prec_ref(5, 10);
    /// assert_eq!(z.to_string(), "0.0449+0.3623i");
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

    /// Replaces a [`ComplexBigExponentFloat`] with its reciprocal, rounding each part of the result
    /// to the nearest value of the specified precision: `prec_re` for the real part and `prec_im`
    /// for the imaginary part. Two [`Ordering`]s are also returned, indicating whether the real and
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
    /// NaN, and its reciprocal is zero. Since there is no negative zero, the parts of the
    /// reciprocal of zero are both NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::reciprocal_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.reciprocal_prec_assign(5, 10), (Greater, Less));
    /// assert_eq!(x.to_string(), "0.0449+0.3623i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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
}
