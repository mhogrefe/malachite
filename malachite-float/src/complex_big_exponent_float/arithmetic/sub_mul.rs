// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::arithmetic::sum::sum_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::{SubMul, SubMulAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn sub_mul_helper(
    x: &ComplexBigExponentFloat,
    y: &ComplexBigExponentFloat,
    z: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    // (e + fi) - (a + bi)(c + di) = (e - ac + bd) + (f - ad - bc)i
    let (a, b) = (&y.real, &y.imaginary);
    let (c, d) = (&z.real, &z.imaginary);
    let (real, o_re) = sum_helper([&x.real, &-(a * c), &(b * d)].into_iter(), prec_re, rm_re);
    let (imaginary, o_im) = sum_helper(
        [&x.imaginary, &-(a * d), &-(b * c)].into_iter(),
        prec_im,
        rm_im,
    );
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

fn sub_mul_exact(
    x: &ComplexBigExponentFloat,
    y: &ComplexBigExponentFloat,
    z: &ComplexBigExponentFloat,
) -> ComplexBigExponentFloat {
    let (a, b) = (&y.real, &y.imaginary);
    let (c, d) = (&z.real, &z.imaginary);
    ComplexBigExponentFloat {
        real: &x.real - a * c + b * d,
        imaginary: &x.imaginary - a * d - b * c,
    }
}

