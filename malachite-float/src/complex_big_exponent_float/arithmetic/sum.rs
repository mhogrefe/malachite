// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::arithmetic::sum::sum_helper as part_sum_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use core::cmp::Ordering;
use core::iter::Sum;
use malachite_base::num::basic::traits::Zero;
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn sum_helper(
    xs: &[ComplexBigExponentFloat],
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    let (real, o_re) = part_sum_helper(xs.iter().map(|x| &x.real), prec_re, rm_re);
    let (imaginary, o_im) = part_sum_helper(xs.iter().map(|x| &x.imaginary), prec_im, rm_im);
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Computes the sum of a slice of [`ComplexBigExponentFloat`]s, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded sum are less than, equal to, or greater than those of the
    /// exact sum. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1},p_r,p_i,m_r,m_i) = \sum_{k=0}^{n-1} x_k+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sum_{k=0}^{n-1} x_k)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\sum_{k=0}^{n-1} x_k)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\sum_{k=0}^{n-1} x_k)|\rfloor-p_r+1}$.
    /// - If $\Re(\sum_{k=0}^{n-1} x_k)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\sum_{k=0}^{n-1} x_k)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sum_{k=0}^{n-1} x_k)$, $p_i$, and $m_i$ in
    ///   place of $\Re(\sum_{k=0}^{n-1} x_k)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, no matter how many inputs there are. The parts are added
    /// separately, so an infinite or NaN part does not affect the other part of the result. For
    /// each part, special cases are handled as in
    /// [`BigExponentFloat::sum_prec_round`](crate::BigExponentFloat::sum_prec_round). In
    /// particular, the sum of no values is 0.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sum_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, p) = O(n + m (n + p))$
    ///
    /// $M(n, p) = O(n + p)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `xs.len()`, $m$ is the total number of
    /// significant bits of the parts of `xs`, and $p$ is `max(prec_re, prec_im)`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the sum cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexBigExponentFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///         .collect();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::sum_prec_round(&xs, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.12+0.9233112i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::sum_prec_round(&xs, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.12951303+0.938i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn sum_prec_round(
        xs: &[Self],
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sum_helper(xs, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the sum of a slice of [`ComplexBigExponentFloat`]s, rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded sum are less than, equal to, or greater than those of the
    /// exact sum. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1},p_r,p_i) = \sum_{k=0}^{n-1} x_k+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sum_{k=0}^{n-1} x_k)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\sum_{k=0}^{n-1} x_k)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\sum_{k=0}^{n-1} x_k)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sum_{k=0}^{n-1} x_k)$ and $p_i$ in place of
    ///   $\Re(\sum_{k=0}^{n-1} x_k)$ and $p_r$.
    ///
    /// Each part is rounded only once, no matter how many inputs there are. The parts are added
    /// separately, so an infinite or NaN part does not affect the other part of the result. For
    /// each part, special cases are handled as in
    /// [`BigExponentFloat::sum_prec_round`](crate::BigExponentFloat::sum_prec_round). In
    /// particular, the sum of no values is 0.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sum_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, p) = O(n + m (n + p))$
    ///
    /// $M(n, p) = O(n + p)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `xs.len()`, $m$ is the total number of
    /// significant bits of the parts of `xs`, and $p$ is `max(prec_re, prec_im)`.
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
    /// let xs: Vec<ComplexBigExponentFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///         .collect();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::sum_prec(&xs, 5, 20);
    /// assert_eq!(z.to_string(), "0.133+0.9233112i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::sum_prec(&xs, 20, 5);
    /// assert_eq!(z.to_string(), "0.12951303+0.938i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn sum_prec(xs: &[Self], prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        sum_helper(xs, (prec_re, prec_im), (Nearest, Nearest))
    }
}

impl Sum<Self> for ComplexBigExponentFloat {
    /// Adds up all the [`ComplexBigExponentFloat`]s in an iterator. The result is exact.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1}) = \sum_{k=0}^{n-1} x_k.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sum_prec_round`] for the special cases.
    ///
    /// Warning: the exact sum may need a number of bits proportional to the difference between the
    /// exponents of the inputs.
    ///
    /// # Worst-case complexity
    /// $T(n, m, d) = O(n(m + d))$
    ///
    /// $M(m, d) = O(m + d)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the number of inputs, $m$ is the maximum
    /// of the numbers of significant bits of their parts, and $d$ is the greatest difference
    /// between the exponents of nonzero real parts, or of nonzero imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let xs: Vec<ComplexBigExponentFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///         .collect();
    /// assert_eq!(
    ///     xs.into_iter().sum::<ComplexBigExponentFloat>().to_string(),
    ///     "0.129512921+0.923310906i"
    /// );
    /// ```
    #[inline]
    fn sum<I: Iterator<Item = Self>>(xs: I) -> Self {
        xs.fold(Self::ZERO, |sum, x| sum + x)
    }
}

impl<'a> Sum<&'a Self> for ComplexBigExponentFloat {
    /// Adds up all the [`ComplexBigExponentFloat`]s in an iterator of references. The result is
    /// exact.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1}) = \sum_{k=0}^{n-1} x_k.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sum_prec_round`] for the special cases.
    ///
    /// Warning: the exact sum may need a number of bits proportional to the difference between the
    /// exponents of the inputs.
    ///
    /// # Worst-case complexity
    /// $T(n, m, d) = O(n(m + d))$
    ///
    /// $M(m, d) = O(m + d)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the number of inputs, $m$ is the maximum
    /// of the numbers of significant bits of their parts, and $d$ is the greatest difference
    /// between the exponents of nonzero real parts, or of nonzero imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let xs: Vec<ComplexBigExponentFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///         .collect();
    /// assert_eq!(
    ///     xs.iter().sum::<ComplexBigExponentFloat>().to_string(),
    ///     "0.129512921+0.923310906i"
    /// );
    /// ```
    #[inline]
    fn sum<I: Iterator<Item = &'a Self>>(xs: I) -> Self {
        xs.fold(Self::ZERO, |sum, x| sum + x)
    }
}
