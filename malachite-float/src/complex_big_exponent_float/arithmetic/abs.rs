// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode;

impl ComplexBigExponentFloat {
    /// Computes the absolute value of a [`ComplexBigExponentFloat`], rounding the result to the
    /// specified precision and with the specified rounding mode. The [`ComplexBigExponentFloat`] is
    /// taken by value. An [`Ordering`] is also returned, indicating whether the rounded result is
    /// less than, equal to, or greater than the exact absolute value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p+1}$.
    /// - If $|x|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p}$.
    ///
    /// If $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$, computed with
    /// [`BigExponentFloat::hypot_prec_round`](crate::BigExponentFloat::hypot_prec_round). If either
    /// part of $x$ is infinite, the result is $\infty$, even if the other part is NaN; otherwise,
    /// if either part is NaN, so is the result. The result is never negative, and a zero result is
    /// always positive.
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexBigExponentFloat::abs_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the absolute value cannot be represented
    /// exactly with `prec` bits.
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
    /// let (y, o) = x.clone().abs_prec_round(5, Floor);
    /// assert_eq!(y.to_string(), "2.62");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().abs_prec_round(5, Ceiling);
    /// assert_eq!(y.to_string(), "2.75");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.clone().abs_prec_round(5, Nearest);
    /// assert_eq!(y.to_string(), "2.75");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.clone().abs_prec_round(20, Floor);
    /// assert_eq!(y.to_string(), "2.738640");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().abs_prec_round(20, Ceiling);
    /// assert_eq!(y.to_string(), "2.7386436");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_prec_round(20, Nearest);
    /// assert_eq!(y.to_string(), "2.7386436");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn abs_prec_round(self, prec: u64, rm: RoundingMode) -> (BigExponentFloat, Ordering) {
        self.real.hypot_prec_round(self.imaginary, prec, rm)
    }

    /// Computes the absolute value of a [`ComplexBigExponentFloat`], rounding the result to the
    /// specified precision and with the specified rounding mode. The [`ComplexBigExponentFloat`] is
    /// taken by reference. An [`Ordering`] is also returned, indicating whether the rounded result
    /// is less than, equal to, or greater than the exact absolute value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p+1}$.
    /// - If $|x|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p}$.
    ///
    /// If $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$, computed with
    /// [`BigExponentFloat::hypot_prec_round`](crate::BigExponentFloat::hypot_prec_round). If either
    /// part of $x$ is infinite, the result is $\infty$, even if the other part is NaN; otherwise,
    /// if either part is NaN, so is the result. The result is never negative, and a zero result is
    /// always positive.
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexBigExponentFloat::abs_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the absolute value cannot be represented
    /// exactly with `prec` bits.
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
    /// let (y, o) = x.abs_prec_round_ref(5, Floor);
    /// assert_eq!(y.to_string(), "2.62");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.abs_prec_round_ref(5, Ceiling);
    /// assert_eq!(y.to_string(), "2.75");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_prec_round_ref(5, Nearest);
    /// assert_eq!(y.to_string(), "2.75");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_prec_round_ref(20, Floor);
    /// assert_eq!(y.to_string(), "2.738640");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.abs_prec_round_ref(20, Ceiling);
    /// assert_eq!(y.to_string(), "2.7386436");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_prec_round_ref(20, Nearest);
    /// assert_eq!(y.to_string(), "2.7386436");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn abs_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (BigExponentFloat, Ordering) {
        self.real
            .hypot_prec_round_ref_ref(&self.imaginary, prec, rm)
    }

    /// Computes the absolute value of a [`ComplexBigExponentFloat`], rounding the result to the
    /// nearest value of the specified precision. The [`ComplexBigExponentFloat`] is taken by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded result is less than, equal
    /// to, or greater than the exact absolute value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,p) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |x|\rfloor-p}$.
    ///
    /// If $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$, computed with
    /// [`BigExponentFloat::hypot_prec_round`](crate::BigExponentFloat::hypot_prec_round). If either
    /// part of $x$ is infinite, the result is $\infty$, even if the other part is NaN; otherwise,
    /// if either part is NaN, so is the result. The result is never negative, and a zero result is
    /// always positive.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::abs_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().abs_prec(5);
    /// assert_eq!(y.to_string(), "2.75");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_prec(20);
    /// assert_eq!(y.to_string(), "2.7386436");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn abs_prec(self, prec: u64) -> (BigExponentFloat, Ordering) {
        self.real.hypot_prec(self.imaginary, prec)
    }

    /// Computes the absolute value of a [`ComplexBigExponentFloat`], rounding the result to the
    /// nearest value of the specified precision. The [`ComplexBigExponentFloat`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded result is less
    /// than, equal to, or greater than the exact absolute value. Although `NaN`s are not comparable
    /// to any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,p) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |x|\rfloor-p}$.
    ///
    /// If $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$, computed with
    /// [`BigExponentFloat::hypot_prec_round`](crate::BigExponentFloat::hypot_prec_round). If either
    /// part of $x$ is infinite, the result is $\infty$, even if the other part is NaN; otherwise,
    /// if either part is NaN, so is the result. The result is never negative, and a zero result is
    /// always positive.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::abs_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.abs_prec_ref(5);
    /// assert_eq!(y.to_string(), "2.75");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_prec_ref(20);
    /// assert_eq!(y.to_string(), "2.7386436");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn abs_prec_ref(&self, prec: u64) -> (BigExponentFloat, Ordering) {
        self.real.hypot_prec_ref_ref(&self.imaginary, prec)
    }
}
