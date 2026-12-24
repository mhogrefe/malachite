// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexFloat, Float};
use core::cmp::Ordering;
use core::mem::take;
use malachite_base::num::arithmetic::traits::{Abs, AbsAssign, Hypot};
use malachite_base::num::basic::traits::Zero;
use malachite_base::rounding_modes::RoundingMode;

impl ComplexFloat {
    /// Computes the absolute value of a [`ComplexFloat`], rounding the result to the specified
    /// precision and with the specified rounding mode. The [`ComplexFloat`] is taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded result is less than, equal to,
    /// or greater than the exact absolute value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// [`Float::hypot_prec_round`](crate::Float::hypot_prec_round). If either part of $x$ is
    /// infinite, the result is $\infty$, even if the other part is NaN; otherwise, if either part
    /// is NaN, so is the result. The result is never negative, and a zero result is always
    /// positive.
    ///
    /// Overflow is handled as in [`Float::hypot_prec_round`](crate::Float::hypot_prec_round).
    /// Underflow is not possible, since the absolute value of $x$ is at least as large as that of
    /// each of its parts.
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexFloat::abs_prec`] instead. If
    /// you know that your target precision is the maximum precision of the parts of the input,
    /// consider using [`ComplexFloat::abs_round`] instead. If both of these things are true,
    /// consider using [`ComplexFloat::abs`](malachite_base::num::arithmetic::traits::Abs::abs)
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    /// assert_eq!(y.to_string(), "2.7386398");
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
    pub fn abs_prec_round(self, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
        self.real.hypot_prec_round(self.imaginary, prec, rm)
    }

    /// Computes the absolute value of a [`ComplexFloat`], rounding the result to the specified
    /// precision and with the specified rounding mode. The [`ComplexFloat`] is taken by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded result is less than, equal
    /// to, or greater than the exact absolute value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// [`Float::hypot_prec_round`](crate::Float::hypot_prec_round). If either part of $x$ is
    /// infinite, the result is $\infty$, even if the other part is NaN; otherwise, if either part
    /// is NaN, so is the result. The result is never negative, and a zero result is always
    /// positive.
    ///
    /// Overflow is handled as in [`Float::hypot_prec_round`](crate::Float::hypot_prec_round).
    /// Underflow is not possible, since the absolute value of $x$ is at least as large as that of
    /// each of its parts.
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexFloat::abs_prec`] instead. If
    /// you know that your target precision is the maximum precision of the parts of the input,
    /// consider using [`ComplexFloat::abs_round`] instead. If both of these things are true,
    /// consider using [`ComplexFloat::abs`](malachite_base::num::arithmetic::traits::Abs::abs)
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    /// assert_eq!(y.to_string(), "2.7386398");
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
    pub fn abs_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
        self.real
            .hypot_prec_round_ref_ref(&self.imaginary, prec, rm)
    }

    /// Computes the absolute value of a [`ComplexFloat`], rounding the result to the nearest value
    /// of the specified precision. The [`ComplexFloat`] is taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded result is less than, equal to, or greater than the
    /// exact absolute value. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,p) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |x|\rfloor-p}$.
    ///
    /// If $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$, computed with
    /// [`Float::hypot_prec_round`](crate::Float::hypot_prec_round). If either part of $x$ is
    /// infinite, the result is $\infty$, even if the other part is NaN; otherwise, if either part
    /// is NaN, so is the result. The result is never negative, and a zero result is always
    /// positive.
    ///
    /// Overflow is handled as in [`Float::hypot_prec_round`](crate::Float::hypot_prec_round).
    /// Underflow is not possible, since the absolute value of $x$ is at least as large as that of
    /// each of its parts.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::abs_prec_round`] instead. If you know that your target precision is the
    /// maximum precision of the parts of the input, consider using
    /// [`ComplexFloat::abs`](malachite_base::num::arithmetic::traits::Abs::abs) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    pub fn abs_prec(self, prec: u64) -> (Float, Ordering) {
        self.real.hypot_prec(self.imaginary, prec)
    }

    /// Computes the absolute value of a [`ComplexFloat`], rounding the result to the nearest value
    /// of the specified precision. The [`ComplexFloat`] is taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded result is less than, equal to, or greater than
    /// the exact absolute value. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,p) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |x|\rfloor-p}$.
    ///
    /// If $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$, computed with
    /// [`Float::hypot_prec_round`](crate::Float::hypot_prec_round). If either part of $x$ is
    /// infinite, the result is $\infty$, even if the other part is NaN; otherwise, if either part
    /// is NaN, so is the result. The result is never negative, and a zero result is always
    /// positive.
    ///
    /// Overflow is handled as in [`Float::hypot_prec_round`](crate::Float::hypot_prec_round).
    /// Underflow is not possible, since the absolute value of $x$ is at least as large as that of
    /// each of its parts.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::abs_prec_round`] instead. If you know that your target precision is the
    /// maximum precision of the parts of the input, consider using
    /// [`ComplexFloat::abs`](malachite_base::num::arithmetic::traits::Abs::abs) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    pub fn abs_prec_ref(&self, prec: u64) -> (Float, Ordering) {
        self.real.hypot_prec_ref_ref(&self.imaginary, prec)
    }

    /// Computes the absolute value of a [`ComplexFloat`], rounding the result with the specified
    /// rounding mode. The [`ComplexFloat`] is taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded result is less than, equal to, or greater than the exact
    /// absolute value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the result is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p+1}$, where $p$ is the maximum precision of the parts of the
    ///   input.
    /// - If $|x|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p}$, where $p$ is the maximum precision of the parts of the
    ///   input.
    ///
    /// If $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$, computed with
    /// [`Float::hypot_prec_round`](crate::Float::hypot_prec_round). If either part of $x$ is
    /// infinite, the result is $\infty$, even if the other part is NaN; otherwise, if either part
    /// is NaN, so is the result. The result is never negative, and a zero result is always
    /// positive.
    ///
    /// Overflow is handled as in [`Float::hypot_prec_round`](crate::Float::hypot_prec_round).
    /// Underflow is not possible, since the absolute value of $x$ is at least as large as that of
    /// each of its parts.
    ///
    /// If you want to specify an output precision, consider using [`ComplexFloat::abs_prec_round`]
    /// instead. If you know you'll be using the `Nearest` rounding mode, consider using
    /// [`ComplexFloat::abs`](malachite_base::num::arithmetic::traits::Abs::abs) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the absolute value cannot be represented exactly with the
    /// maximum precision of the parts of the input.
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
    /// let (y, o) = x.clone().abs_round(Floor);
    /// assert_eq!(y.to_string(), "2.738643289");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().abs_round(Ceiling);
    /// assert_eq!(y.to_string(), "2.738643318");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_round(Nearest);
    /// assert_eq!(y.to_string(), "2.738643289");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn abs_round(self, rm: RoundingMode) -> (Float, Ordering) {
        self.real.hypot_round(self.imaginary, rm)
    }

    /// Computes the absolute value of a [`ComplexFloat`], rounding the result with the specified
    /// rounding mode. The [`ComplexFloat`] is taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded result is less than, equal to, or greater than the exact
    /// absolute value. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the result is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p+1}$, where $p$ is the maximum precision of the parts of the
    ///   input.
    /// - If $|x|$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p}$, where $p$ is the maximum precision of the parts of the
    ///   input.
    ///
    /// If $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$, computed with
    /// [`Float::hypot_prec_round`](crate::Float::hypot_prec_round). If either part of $x$ is
    /// infinite, the result is $\infty$, even if the other part is NaN; otherwise, if either part
    /// is NaN, so is the result. The result is never negative, and a zero result is always
    /// positive.
    ///
    /// Overflow is handled as in [`Float::hypot_prec_round`](crate::Float::hypot_prec_round).
    /// Underflow is not possible, since the absolute value of $x$ is at least as large as that of
    /// each of its parts.
    ///
    /// If you want to specify an output precision, consider using [`ComplexFloat::abs_prec_round`]
    /// instead. If you know you'll be using the `Nearest` rounding mode, consider using
    /// [`ComplexFloat::abs`](malachite_base::num::arithmetic::traits::Abs::abs) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the absolute value cannot be represented exactly with the
    /// maximum precision of the parts of the input.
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
    /// let (y, o) = x.abs_round_ref(Floor);
    /// assert_eq!(y.to_string(), "2.738643289");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.abs_round_ref(Ceiling);
    /// assert_eq!(y.to_string(), "2.738643318");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_round_ref(Nearest);
    /// assert_eq!(y.to_string(), "2.738643289");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn abs_round_ref(&self, rm: RoundingMode) -> (Float, Ordering) {
        self.real.hypot_round_ref_ref(&self.imaginary, rm)
    }
}

