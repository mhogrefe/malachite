// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::arithmetic::square::{add_or_subtract_squares, square_prec_of};
use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::{AbsSquared, AbsSquaredAssign};
use malachite_base::num::basic::traits::{Infinity, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// This is equivalent to `mpc_norm` from `norm.c`, MPC 1.4.1.
fn abs_squared_helper(x: &ComplexFloat, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
    assert_ne!(prec, 0);
    let (a, b) = (&x.real, &x.imaginary);
    if abs_is_infinite(a, b) {
        (Float::INFINITY, Equal)
    } else if *a == 0u32 {
        b.square_prec_round_ref(prec, rm)
    } else if *b == 0u32 {
        a.square_prec_round_ref(prec, rm)
    } else {
        add_or_subtract_squares(a, b, false, prec, rm)
    }
}

impl ComplexFloat {
    /// Computes the squared absolute value of a [`ComplexFloat`], rounding the result to the
    /// specified precision and with the specified rounding mode. The [`ComplexFloat`] is taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded result is less than,
    /// equal to, or greater than the exact squared absolute value. Although `NaN`s are not
    /// comparable to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = |x|^2+\varepsilon.
    /// $$
    /// - If $|x|^2$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|^2$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |x|^2\rfloor-p+1}$.
    /// - If $|x|^2$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |x|^2\rfloor-p}$.
    ///
    /// If $x=a+bi$, the squared absolute value is $a^2+b^2$. It is computed exactly and rounded
    /// once. If either part of $x$ is infinite, the result is $\infty$, even if the other part is
    /// NaN; otherwise, if either part is NaN, so is the result. The result is never negative, and a
    /// zero result is always positive.
    ///
    /// Overflow and underflow are handled as in
    /// [`Float::square_prec_round`](crate::Float::square_prec_round).
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexFloat::abs_squared_prec`]
    /// instead. If you know that your target precision is the maximum precision of the parts of the
    /// input, consider using [`ComplexFloat::abs_squared_round`] instead. If both of these things
    /// are true, consider using
    /// [`abs_squared`](malachite_base::num::arithmetic::traits::AbsSquared::abs_squared) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the squared absolute value cannot be
    /// represented exactly with `prec` bits.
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
    /// let (y, o) = x.clone().abs_squared_prec_round(5, Floor);
    /// assert_eq!(y.to_string(), "7.50");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().abs_squared_prec_round(5, Ceiling);
    /// assert_eq!(y.to_string(), "7.75");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.clone().abs_squared_prec_round(5, Nearest);
    /// assert_eq!(y.to_string(), "7.50");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().abs_squared_prec_round(20, Floor);
    /// assert_eq!(y.to_string(), "7.5001602");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().abs_squared_prec_round(20, Ceiling);
    /// assert_eq!(y.to_string(), "7.5001678");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_squared_prec_round(20, Nearest);
    /// assert_eq!(y.to_string(), "7.5001678");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn abs_squared_prec_round(self, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
        abs_squared_helper(&self, prec, rm)
    }

    /// Computes the squared absolute value of a [`ComplexFloat`], rounding the result to the
    /// specified precision and with the specified rounding mode. The [`ComplexFloat`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded result is less
    /// than, equal to, or greater than the exact squared absolute value. Although `NaN`s are not
    /// comparable to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = |x|^2+\varepsilon.
    /// $$
    /// - If $|x|^2$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|^2$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |x|^2\rfloor-p+1}$.
    /// - If $|x|^2$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |x|^2\rfloor-p}$.
    ///
    /// If $x=a+bi$, the squared absolute value is $a^2+b^2$. It is computed exactly and rounded
    /// once. If either part of $x$ is infinite, the result is $\infty$, even if the other part is
    /// NaN; otherwise, if either part is NaN, so is the result. The result is never negative, and a
    /// zero result is always positive.
    ///
    /// Overflow and underflow are handled as in
    /// [`Float::square_prec_round`](crate::Float::square_prec_round).
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexFloat::abs_squared_prec`]
    /// instead. If you know that your target precision is the maximum precision of the parts of the
    /// input, consider using [`ComplexFloat::abs_squared_round`] instead. If both of these things
    /// are true, consider using
    /// [`abs_squared`](malachite_base::num::arithmetic::traits::AbsSquared::abs_squared) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec` and the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the squared absolute value cannot be
    /// represented exactly with `prec` bits.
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
    /// let (y, o) = x.abs_squared_prec_round_ref(5, Floor);
    /// assert_eq!(y.to_string(), "7.50");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.abs_squared_prec_round_ref(5, Ceiling);
    /// assert_eq!(y.to_string(), "7.75");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_squared_prec_round_ref(5, Nearest);
    /// assert_eq!(y.to_string(), "7.50");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.abs_squared_prec_round_ref(20, Floor);
    /// assert_eq!(y.to_string(), "7.5001602");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.abs_squared_prec_round_ref(20, Ceiling);
    /// assert_eq!(y.to_string(), "7.5001678");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_squared_prec_round_ref(20, Nearest);
    /// assert_eq!(y.to_string(), "7.5001678");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn abs_squared_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
        abs_squared_helper(self, prec, rm)
    }

    /// Computes the squared absolute value of a [`ComplexFloat`], rounding the result to the
    /// nearest value of the specified precision. The [`ComplexFloat`] is taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded result is less than, equal to,
    /// or greater than the exact squared absolute value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,p) = |x|^2+\varepsilon.
    /// $$
    /// - If $|x|^2$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|^2$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x|^2\rfloor-p}$.
    ///
    /// If $x=a+bi$, the squared absolute value is $a^2+b^2$. It is computed exactly and rounded
    /// once. If either part of $x$ is infinite, the result is $\infty$, even if the other part is
    /// NaN; otherwise, if either part is NaN, so is the result. The result is never negative, and a
    /// zero result is always positive.
    ///
    /// Overflow and underflow are handled as in
    /// [`Float::square_prec_round`](crate::Float::square_prec_round).
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::abs_squared_prec_round`] instead. If you know that your target precision is
    /// the maximum precision of the parts of the input, consider using
    /// [`abs_squared`](malachite_base::num::arithmetic::traits::AbsSquared::abs_squared) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// let (y, o) = x.clone().abs_squared_prec(5);
    /// assert_eq!(y.to_string(), "7.50");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.abs_squared_prec(20);
    /// assert_eq!(y.to_string(), "7.5001678");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn abs_squared_prec(self, prec: u64) -> (Float, Ordering) {
        abs_squared_helper(&self, prec, Nearest)
    }

    /// Computes the squared absolute value of a [`ComplexFloat`], rounding the result to the
    /// nearest value of the specified precision. The [`ComplexFloat`] is taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded result is less than, equal to,
    /// or greater than the exact squared absolute value. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,p) = |x|^2+\varepsilon.
    /// $$
    /// - If $|x|^2$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|^2$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x|^2\rfloor-p}$.
    ///
    /// If $x=a+bi$, the squared absolute value is $a^2+b^2$. It is computed exactly and rounded
    /// once. If either part of $x$ is infinite, the result is $\infty$, even if the other part is
    /// NaN; otherwise, if either part is NaN, so is the result. The result is never negative, and a
    /// zero result is always positive.
    ///
    /// Overflow and underflow are handled as in
    /// [`Float::square_prec_round`](crate::Float::square_prec_round).
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::abs_squared_prec_round`] instead. If you know that your target precision is
    /// the maximum precision of the parts of the input, consider using
    /// [`abs_squared`](malachite_base::num::arithmetic::traits::AbsSquared::abs_squared) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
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
    /// let (y, o) = x.abs_squared_prec_ref(5);
    /// assert_eq!(y.to_string(), "7.50");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.abs_squared_prec_ref(20);
    /// assert_eq!(y.to_string(), "7.5001678");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn abs_squared_prec_ref(&self, prec: u64) -> (Float, Ordering) {
        abs_squared_helper(self, prec, Nearest)
    }

    /// Computes the squared absolute value of a [`ComplexFloat`], rounding the result with the
    /// specified rounding mode. The [`ComplexFloat`] is taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded result is less than, equal to, or greater than the
    /// exact squared absolute value. Although `NaN`s are not comparable to any [`Float`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the result is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = |x|^2+\varepsilon.
    /// $$
    /// - If $|x|^2$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|^2$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |x|^2\rfloor-p+1}$, where $p$ is the maximum precision of the parts of
    ///   the input.
    /// - If $|x|^2$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |x|^2\rfloor-p}$, where $p$ is the maximum precision of the parts of the
    ///   input.
    ///
    /// If $x=a+bi$, the squared absolute value is $a^2+b^2$. It is computed exactly and rounded
    /// once. If either part of $x$ is infinite, the result is $\infty$, even if the other part is
    /// NaN; otherwise, if either part is NaN, so is the result. The result is never negative, and a
    /// zero result is always positive.
    ///
    /// Overflow and underflow are handled as in
    /// [`Float::square_prec_round`](crate::Float::square_prec_round).
    ///
    /// If you want to specify an output precision, consider using
    /// [`ComplexFloat::abs_squared_prec_round`] instead. If you know you'll be using the `Nearest`
    /// rounding mode, consider using
    /// [`abs_squared`](malachite_base::num::arithmetic::traits::AbsSquared::abs_squared) instead.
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
    /// Panics if `rm` is `Exact` but the squared absolute value cannot be represented exactly with
    /// the maximum precision of the parts of the input.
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
    /// let (y, o) = x.clone().abs_squared_round(Floor);
    /// assert_eq!(y.to_string(), "7.500167072");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().abs_squared_round(Ceiling);
    /// assert_eq!(y.to_string(), "7.500167131");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_squared_round(Nearest);
    /// assert_eq!(y.to_string(), "7.500167072");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn abs_squared_round(self, rm: RoundingMode) -> (Float, Ordering) {
        abs_squared_helper(&self, square_prec_of(&self), rm)
    }

    /// Computes the squared absolute value of a [`ComplexFloat`], rounding the result with the
    /// specified rounding mode. The [`ComplexFloat`] is taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded result is less than, equal to, or greater than the
    /// exact squared absolute value. Although `NaN`s are not comparable to any [`Float`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the result is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = |x|^2+\varepsilon.
    /// $$
    /// - If $|x|^2$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|^2$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |x|^2\rfloor-p+1}$, where $p$ is the maximum precision of the parts of
    ///   the input.
    /// - If $|x|^2$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |x|^2\rfloor-p}$, where $p$ is the maximum precision of the parts of the
    ///   input.
    ///
    /// If $x=a+bi$, the squared absolute value is $a^2+b^2$. It is computed exactly and rounded
    /// once. If either part of $x$ is infinite, the result is $\infty$, even if the other part is
    /// NaN; otherwise, if either part is NaN, so is the result. The result is never negative, and a
    /// zero result is always positive.
    ///
    /// Overflow and underflow are handled as in
    /// [`Float::square_prec_round`](crate::Float::square_prec_round).
    ///
    /// If you want to specify an output precision, consider using
    /// [`ComplexFloat::abs_squared_prec_round`] instead. If you know you'll be using the `Nearest`
    /// rounding mode, consider using
    /// [`abs_squared`](malachite_base::num::arithmetic::traits::AbsSquared::abs_squared) instead.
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
    /// Panics if `rm` is `Exact` but the squared absolute value cannot be represented exactly with
    /// the maximum precision of the parts of the input.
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
    /// let (y, o) = x.abs_squared_round_ref(Floor);
    /// assert_eq!(y.to_string(), "7.500167072");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.abs_squared_round_ref(Ceiling);
    /// assert_eq!(y.to_string(), "7.500167131");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_squared_round_ref(Nearest);
    /// assert_eq!(y.to_string(), "7.500167072");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn abs_squared_round_ref(&self, rm: RoundingMode) -> (Float, Ordering) {
        abs_squared_helper(self, square_prec_of(self), rm)
    }
}

