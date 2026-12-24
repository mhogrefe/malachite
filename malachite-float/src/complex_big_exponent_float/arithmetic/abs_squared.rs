// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::BigExponentFloat;
use crate::big_exponent_float::arithmetic::add::add_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::mul::PartRounding;
use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use alloc::borrow::Cow;
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::{AbsSquared, AbsSquaredAssign, Square};
use malachite_base::num::basic::traits::{Infinity, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// See the function of the same name for `ComplexFloat`s.
fn abs_squared_helper(
    x: &ComplexBigExponentFloat,
    rounding: PartRounding,
) -> (BigExponentFloat, Ordering) {
    if let Some((prec, _)) = rounding {
        assert_ne!(prec, 0);
    }
    let (a, b) = (&x.real, &x.imaginary);
    if abs_is_infinite(a, b) {
        (BigExponentFloat::INFINITY, Equal)
    } else {
        add_helper(
            Cow::Owned(a.square()),
            Cow::Owned(b.square()),
            false,
            rounding,
        )
    }
}

impl ComplexBigExponentFloat {
    /// Computes the squared absolute value of a [`ComplexBigExponentFloat`], rounding the result to
    /// the specified precision and with the specified rounding mode. The
    /// [`ComplexBigExponentFloat`] is taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded result is less than, equal to, or greater than the exact squared
    /// absolute value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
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
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::abs_squared_prec`] instead. If you want the exact squared
    /// absolute value, consider using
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    /// assert_eq!(y.to_string(), "7.500168");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_squared_prec_round(20, Nearest);
    /// assert_eq!(y.to_string(), "7.500168");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn abs_squared_prec_round(
        self,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        abs_squared_helper(&self, Some((prec, rm)))
    }

    /// Computes the squared absolute value of a [`ComplexBigExponentFloat`], rounding the result to
    /// the specified precision and with the specified rounding mode. The
    /// [`ComplexBigExponentFloat`] is taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded result is less than, equal to, or greater than the exact
    /// squared absolute value. Although `NaN`s are not comparable to any [`BigExponentFloat`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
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
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::abs_squared_prec`] instead. If you want the exact squared
    /// absolute value, consider using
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    /// assert_eq!(y.to_string(), "7.500168");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.abs_squared_prec_round_ref(20, Nearest);
    /// assert_eq!(y.to_string(), "7.500168");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn abs_squared_prec_round_ref(
        &self,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        abs_squared_helper(self, Some((prec, rm)))
    }

    /// Computes the squared absolute value of a [`ComplexBigExponentFloat`], rounding the result to
    /// the nearest value of the specified precision. The [`ComplexBigExponentFloat`] is taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded result is less than,
    /// equal to, or greater than the exact squared absolute value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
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
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::abs_squared_prec_round`] instead. If you want the exact squared
    /// absolute value, consider using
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().abs_squared_prec(5);
    /// assert_eq!(y.to_string(), "7.50");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.abs_squared_prec(20);
    /// assert_eq!(y.to_string(), "7.500168");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn abs_squared_prec(self, prec: u64) -> (BigExponentFloat, Ordering) {
        abs_squared_helper(&self, Some((prec, Nearest)))
    }

    /// Computes the squared absolute value of a [`ComplexBigExponentFloat`], rounding the result to
    /// the nearest value of the specified precision. The [`ComplexBigExponentFloat`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded result is less
    /// than, equal to, or greater than the exact squared absolute value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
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
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::abs_squared_prec_round`] instead. If you want the exact squared
    /// absolute value, consider using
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.abs_squared_prec_ref(5);
    /// assert_eq!(y.to_string(), "7.50");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.abs_squared_prec_ref(20);
    /// assert_eq!(y.to_string(), "7.500168");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn abs_squared_prec_ref(&self, prec: u64) -> (BigExponentFloat, Ordering) {
        abs_squared_helper(self, Some((prec, Nearest)))
    }
}

impl AbsSquared for ComplexBigExponentFloat {
    type Output = BigExponentFloat;