impl Abs for ComplexFloat {
    type Output = Float;

    /// Computes the absolute value of a [`ComplexFloat`], taking it by value. The result is a
    /// [`Float`]. The precision of the result is the maximum precision of the parts of the input,
    /// and it is rounded to the nearest value of that precision.
    ///
    /// $$
    /// f(x) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |x|\rfloor-p}$,
    ///   where $p$ is the maximum precision of the parts of the input.
    ///
    /// If $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$, computed with
    /// [`Float::hypot_prec_round`](crate::Float::hypot_prec_round). If either part of $x$ is
    /// infinite, the result is $\infty$, even if the other part is NaN; otherwise, if either part
    /// is NaN, so is the result. The result is never negative, and a zero result is always
    /// positive.
    ///
    /// Overflow is handled as in [`Float::hypot_prec_round`](crate::Float::hypot_prec_round).
    /// Underflow is not possible, since the absolute value of $x$ is at least as large as that of
    /// each of its parts.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::abs_round`] instead. If you want to specify the output precision, consider
    /// using [`ComplexFloat::abs_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::abs_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Abs;
    /// use malachite_float::ComplexFloat;
    ///
    /// let x = ComplexFloat::from_str("20.0+21.0i").unwrap();
    /// assert_eq!(x.abs().to_string(), "29.0");
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.abs().to_string(), "2.738643289");
    ///
    /// let x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    /// assert_eq!(x.abs().to_string(), "Infinity");
    /// ```
    #[inline]
    fn abs(self) -> Float {
        self.real.hypot(self.imaginary)
    }
}

