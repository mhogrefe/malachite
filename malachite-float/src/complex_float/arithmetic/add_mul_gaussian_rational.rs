// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::conversion::float_from_big_exponent_float::*;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::add_mul_gaussian_rational as big_exponent;
use crate::complex_float::arithmetic::add_mul::max_part_prec;
use crate::complex_float::arithmetic::mul_gaussian_rational::sign_float;
use crate::float::arithmetic::dot::dot_prec_round_helper;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::{AddMul, AddMulAssign, NegAssign};
use malachite_base::num::basic::traits::{NegativeZero, One, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_q::gaussian_rational::GaussianRational;

// Converts a part of the result, given its correctly-rounded value `x` and the `Ordering` of that
// rounding. A `BigExponentFloat` zero has no sign, so the sign of a zero is found from `terms`,
// whose products have the same signs as the terms of the exact sum.
pub(super) fn finish_part<const N: usize>(
    x: BigExponentFloat,
    o: Ordering,
    terms: [(&Float, &Float); N],
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    if x != 0u32 {
        float_from_rounded_big_exponent_float(x, o, prec, rm)
    } else if terms.iter().all(|&(x, y)| *x == 0u32 || *y == 0u32) {
        dot_prec_round_helper(&terms, prec, rm)
    } else if rm == Floor {
        (Float::NEGATIVE_ZERO, o)
    } else {
        (Float::ZERO, o)
    }
}

// x + yz, or x - yz if `neg` is true.
pub(super) fn add_mul_gaussian_rational_helper(
    x: &ComplexFloat,
    y: &ComplexFloat,
    z: &GaussianRational,
    neg: bool,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let (ComplexBigExponentFloat { real, imaginary }, o_re, o_im) =
        big_exponent::add_mul_gaussian_rational_helper(
            &ComplexBigExponentFloat::from(x),
            &ComplexBigExponentFloat::from(y),
            z,
            neg,
            precs,
            rms,
        );
    // (e + fi) + (a + bi)(c + di) = (e + ac + b(-d)) + (f + ad + bc)i
    let one = Float::ONE;
    let (a, b) = (&y.real, &y.imaginary);
    let GaussianInteger {
        real: c,
        imaginary: d,
    } = z.numerator_ref();
    let (mut c, mut d) = (sign_float(c), sign_float(d));
    if neg {
        c.neg_assign();
        d.neg_assign();
    }
    let terms = [(&x.real, &one), (a, &c), (b, &-&d)];
    let (real, o_re) = finish_part(real, o_re, terms, precs.0, rms.0);
    let terms = [(&x.imaginary, &one), (a, &d), (b, &c)];
    let (imaginary, o_im) = finish_part(imaginary, o_im, terms, precs.1, rms.1);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. All three are taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec`] instead. If you want the precision of each
    /// part to be the maximum of the precisions of all the parts of `self` and `y`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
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
    /// assert_eq!(w.to_string(), "-2.88-3.8025208i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_round(y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `self` and `y` are taken by
    /// value and `z` by reference. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded result are less than, equal to, or greater than those of
    /// the exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec`] instead. If you want the precision of each
    /// part to be the maximum of the precisions of all the parts of `self` and `y`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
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
    /// assert_eq!(w.to_string(), "-2.88-3.8025208i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_val_val_ref(y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `self` and `z` are taken by
    /// value and `y` by reference. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded result are less than, equal to, or greater than those of
    /// the exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec`] instead. If you want the precision of each
    /// part to be the maximum of the precisions of all the parts of `self` and `y`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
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
    /// assert_eq!(w.to_string(), "-2.88-3.8025208i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_val_ref_val(&y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `self` is taken by value and
    /// `y` and `z` by reference. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded result are less than, equal to, or greater than those of
    /// the exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec`] instead. If you want the precision of each
    /// part to be the maximum of the precisions of all the parts of `self` and `y`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x
    ///     .clone()
    ///     .add_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, 5, 20, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "-2.88-3.8025208i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_val_ref_ref(&y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `y` and `z` are taken by
    /// value and `self` by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec`] instead. If you want the precision of each
    /// part to be the maximum of the precisions of all the parts of `self` and `y`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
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
    /// assert_eq!(w.to_string(), "-2.88-3.8025208i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_ref_val_val(y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `y` is taken by value and
    /// `self` and `z` by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec`] instead. If you want the precision of each
    /// part to be the maximum of the precisions of all the parts of `self` and `y`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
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
    /// assert_eq!(w.to_string(), "-2.88-3.8025208i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_ref_val_ref(y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `z` is taken by value and
    /// `self` and `y` by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec`] instead. If you want the precision of each
    /// part to be the maximum of the precisions of all the parts of `self` and `y`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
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
    /// assert_eq!(w.to_string(), "-2.88-3.8025208i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_ref_ref_val(&y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. All three are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec`] instead. If you want the precision of each
    /// part to be the maximum of the precisions of all the parts of `self` and `y`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If both of these things are true,
    /// consider using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 5, 20, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "-2.88-3.8025208i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_ref_ref_ref(&y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. Both `y` and `z` are taken by value. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// result are less than, equal to, or greater than those of the exact result. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_assign`] instead. If you want the precision
    /// of each part to be the maximum of the precisions of all the parts of `self` and `y`,
    /// consider using [`ComplexFloat::add_mul_gaussian_rational_round_assign`] instead. If both of
    /// these things are true, consider using [`add_mul_assign`](AddMulAssign::add_mul_assign)
    /// instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_round_assign(
    ///     y.clone(),
    ///     z.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "-2.88-3.8025208i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_assign(y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.8534698-3.75i");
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

    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. `y` is taken by value and `z` by
    /// reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_assign`] instead. If you want the precision
    /// of each part to be the maximum of the precisions of all the parts of `self` and `y`,
    /// consider using [`ComplexFloat::add_mul_gaussian_rational_round_assign`] instead. If both of
    /// these things are true, consider using [`add_mul_assign`](AddMulAssign::add_mul_assign)
    /// instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_round_assign_val_ref(
    ///     y.clone(),
    ///     &z,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "-2.88-3.8025208i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_assign_val_ref(y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.8534698-3.75i");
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

    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. `z` is taken by value and `y` by
    /// reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_assign`] instead. If you want the precision
    /// of each part to be the maximum of the precisions of all the parts of `self` and `y`,
    /// consider using [`ComplexFloat::add_mul_gaussian_rational_round_assign`] instead. If both of
    /// these things are true, consider using [`add_mul_assign`](AddMulAssign::add_mul_assign)
    /// instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_round_assign_ref_val(
    ///     &y,
    ///     z.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "-2.88-3.8025208i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_assign_ref_val(&y, z, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.8534698-3.75i");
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

    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. Both `y` and `z` are taken by reference.
    /// Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_assign`] instead. If you want the precision
    /// of each part to be the maximum of the precisions of all the parts of `self` and `y`,
    /// consider using [`ComplexFloat::add_mul_gaussian_rational_round_assign`] instead. If both of
    /// these things are true, consider using [`add_mul_assign`](AddMulAssign::add_mul_assign)
    /// instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_assign_ref_ref(&y, &z, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.88-3.8025208i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_round_assign_ref_ref(&y, &z, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. All three
    /// are taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self` and `y`, consider
    /// using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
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
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `self` and
    /// `y` are taken by value and `z` by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self` and `y`, consider
    /// using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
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
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `self` and
    /// `z` are taken by value and `y` by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self` and `y`, consider
    /// using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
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
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `self` is
    /// taken by value and `y` and `z` by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self` and `y`, consider
    /// using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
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
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `y` and `z`
    /// are taken by value and `self` by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self` and `y`, consider
    /// using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_prec_ref_val_val(y.clone(), z.clone(), 5, 20);
    /// assert_eq!(w.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_val_val(y, z, 20, 5);
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `y` is
    /// taken by value and `self` and `z` by reference. Two [`Ordering`]s are also returned,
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self` and `y`, consider
    /// using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_val_ref(y.clone(), &z, 5, 20);
    /// assert_eq!(w.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_val_ref(y, &z, 20, 5);
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `z` is
    /// taken by value and `self` and `y` by reference. Two [`Ordering`]s are also returned,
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self` and `y`, consider
    /// using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_ref_val(&y, z.clone(), 5, 20);
    /// assert_eq!(w.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_ref_val(&y, z, 20, 5);
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result to the nearest value with
    /// `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. All three
    /// are taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self` and `y`, consider
    /// using [`add_mul`](AddMul::add_mul) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, 5, 20);
    /// assert_eq!(w.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_prec_ref_ref_ref(&y, &z, 20, 5);
    /// assert_eq!(w.to_string(), "-2.8534698-3.75i");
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

    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. Both `y` and `z` are taken by
    /// value. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self` and
    /// `y`, consider using [`add_mul_assign`](AddMulAssign::add_mul_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign(y.clone(), z.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign(y, z, 20, 5);
    /// assert_eq!(x.to_string(), "-2.8534698-3.75i");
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

    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. `y` is taken by value and `z`
    /// by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self` and
    /// `y`, consider using [`add_mul_assign`](AddMulAssign::add_mul_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_val_ref(y.clone(), &z, 5, 20);
    /// assert_eq!(x.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_val_ref(y, &z, 20, 5);
    /// assert_eq!(x.to_string(), "-2.8534698-3.75i");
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

    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. `z` is taken by value and `y`
    /// by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self` and
    /// `y`, consider using [`add_mul_assign`](AddMulAssign::add_mul_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_ref_val(&y, z.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_ref_val(&y, z, 20, 5);
    /// assert_eq!(x.to_string(), "-2.8534698-3.75i");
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

    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. Both `y` and `z` are taken by
    /// reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self` and
    /// `y`, consider using [`add_mul_assign`](AddMulAssign::add_mul_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, 5, 20);
    /// assert_eq!(x.to_string(), "-2.88-3.8025246i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_prec_assign_ref_ref(&y, &z, 20, 5);
    /// assert_eq!(x.to_string(), "-2.8534698-3.75i");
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

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result with `rm_re` and the imaginary
    /// part with `rm_im`. All three are taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded result are less than, equal
    /// to, or greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self` and `y`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`add_mul`](AddMul::add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.clone()
    ///         .add_mul_gaussian_rational_round(y.clone(), z.clone(), Floor, Ceiling);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524358i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_round(y, z, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524388i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_round(
        self,
        y: Self,
        z: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([&self, &y]);
        add_mul_gaussian_rational_helper(&self, &y, &z, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result with `rm_re` and the imaginary
    /// part with `rm_im`. `self` and `y` are taken by value and `z` by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self` and `y`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`add_mul`](AddMul::add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.clone()
    ///         .add_mul_gaussian_rational_round_val_val_ref(y.clone(), &z, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524358i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_val_val_ref(y, &z, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524388i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_round_val_val_ref(
        self,
        y: Self,
        z: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([&self, &y]);
        add_mul_gaussian_rational_helper(&self, &y, z, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result with `rm_re` and the imaginary
    /// part with `rm_im`. `self` and `z` are taken by value and `y` by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self` and `y`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`add_mul`](AddMul::add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.clone()
    ///         .add_mul_gaussian_rational_round_val_ref_val(&y, z.clone(), Floor, Ceiling);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524358i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_val_ref_val(&y, z, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524388i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_round_val_ref_val(
        self,
        y: &Self,
        z: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([&self, y]);
        add_mul_gaussian_rational_helper(&self, y, &z, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result with `rm_re` and the imaginary
    /// part with `rm_im`. `self` is taken by value and `y` and `z` by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self` and `y`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`add_mul`](AddMul::add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x
    ///     .clone()
    ///     .add_mul_gaussian_rational_round_val_ref_ref(&y, &z, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524358i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_val_ref_ref(&y, &z, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524388i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_round_val_ref_ref(
        self,
        y: &Self,
        z: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([&self, y]);
        add_mul_gaussian_rational_helper(&self, y, z, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result with `rm_re` and the imaginary
    /// part with `rm_im`. `y` and `z` are taken by value and `self` by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self` and `y`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`add_mul`](AddMul::add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_ref_val_val(y.clone(), z.clone(), Floor, Ceiling);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524358i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_ref_val_val(y, z, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524388i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_round_ref_val_val(
        &self,
        y: Self,
        z: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([self, &y]);
        add_mul_gaussian_rational_helper(self, &y, &z, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result with `rm_re` and the imaginary
    /// part with `rm_im`. `y` is taken by value and `self` and `z` by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self` and `y`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`add_mul`](AddMul::add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_ref_val_ref(y.clone(), &z, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524358i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_ref_val_ref(y, &z, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524388i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_round_ref_val_ref(
        &self,
        y: Self,
        z: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([self, &y]);
        add_mul_gaussian_rational_helper(self, &y, z, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result with `rm_re` and the imaginary
    /// part with `rm_im`. `z` is taken by value and `self` and `y` by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self` and `y`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`add_mul`](AddMul::add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_ref_ref_val(&y, z.clone(), Floor, Ceiling);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524358i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_ref_ref_val(&y, z, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524388i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn add_mul_gaussian_rational_round_ref_ref_val(
        &self,
        y: &Self,
        z: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([self, y]);
        add_mul_gaussian_rational_helper(self, y, &z, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`], rounding the real part of the result with `rm_re` and the imaginary
    /// part with `rm_im`. All three are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded result are less than, equal
    /// to, or greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self` and `y`. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,m_r,m_i) = x+yz+\varepsilon_r+\varepsilon_i i.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`add_mul`](AddMul::add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (w, o_re, o_im) = x.add_mul_gaussian_rational_round_ref_ref_ref(&y, &z, Floor, Ceiling);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524358i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (w, o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_ref_ref_ref(&y, &z, Nearest, Nearest);
    /// assert_eq!(w.to_string(), "-2.853470534-3.802524388i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn add_mul_gaussian_rational_round_ref_ref_ref(
        &self,
        y: &Self,
        z: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([self, y]);
        add_mul_gaussian_rational_helper(self, y, z, false, (prec, prec), (rm_re, rm_im))
    }

    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place, rounding the real part of the result with `rm_re` and the imaginary part with
    /// `rm_im`. Both `y` and `z` are taken by value. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self` and `y`. See [`RoundingMode`] for a description of the possible rounding modes.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round_assign`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using
    /// [`add_mul_assign`](AddMulAssign::add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_assign(y.clone(), z.clone(), Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.853470534-3.802524358i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_round_assign(y, z, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.853470534-3.802524388i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn add_mul_gaussian_rational_round_assign(
        &mut self,
        y: Self,
        z: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max_part_prec([self, &y]);
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            add_mul_gaussian_rational_helper(self, &y, &z, false, (prec, prec), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place, rounding the real part of the result with `rm_re` and the imaginary part with
    /// `rm_im`. `y` is taken by value and `z` by reference. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded result are less than, equal
    /// to, or greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self` and `y`. See [`RoundingMode`] for a description of the possible rounding modes.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round_assign`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using
    /// [`add_mul_assign`](AddMulAssign::add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_assign_val_ref(y.clone(), &z, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.853470534-3.802524358i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_assign_val_ref(y, &z, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.853470534-3.802524388i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn add_mul_gaussian_rational_round_assign_val_ref(
        &mut self,
        y: Self,
        z: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max_part_prec([self, &y]);
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            add_mul_gaussian_rational_helper(self, &y, z, false, (prec, prec), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place, rounding the real part of the result with `rm_re` and the imaginary part with
    /// `rm_im`. `z` is taken by value and `y` by reference. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded result are less than, equal
    /// to, or greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self` and `y`. See [`RoundingMode`] for a description of the possible rounding modes.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round_assign`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using
    /// [`add_mul_assign`](AddMulAssign::add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_assign_ref_val(&y, z.clone(), Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.853470534-3.802524358i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_assign_ref_val(&y, z, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.853470534-3.802524388i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn add_mul_gaussian_rational_round_assign_ref_val(
        &mut self,
        y: &Self,
        z: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max_part_prec([self, y]);
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            add_mul_gaussian_rational_helper(self, y, &z, false, (prec, prec), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place, rounding the real part of the result with `rm_re` and the imaginary part with
    /// `rm_im`. Both `y` and `z` are taken by reference. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self` and `y`. See [`RoundingMode`] for a description of the possible rounding modes.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: this is a fused multiply-add. If $x=e+fi$, $y=a+bi$, and
    /// $z=c+di$, the real part is $e+ac-bd$ and the imaginary part is $f+ad+bc$. For each part,
    /// special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `z` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round_assign`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using
    /// [`add_mul_assign`](AddMulAssign::add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the result cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.add_mul_gaussian_rational_round_assign_ref_ref(&y, &z, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-2.853470534-3.802524358i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.add_mul_gaussian_rational_round_assign_ref_ref(&y, &z, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-2.853470534-3.802524388i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn add_mul_gaussian_rational_round_assign_ref_ref(
        &mut self,
        y: &Self,
        z: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max_part_prec([self, y]);
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            add_mul_gaussian_rational_helper(self, y, z, false, (prec, prec), (rm_re, rm_im));
        (o_re, o_im)
    }
}

impl AddMul<Self, GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`]. All three are taken by value. Both parts of the result have the
    /// maximum of the precisions of all the parts of `self` and `y`, and are rounded, only once, to
    /// the nearest values of that precision.
    ///
    /// $$
    /// f(x,y,z) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::add_mul_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::add_mul_gaussian_rational_prec`]. If you want
    /// both of these things, consider using [`ComplexFloat::add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(x.add_mul(y, z).to_string(), "-2.853470534-3.802524388i");
    /// ```
    #[inline]
    fn add_mul(self, y: Self, z: GaussianRational) -> Self {
        self.add_mul_gaussian_rational_round(y, z, Nearest, Nearest)
            .0
    }
}

impl AddMul<Self, &GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`]. `self` and `y` are taken by value and `z` by reference. Both parts of
    /// the result have the maximum of the precisions of all the parts of `self` and `y`, and are
    /// rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// f(x,y,z) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::add_mul_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::add_mul_gaussian_rational_prec`]. If you want
    /// both of these things, consider using [`ComplexFloat::add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(x.add_mul(y, &z).to_string(), "-2.853470534-3.802524388i");
    /// ```
    #[inline]
    fn add_mul(self, y: Self, z: &GaussianRational) -> Self {
        self.add_mul_gaussian_rational_round_val_val_ref(y, z, Nearest, Nearest)
            .0
    }
}

impl AddMul<&Self, GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`]. `self` and `z` are taken by value and `y` by reference. Both parts of
    /// the result have the maximum of the precisions of all the parts of `self` and `y`, and are
    /// rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// f(x,y,z) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::add_mul_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::add_mul_gaussian_rational_prec`]. If you want
    /// both of these things, consider using [`ComplexFloat::add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(x.add_mul(&y, z).to_string(), "-2.853470534-3.802524388i");
    /// ```
    #[inline]
    fn add_mul(self, y: &Self, z: GaussianRational) -> Self {
        self.add_mul_gaussian_rational_round_val_ref_val(y, z, Nearest, Nearest)
            .0
    }
}

impl AddMul<&Self, &GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`]. `self` is taken by value and `y` and `z` by reference. Both parts of
    /// the result have the maximum of the precisions of all the parts of `self` and `y`, and are
    /// rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// f(x,y,z) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::add_mul_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::add_mul_gaussian_rational_prec`]. If you want
    /// both of these things, consider using [`ComplexFloat::add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(x.add_mul(&y, &z).to_string(), "-2.853470534-3.802524388i");
    /// ```
    #[inline]
    fn add_mul(self, y: &Self, z: &GaussianRational) -> Self {
        self.add_mul_gaussian_rational_round_val_ref_ref(y, z, Nearest, Nearest)
            .0
    }
}