    /// Computes the squared absolute value of a [`ComplexBigExponentFloat`], taking it by value.
    /// The result is a [`BigExponentFloat`]. The result is exact.
    ///
    /// $$
    /// f(x) = |x|^2.
    /// $$
    ///
    /// If $x=a+bi$, the squared absolute value is $a^2+b^2$. If either part of $x$ is infinite, the
    /// result is $\infty$, even if the other part is NaN; otherwise, if either part is NaN, so is
    /// the result. The result is never negative, and a zero result is always positive.
    ///
    /// The significand of the result can span the gap between the exponents of $a^2$ and $b^2$, so
    /// parts whose exponents are far apart may give a large result. To bound its size, use
    /// [`ComplexBigExponentFloat::abs_squared_prec_round`] or
    /// [`ComplexBigExponentFloat::abs_squared_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, plus the difference between the exponents of $a^2$
    /// and $b^2$.
    ///
    /// # Panics
    /// Panics if the exponents of $a^2$ and $b^2$ differ by $2^{64}$ or more.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AbsSquared;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("20.0+21.0i").unwrap();
    /// assert_eq!(x.abs_squared().to_string(), "841.00");
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.abs_squared().to_string(), "7.50016708199520310");
    ///
    /// let x = ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap();
    /// assert_eq!(x.abs_squared().to_string(), "Infinity");
    /// ```
    #[inline]
    fn abs_squared(self) -> BigExponentFloat {
        abs_squared_helper(&self, None).0
    }
}

impl AbsSquared for &ComplexBigExponentFloat {
    type Output = BigExponentFloat;

    /// Computes the squared absolute value of a [`ComplexBigExponentFloat`], taking it by
    /// reference. The result is a [`BigExponentFloat`]. The result is exact.
    ///
    /// $$
    /// f(x) = |x|^2.
    /// $$
    ///
    /// If $x=a+bi$, the squared absolute value is $a^2+b^2$. If either part of $x$ is infinite, the
    /// result is $\infty$, even if the other part is NaN; otherwise, if either part is NaN, so is
    /// the result. The result is never negative, and a zero result is always positive.
    ///
    /// The significand of the result can span the gap between the exponents of $a^2$ and $b^2$, so
    /// parts whose exponents are far apart may give a large result. To bound its size, use
    /// [`ComplexBigExponentFloat::abs_squared_prec_round`] or
    /// [`ComplexBigExponentFloat::abs_squared_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, plus the difference between the exponents of $a^2$
    /// and $b^2$.
    ///
    /// # Panics
    /// Panics if the exponents of $a^2$ and $b^2$ differ by $2^{64}$ or more.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AbsSquared;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("20.0+21.0i").unwrap();
    /// assert_eq!((&x).abs_squared().to_string(), "841.00");
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!((&x).abs_squared().to_string(), "7.50016708199520310");
    ///
    /// let x = ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap();
    /// assert_eq!((&x).abs_squared().to_string(), "Infinity");
    /// ```
    #[inline]
    fn abs_squared(self) -> BigExponentFloat {
        abs_squared_helper(self, None).0
    }
}

impl AbsSquaredAssign for ComplexBigExponentFloat {
    /// Replaces a [`ComplexBigExponentFloat`] with its squared absolute value, which becomes the
    /// real part. The imaginary part becomes zero. The result is exact.
    ///
    /// $$
    /// x \gets |x|^2.
    /// $$
    ///
    /// If $x=a+bi$, the squared absolute value is $a^2+b^2$. If either part of $x$ is infinite, the
    /// result is $\infty$, even if the other part is NaN; otherwise, if either part is NaN, so is
    /// the result. The result is never negative, and a zero result is always positive.
    ///
    /// The significand of the result can span the gap between the exponents of $a^2$ and $b^2$, so
    /// parts whose exponents are far apart may give a large result. To bound its size, use
    /// [`ComplexBigExponentFloat::abs_squared_prec_round`] or
    /// [`ComplexBigExponentFloat::abs_squared_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, plus the difference between the exponents of $a^2$
    /// and $b^2$.
    ///
    /// # Panics
    /// Panics if the exponents of $a^2$ and $b^2$ differ by $2^{64}$ or more.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AbsSquaredAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("20.0+21.0i").unwrap();
    /// x.abs_squared_assign();
    /// assert_eq!(x.to_string(), "841.00");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.abs_squared_assign();
    /// assert_eq!(x.to_string(), "7.50016708199520310");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("Infinity+NaN*i").unwrap();
    /// x.abs_squared_assign();
    /// assert_eq!(x.to_string(), "Infinity");
    /// ```
    fn abs_squared_assign(&mut self) {
        *self = Self {
            real: (&*self).abs_squared(),
            imaginary: BigExponentFloat::ZERO,
        };
    }
}