impl AbsSquared for ComplexFloat {
    type Output = Float;

    /// Computes the squared absolute value of a [`ComplexFloat`], taking it by value. The result is
    /// a [`Float`]. The precision of the result is the maximum precision of the parts of the input,
    /// and it is rounded to the nearest value of that precision.
    ///
    /// $$
    /// f(x) = |x|^2+\varepsilon.
    /// $$
    /// - If $|x|^2$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|^2$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x|^2\rfloor-p}$, where $p$ is the maximum precision of the parts of the input.
    ///
    /// If $x=a+bi$, the squared absolute value is $a^2+b^2$. It is computed exactly and rounded
    /// once. If either part of $x$ is infinite, the result is $\infty$, even if the other part is
    /// NaN; otherwise, if either part is NaN, so is the result. The result is never negative, and a
    /// zero result is always positive.
    ///
    /// Overflow and underflow are handled as in
    /// [`Float::square_prec_round`](crate::Float::square_prec_round).
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::abs_squared_round`] instead. If you want to specify the output precision,
    /// consider using [`ComplexFloat::abs_squared_prec`]. If you want both of these things,
    /// consider using [`ComplexFloat::abs_squared_prec_round`].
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
    /// use malachite_base::num::arithmetic::traits::AbsSquared;
    /// use malachite_float::ComplexFloat;
    ///
    /// let x = ComplexFloat::from_str("1.0+1.0i").unwrap();
    /// assert_eq!(x.abs_squared().to_string(), "2.0");
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.abs_squared().to_string(), "7.500167072");
    ///
    /// let x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    /// assert_eq!(x.abs_squared().to_string(), "Infinity");
    /// ```
    #[inline]
    fn abs_squared(self) -> Float {
        self.abs_squared_round(Nearest).0
    }
}