impl ComplexBigExponentFloat {
    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. All three are
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.clone()
    ///         .sub_mul_prec_round(y.clone(), z.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "4.0+1.6578159i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_round(y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_round(
        self,
        y: Self,
        z: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(&self, &y, &z, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `self` and `y` are
    /// taken by value and `z` by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.clone()
    ///         .sub_mul_prec_round_val_val_ref(y.clone(), &z, 5, 20, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "4.0+1.6578159i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_round_val_val_ref(y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_round_val_val_ref(
        self,
        y: Self,
        z: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(&self, &y, z, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `self` and `z` are
    /// taken by value and `y` by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.clone()
    ///         .sub_mul_prec_round_val_ref_val(&y, z.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "4.0+1.6578159i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_round_val_ref_val(&y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_round_val_ref_val(
        self,
        y: &Self,
        z: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(&self, y, &z, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `self` is taken by
    /// value and `y` and `z` by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) = x
    ///     .clone()
    ///     .sub_mul_prec_round_val_ref_ref(&y, &z, 5, 20, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "4.0+1.6578159i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_round_val_ref_ref(&y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_round_val_ref_ref(
        self,
        y: &Self,
        z: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(&self, y, z, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `y` and `z` are
    /// taken by value and `self` by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.sub_mul_prec_round_ref_val_val(y.clone(), z.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "4.0+1.6578159i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_round_ref_val_val(y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_round_ref_val_val(
        &self,
        y: Self,
        z: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(self, &y, &z, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `y` is taken by
    /// value and `self` and `z` by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.sub_mul_prec_round_ref_val_ref(y.clone(), &z, 5, 20, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "4.0+1.6578159i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_round_ref_val_ref(y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_round_ref_val_ref(
        &self,
        y: Self,
        z: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(self, &y, z, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `z` is taken by
    /// value and `self` and `y` by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.sub_mul_prec_round_ref_ref_val(&y, z.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "4.0+1.6578159i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_round_ref_ref_val(&y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_round_ref_ref_val(
        &self,
        y: &Self,
        z: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(self, y, &z, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. All three are
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i,m_r,m_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_round_ref_ref_ref(&y, &z, 5, 20, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "4.0+1.6578159i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_round_ref_ref_ref(&y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn sub_mul_prec_round_ref_ref_ref(
        &self,
        y: &Self,
        z: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(self, y, z, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Subtracts the product of two [`ComplexBigExponentFloat`]s from a [`ComplexBigExponentFloat`]
    /// in place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. Both `y` and `z` are taken by value.
    /// Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_round_assign(y.clone(), z.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "4.0+1.6578159i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_round_assign(y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn sub_mul_prec_round_assign(
        &mut self,
        y: Self,
        z: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sub_mul_helper(self, &y, &z, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Subtracts the product of two [`ComplexBigExponentFloat`]s from a [`ComplexBigExponentFloat`]
    /// in place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. `y` is taken by value and `z` by
    /// reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.sub_mul_prec_round_assign_val_ref(y.clone(), &z, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "4.0+1.6578159i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_round_assign_val_ref(y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn sub_mul_prec_round_assign_val_ref(
        &mut self,
        y: Self,
        z: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sub_mul_helper(self, &y, z, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Subtracts the product of two [`ComplexBigExponentFloat`]s from a [`ComplexBigExponentFloat`]
    /// in place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. `z` is taken by value and `y` by
    /// reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.sub_mul_prec_round_assign_ref_val(&y, z.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "4.0+1.6578159i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_round_assign_ref_val(&y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn sub_mul_prec_round_assign_ref_val(
        &mut self,
        y: &Self,
        z: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sub_mul_helper(self, y, &z, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Subtracts the product of two [`ComplexBigExponentFloat`]s from a [`ComplexBigExponentFloat`]
    /// in place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. Both `y` and `z` are taken by
    /// reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r+1}$.
    /// - If $\Re(x-yz)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x-yz)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_round_assign_ref_ref(&y, &z, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "4.0+1.6578159i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_round_assign_ref_ref(&y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn sub_mul_prec_round_assign_ref_ref(
        &mut self,
        y: &Self,
        z: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sub_mul_helper(self, y, z, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. All three
    /// are taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$ and $p_i$ in place of $\Re(x-yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) = x.clone().sub_mul_prec(y.clone(), z.clone(), 5, 20);
    /// assert_eq!(w.to_string(), "4.25+1.6578159i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec(y, z, 20, 5);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec(
        self,
        y: Self,
        z: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(&self, &y, &z, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `self` and
    /// `y` are taken by value and `z` by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$ and $p_i$ in place of $\Re(x-yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) = x.clone().sub_mul_prec_val_val_ref(y.clone(), &z, 5, 20);
    /// assert_eq!(w.to_string(), "4.25+1.6578159i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_val_val_ref(y, &z, 20, 5);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_val_val_ref(
        self,
        y: Self,
        z: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(&self, &y, z, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `self` and
    /// `z` are taken by value and `y` by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$ and $p_i$ in place of $\Re(x-yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) = x.clone().sub_mul_prec_val_ref_val(&y, z.clone(), 5, 20);
    /// assert_eq!(w.to_string(), "4.25+1.6578159i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_val_ref_val(&y, z, 20, 5);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_val_ref_val(
        self,
        y: &Self,
        z: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(&self, y, &z, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `self` is
    /// taken by value and `y` and `z` by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$ and $p_i$ in place of $\Re(x-yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) = x.clone().sub_mul_prec_val_ref_ref(&y, &z, 5, 20);
    /// assert_eq!(w.to_string(), "4.25+1.6578159i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_val_ref_ref(&y, &z, 20, 5);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_val_ref_ref(
        self,
        y: &Self,
        z: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(&self, y, z, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `y` and `z`
    /// are taken by value and `self` by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$ and $p_i$ in place of $\Re(x-yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_ref_val_val(y.clone(), z.clone(), 5, 20);
    /// assert_eq!(w.to_string(), "4.25+1.6578159i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_ref_val_val(y, z, 20, 5);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_ref_val_val(
        &self,
        y: Self,
        z: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(self, &y, &z, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `y` is
    /// taken by value and `self` and `z` by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded result are less than, equal
    /// to, or greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$ and $p_i$ in place of $\Re(x-yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_ref_val_ref(y.clone(), &z, 5, 20);
    /// assert_eq!(w.to_string(), "4.25+1.6578159i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_ref_val_ref(y, &z, 20, 5);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_ref_val_ref(
        &self,
        y: Self,
        z: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(self, &y, z, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `z` is
    /// taken by value and `self` and `y` by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded result are less than, equal
    /// to, or greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$ and $p_i$ in place of $\Re(x-yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_ref_ref_val(&y, z.clone(), 5, 20);
    /// assert_eq!(w.to_string(), "4.25+1.6578159i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_ref_ref_val(&y, z, 20, 5);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn sub_mul_prec_ref_ref_val(
        &self,
        y: &Self,
        z: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(self, y, &z, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s, rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. All three
    /// are taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,p_r,p_i) = x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$ and $p_i$ in place of $\Re(x-yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_ref_ref_ref(&y, &z, 5, 20);
    /// assert_eq!(w.to_string(), "4.25+1.6578159i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.sub_mul_prec_ref_ref_ref(&y, &z, 20, 5);
    /// assert_eq!(w.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn sub_mul_prec_ref_ref_ref(
        &self,
        y: &Self,
        z: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        sub_mul_helper(self, y, z, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Subtracts the product of two [`ComplexBigExponentFloat`]s from a [`ComplexBigExponentFloat`]
    /// in place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. Both `y` and `z` are taken by
    /// value. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$ and $p_i$ in place of $\Re(x-yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_assign(y.clone(), z.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "4.25+1.6578159i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_assign(y, z, 20, 5);
    /// assert_eq!(x.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn sub_mul_prec_assign(
        &mut self,
        y: Self,
        z: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sub_mul_helper(self, &y, &z, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Subtracts the product of two [`ComplexBigExponentFloat`]s from a [`ComplexBigExponentFloat`]
    /// in place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. `y` is taken by value and `z`
    /// by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$ and $p_i$ in place of $\Re(x-yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_assign_val_ref(y.clone(), &z, 5, 20);
    /// assert_eq!(x.to_string(), "4.25+1.6578159i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_assign_val_ref(y, &z, 20, 5);
    /// assert_eq!(x.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn sub_mul_prec_assign_val_ref(
        &mut self,
        y: Self,
        z: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sub_mul_helper(self, &y, z, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Subtracts the product of two [`ComplexBigExponentFloat`]s from a [`ComplexBigExponentFloat`]
    /// in place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. `z` is taken by value and `y`
    /// by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$ and $p_i$ in place of $\Re(x-yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_assign_ref_val(&y, z.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "4.25+1.6578159i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_assign_ref_val(&y, z, 20, 5);
    /// assert_eq!(x.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn sub_mul_prec_assign_ref_val(
        &mut self,
        y: &Self,
        z: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sub_mul_helper(self, y, &z, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Subtracts the product of two [`ComplexBigExponentFloat`]s from a [`ComplexBigExponentFloat`]
    /// in place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. Both `y` and `z` are taken by
    /// reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x-yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x-yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x-yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x-yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x-yz)$ and $p_i$ in place of $\Re(x-yz)$ and
    ///   $p_r$.
    ///
    /// Each part is rounded only once: this is a fused multiply-subtract. If $x=e+fi$, $y=a+bi$,
    /// and $z=c+di$, the real part is $e-ac+bd$ and the imaginary part is $f-ad-bc$. For each part,
    /// special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sub_mul_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of `prec_re`,
    /// `prec_im`, and the numbers of significant bits of the parts of `self`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_assign_ref_ref(&y, &z, 5, 20);
    /// assert_eq!(x.to_string(), "4.25+1.6578159i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sub_mul_prec_assign_ref_ref(&y, &z, 20, 5);
    /// assert_eq!(x.to_string(), "4.1923752+1.69i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn sub_mul_prec_assign_ref_ref(
        &mut self,
        y: &Self,
        z: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sub_mul_helper(self, y, z, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }
}

impl SubMul<Self, Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s. All three are taken by value. The result is exact.
    ///
    /// $$
    /// f(x,y,z) = x-yz.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sub_mul_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of its terms.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of the number of
    /// significant bits of the parts of the result and of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// assert_eq!(
    ///     x.sub_mul(y, z).to_string(),
    ///     "4.1923753757374342+1.657815232714466i"
    /// );
    /// ```
    #[inline]
    fn sub_mul(self, y: Self, z: Self) -> Self {
        sub_mul_exact(&self, &y, &z)
    }
}

impl SubMul<Self, &Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s. `self` and `y` are taken by value and `z` by reference. The
    /// result is exact.
    ///
    /// $$
    /// f(x,y,z) = x-yz.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sub_mul_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of its terms.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of the number of
    /// significant bits of the parts of the result and of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// assert_eq!(
    ///     x.sub_mul(y, &z).to_string(),
    ///     "4.1923753757374342+1.657815232714466i"
    /// );
    /// ```
    #[inline]
    fn sub_mul(self, y: Self, z: &Self) -> Self {
        sub_mul_exact(&self, &y, z)
    }
}

impl SubMul<&Self, Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s. `self` and `z` are taken by value and `y` by reference. The
    /// result is exact.
    ///
    /// $$
    /// f(x,y,z) = x-yz.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sub_mul_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of its terms.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of the number of
    /// significant bits of the parts of the result and of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// assert_eq!(
    ///     x.sub_mul(&y, z).to_string(),
    ///     "4.1923753757374342+1.657815232714466i"
    /// );
    /// ```
    #[inline]
    fn sub_mul(self, y: &Self, z: Self) -> Self {
        sub_mul_exact(&self, y, &z)
    }
}

impl SubMul<&Self, &Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s. `self` is taken by value and `y` and `z` by reference. The
    /// result is exact.
    ///
    /// $$
    /// f(x,y,z) = x-yz.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sub_mul_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of its terms.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of the number of
    /// significant bits of the parts of the result and of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// assert_eq!(
    ///     x.sub_mul(&y, &z).to_string(),
    ///     "4.1923753757374342+1.657815232714466i"
    /// );
    /// ```
    #[inline]
    fn sub_mul(self, y: &Self, z: &Self) -> Self {
        sub_mul_exact(&self, y, z)
    }
}

impl SubMul<ComplexBigExponentFloat, ComplexBigExponentFloat> for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s. `y` and `z` are taken by value and `self` by reference. The
    /// result is exact.
    ///
    /// $$
    /// f(x,y,z) = x-yz.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sub_mul_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of its terms.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of the number of
    /// significant bits of the parts of the result and of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// assert_eq!(
    ///     (&x).sub_mul(y, z).to_string(),
    ///     "4.1923753757374342+1.657815232714466i"
    /// );
    /// ```
    #[inline]
    fn sub_mul(
        self,
        y: ComplexBigExponentFloat,
        z: ComplexBigExponentFloat,
    ) -> ComplexBigExponentFloat {
        sub_mul_exact(self, &y, &z)
    }
}

impl SubMul<ComplexBigExponentFloat, &ComplexBigExponentFloat> for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s. `y` is taken by value and `self` and `z` by reference. The
    /// result is exact.
    ///
    /// $$
    /// f(x,y,z) = x-yz.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sub_mul_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of its terms.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of the number of
    /// significant bits of the parts of the result and of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// assert_eq!(
    ///     (&x).sub_mul(y, &z).to_string(),
    ///     "4.1923753757374342+1.657815232714466i"
    /// );
    /// ```
    #[inline]
    fn sub_mul(
        self,
        y: ComplexBigExponentFloat,
        z: &ComplexBigExponentFloat,
    ) -> ComplexBigExponentFloat {
        sub_mul_exact(self, &y, z)
    }
}

impl SubMul<&ComplexBigExponentFloat, ComplexBigExponentFloat> for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s. `z` is taken by value and `self` and `y` by reference. The
    /// result is exact.
    ///
    /// $$
    /// f(x,y,z) = x-yz.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sub_mul_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of its terms.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of the number of
    /// significant bits of the parts of the result and of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// assert_eq!(
    ///     (&x).sub_mul(&y, z).to_string(),
    ///     "4.1923753757374342+1.657815232714466i"
    /// );
    /// ```
    #[inline]
    fn sub_mul(
        self,
        y: &ComplexBigExponentFloat,
        z: ComplexBigExponentFloat,
    ) -> ComplexBigExponentFloat {
        sub_mul_exact(self, y, &z)
    }
}

impl SubMul<&ComplexBigExponentFloat, &ComplexBigExponentFloat> for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Computes the difference between a [`ComplexBigExponentFloat`] and the product of two other
    /// [`ComplexBigExponentFloat`]s. All three are taken by reference. The result is exact.
    ///
    /// $$
    /// f(x,y,z) = x-yz.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sub_mul_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of its terms.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of the number of
    /// significant bits of the parts of the result and of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// assert_eq!(
    ///     (&x).sub_mul(&y, &z).to_string(),
    ///     "4.1923753757374342+1.657815232714466i"
    /// );
    /// ```
    #[inline]
    fn sub_mul(
        self,
        y: &ComplexBigExponentFloat,
        z: &ComplexBigExponentFloat,
    ) -> ComplexBigExponentFloat {
        sub_mul_exact(self, y, z)
    }
}

impl SubMulAssign<Self, Self> for ComplexBigExponentFloat {
    /// Subtracts the product of two [`ComplexBigExponentFloat`]s from a [`ComplexBigExponentFloat`]
    /// in place. Both `y` and `z` are taken by value. The result is exact.
    ///
    /// $$
    /// x \gets x-yz.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sub_mul_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of its terms.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of the number of
    /// significant bits of the parts of the result and of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SubMulAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// x.sub_mul_assign(y, z);
    /// assert_eq!(x.to_string(), "4.1923753757374342+1.657815232714466i");
    /// ```
    #[inline]
    fn sub_mul_assign(&mut self, y: Self, z: Self) {
        *self = sub_mul_exact(self, &y, &z);
    }
}

impl SubMulAssign<Self, &Self> for ComplexBigExponentFloat {
    /// Subtracts the product of two [`ComplexBigExponentFloat`]s from a [`ComplexBigExponentFloat`]
    /// in place. `y` is taken by value and `z` by reference. The result is exact.
    ///
    /// $$
    /// x \gets x-yz.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sub_mul_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of its terms.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of the number of
    /// significant bits of the parts of the result and of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SubMulAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// x.sub_mul_assign(y, &z);
    /// assert_eq!(x.to_string(), "4.1923753757374342+1.657815232714466i");
    /// ```
    #[inline]
    fn sub_mul_assign(&mut self, y: Self, z: &Self) {
        *self = sub_mul_exact(self, &y, z);
    }
}

impl SubMulAssign<&Self, Self> for ComplexBigExponentFloat {
    /// Subtracts the product of two [`ComplexBigExponentFloat`]s from a [`ComplexBigExponentFloat`]
    /// in place. `z` is taken by value and `y` by reference. The result is exact.
    ///
    /// $$
    /// x \gets x-yz.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sub_mul_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of its terms.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of the number of
    /// significant bits of the parts of the result and of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SubMulAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// x.sub_mul_assign(&y, z);
    /// assert_eq!(x.to_string(), "4.1923753757374342+1.657815232714466i");
    /// ```
    #[inline]
    fn sub_mul_assign(&mut self, y: &Self, z: Self) {
        *self = sub_mul_exact(self, y, &z);
    }
}

impl SubMulAssign<&Self, &Self> for ComplexBigExponentFloat {
    /// Subtracts the product of two [`ComplexBigExponentFloat`]s from a [`ComplexBigExponentFloat`]
    /// in place. Both `y` and `z` are taken by reference. The result is exact.
    ///
    /// $$
    /// x \gets x-yz.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::sub_mul_prec_round`] for the special cases.
    ///
    /// Warning: the exact result may need a number of bits proportional to the difference between
    /// the exponents of its terms.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `y` and `z`, and $m$ is the maximum of the number of
    /// significant bits of the parts of the result and of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::SubMulAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// x.sub_mul_assign(&y, &z);
    /// assert_eq!(x.to_string(), "4.1923753757374342+1.657815232714466i");
    /// ```
    #[inline]
    fn sub_mul_assign(&mut self, y: &Self, z: &Self) {
        *self = sub_mul_exact(self, y, z);
    }
}