impl AddMul<ComplexFloat, GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`]. `y` and `z` are taken by value and `self` by reference. Both parts of
    /// the result have the maximum of the precisions of all the parts of `self` and `y`, and are
    /// rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// f(x,y,z) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::add_mul_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::add_mul_gaussian_rational_prec`]. If you want
    /// both of these things, consider using [`ComplexFloat::add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!((&x).add_mul(y, z).to_string(), "-2.853470534-3.802524388i");
    /// ```
    #[inline]
    fn add_mul(self, y: ComplexFloat, z: GaussianRational) -> ComplexFloat {
        self.add_mul_gaussian_rational_round_ref_val_val(y, z, Nearest, Nearest)
            .0
    }
}

impl AddMul<ComplexFloat, &GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`]. `y` is taken by value and `self` and `z` by reference. Both parts of
    /// the result have the maximum of the precisions of all the parts of `self` and `y`, and are
    /// rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// f(x,y,z) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::add_mul_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::add_mul_gaussian_rational_prec`]. If you want
    /// both of these things, consider using [`ComplexFloat::add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!((&x).add_mul(y, &z).to_string(), "-2.853470534-3.802524388i");
    /// ```
    #[inline]
    fn add_mul(self, y: ComplexFloat, z: &GaussianRational) -> ComplexFloat {
        self.add_mul_gaussian_rational_round_ref_val_ref(y, z, Nearest, Nearest)
            .0
    }
}