impl AbsSquared for &ComplexFloat {
    type Output = Float;

    /// Computes the squared absolute value of a [`ComplexFloat`], taking it by reference. The
    /// result is a [`Float`]. The precision of the result is the maximum precision of the parts of
    /// the input, and it is rounded to the nearest value of that precision.
    ///
    /// $$
    /// f(x) = |x|^2+\varepsilon.
    /// $$
    /// - If $|x|^2$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|^2$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x|^2\rfloor-p}$, where $p$ is the maximum precision of the parts of the input.
    ///
    /// If $x=a+bi$, the squared absolute value is $a^2+b^2$. It is computed exactly and rounded
    /// once. If either part of $x$ is infinite, the result is $\infty$, even if the other part is
    /// NaN; otherwise, if either part is NaN, so is the result. The result is never negative, and a
    /// zero result is always positive.
    ///
    /// Overflow and underflow are handled as in
    /// [`Float::square_prec_round`](crate::Float::square_prec_round).
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::abs_squared_round`] instead. If you want to specify the output precision,
    /// consider using [`ComplexFloat::abs_squared_prec`]. If you want both of these things,
    /// consider using [`ComplexFloat::abs_squared_prec_round`].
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
    /// use malachite_base::num::arithmetic::traits::AbsSquared;
    /// use malachite_float::ComplexFloat;
    ///
    /// let x = ComplexFloat::from_str("1.0+1.0i").unwrap();
    /// assert_eq!((&x).abs_squared().to_string(), "2.0");
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!((&x).abs_squared().to_string(), "7.500167072");
    ///
    /// let x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    /// assert_eq!((&x).abs_squared().to_string(), "Infinity");
    /// ```
    #[inline]
    fn abs_squared(self) -> Float {
        self.abs_squared_round_ref(Nearest).0
    }
}

