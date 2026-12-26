// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::sum::{finish_round_to_odd, sum_helper};
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::NegAssign;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;
use malachite_q::gaussian_rational::GaussianRational;

// The sum of `xs` and (y + z) / w, rounded once.
pub(super) fn add_sum_div<const N: usize>(
    xs: [&BigExponentFloat; N],
    y: &BigExponentFloat,
    z: &BigExponentFloat,
    w: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    // This is (xw + y + z) / w, where x is the sum of `xs`. The exact numerator could be huge, if
    // the exponents of its terms are far apart, so it is rounded to odd at `q` bits. A multiple of
    // w by a value with prec + 1 bits, which is what decides the rounding of the quotient, has at
    // most q - 1 bits. So, if the numerator is inexact at q - 1 bits, it lies strictly between two
    // adjacent values with q - 1 bits, as does the numerator rounded to odd, and the two give the
    // same result.
    let q = prec + w.significant_bits() + 2;
    let w = BigExponentFloat::from(w);
    let xs = xs.map(|x| x * &w);
    let (sum, o) = sum_helper(xs.iter().chain([y, z]), q - 1, Down);
    finish_round_to_odd(sum, o, q).div_prec_round(w, prec, rm)
}

// x + yz, or x - yz if `neg` is true.
pub(crate) fn add_mul_gaussian_rational_helper(
    x: &ComplexBigExponentFloat,
    y: &ComplexBigExponentFloat,
    z: &GaussianRational,
    neg: bool,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    // (e + fi) + (a + bi)(c + di) / w = (e + (ac - bd) / w) + (f + (ad + bc) / w)i
    let (a, b) = (&y.real, &y.imaginary);
    let mut numerator = ComplexBigExponentFloat::from(z.numerator_ref());
    if neg {
        numerator.neg_assign();
    }
    let (c, d) = (&numerator.real, &numerator.imaginary);
    let w = z.denominator_ref();
    let (real, o_re) = add_sum_div([&x.real], &(a * c), &-(b * d), w, prec_re, rm_re);
    let (imaginary, o_im) = add_sum_div([&x.imaginary], &(a * d), &(b * c), w, prec_im, rm_im);
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. All three are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.clone().add_mul_gaussian_rational_prec_round(
    ///     y.clone(),
    ///     z.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(w.to_string(), "-2.88-3.802521i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round(y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_round(
        self,
        y: Self,
        z: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(&self, &y, &z, false, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. `self` and `y` are taken by value and `z` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.clone().add_mul_gaussian_rational_prec_round_val_val_ref(
    ///     y.clone(),
    ///     &z,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(w.to_string(), "-2.88-3.802521i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_val_val_ref(y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_round_val_val_ref(
        self,
        y: Self,
        z: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(&self, &y, z, false, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. `self` and `z` are taken by value and `y` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.clone().add_mul_gaussian_rational_prec_round_val_ref_val(
    ///     &y,
    ///     z.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(w.to_string(), "-2.88-3.802521i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_val_ref_val(&y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_round_val_ref_val(
        self,
        y: &Self,
        z: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(&self, y, &z, false, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. `self` is taken by value and `y` and `z` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x
    ///     .clone()
    ///     .add_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, 5, 20, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "-2.88-3.802521i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_round_val_ref_ref(
        self,
        y: &Self,
        z: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(&self, y, z, false, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. `y` and `z` are taken by value and `self` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_ref_val_val(
    ///     y.clone(),
    ///     z.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(w.to_string(), "-2.88-3.802521i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_ref_val_val(y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_round_ref_val_val(
        &self,
        y: Self,
        z: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(self, &y, &z, false, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. `y` is taken by value and `self` and `z` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_ref_val_ref(
    ///     y.clone(),
    ///     &z,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(w.to_string(), "-2.88-3.802521i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_ref_val_ref(y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_round_ref_val_ref(
        &self,
        y: Self,
        z: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(self, &y, z, false, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. `z` is taken by value and `self` and `y` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round_ref_ref_val(
    ///     &y,
    ///     z.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(w.to_string(), "-2.88-3.802521i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_ref_ref_val(&y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_round_ref_ref_val(
        &self,
        y: &Self,
        z: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(self, y, &z, false, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. All three are taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 5, 20, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "-2.88-3.802521i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn add_mul_gaussian_rational_prec_round_ref_ref_ref(
        &self,
        y: &Self,
        z: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(self, y, z, false, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Adds the product of a [`ComplexBigExponentFloat`] and a [`GaussianRational`] to a
    /// [`ComplexBigExponentFloat`] in place, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Both `y`
    /// and `z` are taken by value. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_round_assign(
    ///     y.clone(),
    ///     z.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "-2.88-3.802521i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_assign(y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn add_mul_gaussian_rational_prec_round_assign(
        &mut self,
        y: Self,
        z: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = add_mul_gaussian_rational_helper(
            self,
            &y,
            &z,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Adds the product of a [`ComplexBigExponentFloat`] and a [`GaussianRational`] to a
    /// [`ComplexBigExponentFloat`] in place, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `y` is
    /// taken by value and `z` by reference. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_round_assign_val_ref(
    ///     y.clone(),
    ///     &z,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "-2.88-3.802521i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_assign_val_ref(y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn add_mul_gaussian_rational_prec_round_assign_val_ref(
        &mut self,
        y: Self,
        z: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = add_mul_gaussian_rational_helper(
            self,
            &y,
            z,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Adds the product of a [`ComplexBigExponentFloat`] and a [`GaussianRational`] to a
    /// [`ComplexBigExponentFloat`] in place, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `z` is
    /// taken by value and `y` by reference. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_round_assign_ref_val(
    ///     &y,
    ///     z.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "-2.88-3.802521i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_assign_ref_val(&y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn add_mul_gaussian_rational_prec_round_assign_ref_val(
        &mut self,
        y: &Self,
        z: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = add_mul_gaussian_rational_helper(
            self,
            y,
            &z,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Adds the product of a [`ComplexBigExponentFloat`] and a [`GaussianRational`] to a
    /// [`ComplexBigExponentFloat`] in place, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Both `y`
    /// and `z` are taken by reference. Two [`Ordering`]s are returned, indicating whether the real
    /// and imaginary parts of the rounded result are less than, equal to, or greater than those of
    /// the exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x+yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x+yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the result cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_assign_ref_ref(&y, &z, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.88-3.802521i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_assign_ref_ref(&y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn add_mul_gaussian_rational_prec_round_assign_ref_ref(
        &mut self,
        y: &Self,
        z: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            add_mul_gaussian_rational_helper(self, y, z, false, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. All three are taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded result are less than, equal
    /// to, or greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x
    ///     .clone()
    ///     .add_mul_gaussian_rational_prec(y.clone(), z.clone(), 5, 20);
    /// assert_eq!(w.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec(y, z, 20, 5);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec(
        self,
        y: Self,
        z: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(
            &self,
            &y,
            &z,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `self` and `y` are taken by value and `z` by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.clone()
    ///         .add_mul_gaussian_rational_prec_val_val_ref(y.clone(), &z, 5, 20);
    /// assert_eq!(w.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_val_val_ref(y, &z, 20, 5);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_val_val_ref(
        self,
        y: Self,
        z: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(
            &self,
            &y,
            z,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `self` and `z` are taken by value and `y` by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.clone()
    ///         .add_mul_gaussian_rational_prec_val_ref_val(&y, z.clone(), 5, 20);
    /// assert_eq!(w.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_val_ref_val(&y, z, 20, 5);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_val_ref_val(
        self,
        y: &Self,
        z: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(
            &self,
            y,
            &z,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `self` is taken by value and `y` and `z` by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x
    ///     .clone()
    ///     .add_mul_gaussian_rational_prec_val_ref_ref(&y, &z, 5, 20);
    /// assert_eq!(w.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_val_ref_ref(&y, &z, 20, 5);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_val_ref_ref(
        self,
        y: &Self,
        z: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(&self, y, z, false, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `y` and `z` are taken by value and `self` by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_ref_val_val(y.clone(), z.clone(), 5, 20);
    /// assert_eq!(w.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_val_val(y, z, 20, 5);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_ref_val_val(
        &self,
        y: Self,
        z: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(
            self,
            &y,
            &z,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `y` is taken by value and `self` and `z` by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_val_ref(y.clone(), &z, 5, 20);
    /// assert_eq!(w.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_val_ref(y, &z, 20, 5);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_ref_val_ref(
        &self,
        y: Self,
        z: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(self, &y, z, false, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `z` is taken by value and `self` and `y` by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_ref_val(&y, z.clone(), 5, 20);
    /// assert_eq!(w.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_ref_val(&y, z, 20, 5);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_prec_ref_ref_val(
        &self,
        y: &Self,
        z: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(self, y, &z, false, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the sum of a [`ComplexBigExponentFloat`] and the product of another
    /// [`ComplexBigExponentFloat`] and a [`GaussianRational`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. All three are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded result are less than, equal
    /// to, or greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, 5, 20);
    /// assert_eq!(w.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, 20, 5);
    /// assert_eq!(w.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn add_mul_gaussian_rational_prec_ref_ref_ref(
        &self,
        y: &Self,
        z: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        add_mul_gaussian_rational_helper(self, y, z, false, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Adds the product of a [`ComplexBigExponentFloat`] and a [`GaussianRational`] to a
    /// [`ComplexBigExponentFloat`] in place, rounding the real part of the result to the nearest
    /// value with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits.
    /// Both `y` and `z` are taken by value. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// x \gets x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign(y.clone(), z.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign(y, z, 20, 5);
    /// assert_eq!(x.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn add_mul_gaussian_rational_prec_assign(
        &mut self,
        y: Self,
        z: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = add_mul_gaussian_rational_helper(
            self,
            &y,
            &z,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Adds the product of a [`ComplexBigExponentFloat`] and a [`GaussianRational`] to a
    /// [`ComplexBigExponentFloat`] in place, rounding the real part of the result to the nearest
    /// value with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits.
    /// `y` is taken by value and `z` by reference. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_val_ref(y.clone(), &z, 5, 20);
    /// assert_eq!(x.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_val_ref(y, &z, 20, 5);
    /// assert_eq!(x.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn add_mul_gaussian_rational_prec_assign_val_ref(
        &mut self,
        y: Self,
        z: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = add_mul_gaussian_rational_helper(
            self,
            &y,
            z,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Adds the product of a [`ComplexBigExponentFloat`] and a [`GaussianRational`] to a
    /// [`ComplexBigExponentFloat`] in place, rounding the real part of the result to the nearest
    /// value with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits.
    /// `z` is taken by value and `y` by reference. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_ref_val(&y, z.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_ref_val(&y, z, 20, 5);
    /// assert_eq!(x.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn add_mul_gaussian_rational_prec_assign_ref_val(
        &mut self,
        y: &Self,
        z: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = add_mul_gaussian_rational_helper(
            self,
            y,
            &z,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Adds the product of a [`ComplexBigExponentFloat`] and a [`GaussianRational`] to a
    /// [`ComplexBigExponentFloat`] in place, rounding the real part of the result to the nearest
    /// value with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits.
    /// Both `y` and `z` are taken by reference. Two [`Ordering`]s are returned, indicating whether
    /// the real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// x \gets x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::add_mul_gaussian_rational_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, 5, 20);
    /// assert_eq!(x.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, 20, 5);
    /// assert_eq!(x.to_string(), "-2.853470-3.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn add_mul_gaussian_rational_prec_assign_ref_ref(
        &mut self,
        y: &Self,
        z: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = add_mul_gaussian_rational_helper(
            self,
            y,
            z,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }
}