impl AddMul<&ComplexFloat, GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`]. `z` is taken by value and `self` and `y` by reference. Both parts of
    /// the result have the maximum of the precisions of all the parts of `self` and `y`, and are
    /// rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// f(x,y,z) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::add_mul_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::add_mul_gaussian_rational_prec`]. If you want
    /// both of these things, consider using [`ComplexFloat::add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!((&x).add_mul(&y, z).to_string(), "-2.853470534-3.802524388i");
    /// ```
    #[inline]
    fn add_mul(self, y: &ComplexFloat, z: GaussianRational) -> ComplexFloat {
        self.add_mul_gaussian_rational_round_ref_ref_val(y, z, Nearest, Nearest)
            .0
    }
}

impl AddMul<&ComplexFloat, &GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the sum of a [`ComplexFloat`] and the product of another [`ComplexFloat`] and a
    /// [`GaussianRational`]. All three are taken by reference. Both parts of the result have the
    /// maximum of the precisions of all the parts of `self` and `y`, and are rounded, only once, to
    /// the nearest values of that precision.
    ///
    /// $$
    /// f(x,y,z) = x+yz+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x+yz)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x+yz)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x+yz)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x+yz)$ and $p_i$ in place of $\Re(x+yz)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::add_mul_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::add_mul_gaussian_rational_prec`]. If you want
    /// both of these things, consider using [`ComplexFloat::add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(
    ///     (&x).add_mul(&y, &z).to_string(),
    ///     "-2.853470534-3.802524388i"
    /// );
    /// ```
    #[inline]
    fn add_mul(self, y: &ComplexFloat, z: &GaussianRational) -> ComplexFloat {
        self.add_mul_gaussian_rational_round_ref_ref_ref(y, z, Nearest, Nearest)
            .0
    }
}