impl AbsSquaredAssign for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with its squared absolute value, which becomes the real part.
    /// The imaginary part becomes positive zero. The precision of the result is the maximum
    /// precision of the parts of the input, and it is rounded to the nearest value of that
    /// precision.
    ///
    /// $$
    /// x \gets |x|^2+\varepsilon.
    /// $$
    /// - If $|x|^2$ is infinite, zero, or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $|x|^2$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |x|^2\rfloor-p}$, where $p$ is the maximum precision of the parts of the input.
    ///
    /// If $x=a+bi$, the squared absolute value is $a^2+b^2$. It is computed exactly and rounded
    /// once. If either part of $x$ is infinite, the result is $\infty$, even if the other part is
    /// NaN; otherwise, if either part is NaN, so is the result. The result is never negative, and a
    /// zero result is always positive.
    ///
    /// Overflow and underflow are handled as in
    /// [`Float::square_prec_round`](crate::Float::square_prec_round).
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::abs_squared_round`] instead. If you want to specify the output precision,
    /// consider using [`ComplexFloat::abs_squared_prec`]. If you want both of these things,
    /// consider using [`ComplexFloat::abs_squared_prec_round`].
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
    /// use malachite_base::num::arithmetic::traits::AbsSquaredAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("1.0+1.0i").unwrap();
    /// x.abs_squared_assign();
    /// assert_eq!(x.to_string(), "2.0");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.abs_squared_assign();
    /// assert_eq!(x.to_string(), "7.500167072");
    ///
    /// let mut x = ComplexFloat::from_str("Infinity+NaN*i").unwrap();
    /// x.abs_squared_assign();
    /// assert_eq!(x.to_string(), "Infinity");
    /// ```
    fn abs_squared_assign(&mut self) {
        *self = Self {
            real: (&*self).abs_squared(),
            imaginary: Float::ZERO,
        };
    }
}