impl Abs for &ComplexFloat {
    type Output = Float;

    /// Computes the absolute value of a [`ComplexFloat`], taking it by reference. The result is a
    /// [`Float`]. The precision of the result is the maximum precision of the parts of the input,
    /// and it is rounded to the nearest value of that precision.
    ///
    /// $$
    /// f(x) = |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |x|\rfloor-p}$,
    ///   where $p$ is the maximum precision of the parts of the input.
    ///
    /// If $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$, computed with
    /// [`Float::hypot_prec_round`](crate::Float::hypot_prec_round). If either part of $x$ is
    /// infinite, the result is $\infty$, even if the other part is NaN; otherwise, if either part
    /// is NaN, so is the result. The result is never negative, and a zero result is always
    /// positive.
    ///
    /// Overflow is handled as in [`Float::hypot_prec_round`](crate::Float::hypot_prec_round).
    /// Underflow is not possible, since the absolute value of $x$ is at least as large as that of
    /// each of its parts.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::abs_round`] instead. If you want to specify the output precision, consider
    /// using [`ComplexFloat::abs_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::abs_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Abs;
    /// use malachite_float::ComplexFloat;
    ///
    /// let x = ComplexFloat::from_str("20.0+21.0i").unwrap();
    /// assert_eq!((&x).abs().to_string(), "29.0");
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!((&x).abs().to_string(), "2.738643289");
    ///
    /// let x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    /// assert_eq!((&x).abs().to_string(), "Infinity");
    /// ```
    #[inline]
    fn abs(self) -> Float {
        (&self.real).hypot(&self.imaginary)
    }
}

impl AbsAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its absolute value, which becomes the real part. The
    /// imaginary part becomes positive zero. The precision of the result is the maximum precision
    /// of the parts of the input, and it is rounded to the nearest value of that precision.
    ///
    /// $$
    /// x \gets |x|+\varepsilon.
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |x|\rfloor-p}$,
    ///   where $p$ is the maximum precision of the parts of the input.
    ///
    /// If $x=a+bi$, the absolute value is $\sqrt{a^2+b^2}$, computed with
    /// [`Float::hypot_prec_round`](crate::Float::hypot_prec_round). If either part of $x$ is
    /// infinite, the result is $\infty$, even if the other part is NaN; otherwise, if either part
    /// is NaN, so is the result. The result is never negative, and a zero result is always
    /// positive.
    ///
    /// Overflow is handled as in [`Float::hypot_prec_round`](crate::Float::hypot_prec_round).
    /// Underflow is not possible, since the absolute value of $x$ is at least as large as that of
    /// each of its parts.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::abs_round`] instead. If you want to specify the output precision, consider
    /// using [`ComplexFloat::abs_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::abs_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AbsAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("20.0+21.0i").unwrap();
    /// x.abs_assign();
    /// assert_eq!(x.to_string(), "29.0");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.abs_assign();
    /// assert_eq!(x.to_string(), "2.738643289");
    ///
    /// let mut x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    /// x.abs_assign();
    /// assert_eq!(x.to_string(), "Infinity");
    /// ```
    fn abs_assign(&mut self) {
        *self = Self {
            real: take(self).abs(),
            imaginary: Float::ZERO,
        };
    }
}