impl AddMulAssign<Self, GaussianRational> for ComplexFloat {
    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place. Both `y` and `z` are taken by value. Both parts of the result have the maximum of the
    /// precisions of all the parts of `self` and `y`, and are rounded, only once, to the nearest
    /// values of that precision.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::add_mul_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round_assign`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::add_mul_gaussian_rational_prec_assign`].
    /// If you want both of these things, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AddMulAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// x.add_mul_assign(y, z);
    /// assert_eq!(x.to_string(), "-2.853470534-3.802524388i");
    /// ```
    #[inline]
    fn add_mul_assign(&mut self, y: Self, z: GaussianRational) {
        self.add_mul_gaussian_rational_round_assign(y, z, Nearest, Nearest);
    }
}

impl AddMulAssign<Self, &GaussianRational> for ComplexFloat {
    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place. `y` is taken by value and `z` by reference. Both parts of the result have the maximum
    /// of the precisions of all the parts of `self` and `y`, and are rounded, only once, to the
    /// nearest values of that precision.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::add_mul_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round_assign`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::add_mul_gaussian_rational_prec_assign`].
    /// If you want both of these things, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AddMulAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// x.add_mul_assign(y, &z);
    /// assert_eq!(x.to_string(), "-2.853470534-3.802524388i");
    /// ```
    #[inline]
    fn add_mul_assign(&mut self, y: Self, z: &GaussianRational) {
        self.add_mul_gaussian_rational_round_assign_val_ref(y, z, Nearest, Nearest);
    }
}

