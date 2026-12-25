// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::float::arithmetic::sum::{max_prec, sum_prec_round_helper};
use crate::{ComplexFloat, Float};
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::iter::Sum;
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn sum_helper(
    xs: &[&ComplexFloat],
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let real: Vec<&Float> = xs.iter().map(|x| &x.real).collect();
    let imaginary: Vec<&Float> = xs.iter().map(|x| &x.imaginary).collect();
    let (real, o_re) = sum_prec_round_helper(&real, prec_re, rm_re);
    let (imaginary, o_im) = sum_prec_round_helper(&imaginary, prec_im, rm_im);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

// The precisions of the parts of a sum, when they aren't given.
fn max_part_precs(xs: &[&ComplexFloat]) -> (u64, u64) {
    (
        max_prec(xs.iter().map(|x| &x.real)),
        max_prec(xs.iter().map(|x| &x.imaginary)),
    )
}

impl ComplexFloat {
    /// Computes the sum of a slice of [`ComplexFloat`]s, rounding each part of the result: the real
    /// part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded sum are less than, equal to, or greater than those of the exact sum. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// each part, special cases, overflow, and underflow are handled as in
    /// [`Float::sum_prec_round`](crate::Float::sum_prec_round). In particular, the sum of no values
    /// is 0.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::sum_prec`] instead. If you want the precision of each part to be the maximum
    /// of the precisions of the corresponding parts of the inputs, consider using
    /// [`ComplexFloat::sum_round`] instead. If both of these things are true, consider summing an
    /// iterator with [`Sum`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::sum_prec_round(&xs, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.125+0.92331123i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::sum_prec_round(&xs, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.12951303+0.938i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn sum_prec_round(
        xs: &[Self],
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let xs: Vec<&Self> = xs.iter().collect();
        sum_helper(&xs, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the sum of a slice of [`ComplexFloat`]s, rounding the real part of the result to
    /// the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. Two [`Ordering`]s are also returned, indicating whether the real and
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
    /// each part, special cases, overflow, and underflow are handled as in
    /// [`Float::sum_prec_round`](crate::Float::sum_prec_round). In particular, the sum of no values
    /// is 0.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::sum_prec_round`] instead. If you want the precision of each part to be the
    /// maximum of the precisions of the corresponding parts of the inputs, consider summing an
    /// iterator with [`Sum`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::sum_prec(&xs, 5, 20);
    /// assert_eq!(z.to_string(), "0.133+0.92331123i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::sum_prec(&xs, 20, 5);
    /// assert_eq!(z.to_string(), "0.12951303+0.938i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn sum_prec(xs: &[Self], prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        let xs: Vec<&Self> = xs.iter().collect();
        sum_helper(&xs, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the sum of a slice of [`ComplexFloat`]s, rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded sum are less than, equal to, or greater
    /// than those of the exact sum. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// The precision of each part of the result is the maximum of the precisions of the
    /// corresponding parts of the inputs, or 1 if there are no inputs. See [`RoundingMode`] for a
    /// description of the possible rounding modes.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1},m_r,m_i) = \sum_{k=0}^{n-1} x_k+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once, no matter how many inputs there are. The parts are added
    /// separately, so an infinite or NaN part does not affect the other part of the result. For
    /// each part, special cases, overflow, and underflow are handled as in
    /// [`Float::sum_prec_round`](crate::Float::sum_prec_round). In particular, the sum of no values
    /// is 0.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::sum_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider summing an iterator with [`Sum`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m, p) = O(n + m (n + p))$
    ///
    /// $M(n, p) = O(n + p)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `xs.len()`, $m$ is the total number of
    /// significant bits of the parts of `xs`, and $p$ is the maximum of the precisions of the parts
    /// of `xs`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the sum cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::sum_round(&xs, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.1295129210+0.9233109057i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::sum_round(&xs, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.1295129210+0.9233109057i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    /// ```
    pub fn sum_round(
        xs: &[Self],
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let xs: Vec<&Self> = xs.iter().collect();
        sum_helper(&xs, max_part_precs(&xs), (rm_re, rm_im))
    }
}

impl Sum<Self> for ComplexFloat {
    /// Adds up all the [`ComplexFloat`]s in an iterator. The precision of each part of the result
    /// is the maximum of the precisions of the corresponding parts of the inputs, or 1 if there are
    /// no inputs, and each part is rounded only once, to the nearest value of that precision.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1}) = \sum_{k=0}^{n-1} x_k+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sum_{k=0}^{n-1} x_k)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\sum_{k=0}^{n-1} x_k)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\sum_{k=0}^{n-1} x_k)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sum_{k=0}^{n-1} x_k)$ and $p_i$ in place of
    ///   $\Re(\sum_{k=0}^{n-1} x_k)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::sum_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// # Worst-case complexity
    /// $T(n, m, p) = O(n + m (n + p))$
    ///
    /// $M(n, p) = O(n + p)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `xs.len()`, $m$ is the total number of
    /// significant bits of the parts of `xs`, and $p$ is the maximum of the precisions of the parts
    /// of `xs`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    /// assert_eq!(
    ///     xs.into_iter().sum::<ComplexFloat>().to_string(),
    ///     "0.1295129210+0.9233109057i"
    /// );
    /// ```
    fn sum<I: Iterator<Item = Self>>(xs: I) -> Self {
        let xs: Vec<Self> = xs.collect();
        let xs: Vec<&Self> = xs.iter().collect();
        sum_helper(&xs, max_part_precs(&xs), (Nearest, Nearest)).0
    }
}

impl<'a> Sum<&'a Self> for ComplexFloat {
    /// Adds up all the [`ComplexFloat`]s in an iterator of references. The precision of each part
    /// of the result is the maximum of the precisions of the corresponding parts of the inputs, or
    /// 1 if there are no inputs, and each part is rounded only once, to the nearest value of that
    /// precision.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1}) = \sum_{k=0}^{n-1} x_k+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sum_{k=0}^{n-1} x_k)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\sum_{k=0}^{n-1} x_k)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\sum_{k=0}^{n-1} x_k)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sum_{k=0}^{n-1} x_k)$ and $p_i$ in place of
    ///   $\Re(\sum_{k=0}^{n-1} x_k)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::sum_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// # Worst-case complexity
    /// $T(n, m, p) = O(n + m (n + p))$
    ///
    /// $M(n, p) = O(n + p)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `xs.len()`, $m$ is the total number of
    /// significant bits of the parts of `xs`, and $p$ is the maximum of the precisions of the parts
    /// of `xs`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    /// assert_eq!(
    ///     xs.iter().sum::<ComplexFloat>().to_string(),
    ///     "0.1295129210+0.9233109057i"
    /// );
    /// ```
    fn sum<I: Iterator<Item = &'a Self>>(xs: I) -> Self {
        let xs: Vec<&Self> = xs.collect();
        sum_helper(&xs, max_part_precs(&xs), (Nearest, Nearest)).0
    }
}