impl AddMulAssign<&Self, GaussianRational> for ComplexFloat {
    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place. `z` is taken by value and `y` by reference. Both parts of the result have the maximum
    /// of the precisions of all the parts of `self` and `y`, and are rounded, only once, to the
    /// nearest values of that precision.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::add_mul_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round_assign`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::add_mul_gaussian_rational_prec_assign`].
    /// If you want both of these things, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AddMulAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// x.add_mul_assign(&y, z);
    /// assert_eq!(x.to_string(), "-2.853470534-3.802524388i");
    /// ```
    #[inline]
    fn add_mul_assign(&mut self, y: &Self, z: GaussianRational) {
        self.add_mul_gaussian_rational_round_assign_ref_val(y, z, Nearest, Nearest);
    }
}

impl AddMulAssign<&Self, &GaussianRational> for ComplexFloat {
    /// Adds the product of a [`ComplexFloat`] and a [`GaussianRational`] to a [`ComplexFloat`] in
    /// place. Both `y` and `z` are taken by reference. Both parts of the result have the maximum of
    /// the precisions of all the parts of `self` and `y`, and are rounded, only once, to the
    /// nearest values of that precision.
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
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::add_mul_gaussian_rational_prec_round`] for the special cases, overflow,
    /// and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_round_assign`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::add_mul_gaussian_rational_prec_assign`].
    /// If you want both of these things, consider using
    /// [`ComplexFloat::add_mul_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, and `z`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::AddMulAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// x.add_mul_assign(&y, &z);
    /// assert_eq!(x.to_string(), "-2.853470534-3.802524388i");
    /// ```
    #[inline]
    fn add_mul_assign(&mut self, y: &Self, z: &GaussianRational) {
        self.add_mul_gaussian_rational_round_assign_ref_ref(y, z, Nearest, Nearest);
    }
}
