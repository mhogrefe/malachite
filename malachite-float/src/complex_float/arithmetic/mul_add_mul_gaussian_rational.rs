// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::mul_add_mul_gaussian_rational as big_exponent;
use crate::complex_float::arithmetic::add_mul::max_part_prec;
use crate::complex_float::arithmetic::add_mul_gaussian_rational::finish_part;
use crate::complex_float::arithmetic::mul_gaussian_rational::sign_float;
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::{MulAddMul, MulAddMulAssign, NegAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_q::gaussian_rational::GaussianRational;

// xy + zw, or xy - zw if `neg` is true.
pub(super) fn mul_add_mul_gaussian_rational_helper(
    x: &ComplexFloat,
    y: &ComplexFloat,
    z: &ComplexFloat,
    w: &GaussianRational,
    neg: bool,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let (ComplexBigExponentFloat { real, imaginary }, o_re, o_im) =
        big_exponent::mul_add_mul_gaussian_rational_helper(
            &ComplexBigExponentFloat::from(x),
            &ComplexBigExponentFloat::from(y),
            &ComplexBigExponentFloat::from(z),
            w,
            neg,
            precs,
            rms,
        );
    // (a + bi)(c + di) + (e + fi)(g + hi) = (ac + b(-d) + eg + f(-h)) + (ad + bc + eh + fg)i
    let (a, b) = (&x.real, &x.imaginary);
    let (c, d) = (&y.real, &y.imaginary);
    let (e, f) = (&z.real, &z.imaginary);
    let GaussianInteger {
        real: g,
        imaginary: h,
    } = w.numerator_ref();
    let (mut g, mut h) = (sign_float(g), sign_float(h));
    if neg {
        g.neg_assign();
        h.neg_assign();
    }
    let terms = [(a, c), (b, &-d), (e, &g), (f, &-&h)];
    let (real, o_re) = finish_part(real, o_re, terms, precs.0, rms.0);
    let terms = [(a, d), (b, c), (e, &h), (f, &g)];
    let (imaginary, o_im) = finish_part(imaginary, o_im, terms, precs.1, rms.1);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. All
    /// four are taken by value. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded result are less than, equal to, or greater than those of
    /// the exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self`, `y`, and `z`,
    /// consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If both of
    /// these things are true, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x.clone().mul_add_mul_gaussian_rational_prec_round(
    ///     y.clone(),
    ///     z.clone(),
    ///     w.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_round(y, z, w, 20, 5, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_round(
        self,
        y: Self,
        z: Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            &y,
            &z,
            &w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// `self`, `y`, and `z` are taken by value, and `w` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self`, `y`, and `z`,
    /// consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If both of
    /// these things are true, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(
    ///         y.clone(),
    ///         z.clone(),
    ///         &w,
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(
    ///     y, z, &w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_round_val_val_val_ref(
        self,
        y: Self,
        z: Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            &y,
            &z,
            w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// `self`, `y`, and `w` are taken by value, and `z` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self`, `y`, and `z`,
    /// consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If both of
    /// these things are true, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(
    ///         y.clone(),
    ///         &z,
    ///         w.clone(),
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(
    ///     y, &z, w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_round_val_val_ref_val(
        self,
        y: Self,
        z: &Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            &y,
            z,
            &w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// `self` and `y` are taken by value and `z` and `w` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self`, `y`, and `z`,
    /// consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If both of
    /// these things are true, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(
    ///         y.clone(),
    ///         &z,
    ///         &w,
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(
    ///     y, &z, &w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_round_val_val_ref_ref(
        self,
        y: Self,
        z: &Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            &y,
            z,
            w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// `self`, `z`, and `w` are taken by value, and `y` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self`, `y`, and `z`,
    /// consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If both of
    /// these things are true, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(
    ///         &y,
    ///         z.clone(),
    ///         w.clone(),
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(
    ///     &y, z, w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_round_val_ref_val_val(
        self,
        y: &Self,
        z: Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            y,
            &z,
            &w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// `self` and `z` are taken by value and `y` and `w` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self`, `y`, and `z`,
    /// consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If both of
    /// these things are true, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(
    ///         &y,
    ///         z.clone(),
    ///         &w,
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(
    ///     &y, z, &w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_round_val_ref_val_ref(
        self,
        y: &Self,
        z: Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            y,
            &z,
            w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// `self` and `w` are taken by value and `y` and `z` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self`, `y`, and `z`,
    /// consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If both of
    /// these things are true, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(
    ///         &y,
    ///         &z,
    ///         w.clone(),
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(
    ///     &y, &z, w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_round_val_ref_ref_val(
        self,
        y: &Self,
        z: &Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            y,
            z,
            &w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`.
    /// `self` is taken by value, and `y`, `z`, and `w` by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self`, `y`, and `z`,
    /// consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If both of
    /// these things are true, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
    ///         &y, &z, &w, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
    ///     &y, &z, &w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_round_val_ref_ref_ref(
        self,
        y: &Self,
        z: &Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            y,
            z,
            w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding each part of the result: the real part
    /// to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. All
    /// four are taken by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec`] instead. If you want the precision of
    /// each part to be the maximum of the precisions of all the parts of `self`, `y`, and `z`,
    /// consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If both of
    /// these things are true, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
    ///     &y, &z, &w, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
    ///     &y, &z, &w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_round_ref_ref_ref_ref(
        &self,
        y: &Self,
        z: &Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            self,
            y,
            z,
            w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `y`, `z`, and `w`
    /// are taken by value. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign(
    ///     y.clone(),
    ///     z.clone(),
    ///     w.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_round_assign(y, z, w, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_round_assign(
        &mut self,
        y: Self,
        z: Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            &y,
            &z,
            &w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `y` and `z` are
    /// taken by value and `w` by reference. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(
    ///     y.clone(),
    ///     z.clone(),
    ///     &w,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(
    ///     y, z, &w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_round_assign_val_val_ref(
        &mut self,
        y: Self,
        z: Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            &y,
            &z,
            w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `y` and `w` are
    /// taken by value and `z` by reference. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(
    ///     y.clone(),
    ///     &z,
    ///     w.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(
    ///     y, &z, w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_round_assign_val_ref_val(
        &mut self,
        y: Self,
        z: &Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            &y,
            z,
            &w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `y` is taken by
    /// value and `z` and `w` by reference. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(
    ///     y.clone(),
    ///     &z,
    ///     &w,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(
    ///     y, &z, &w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_round_assign_val_ref_ref(
        &mut self,
        y: Self,
        z: &Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            &y,
            z,
            w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `z` and `w` are
    /// taken by value and `y` by reference. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(
    ///     &y,
    ///     z.clone(),
    ///     w.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(
    ///     &y, z, w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_round_assign_ref_val_val(
        &mut self,
        y: &Self,
        z: Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            y,
            &z,
            &w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `z` is taken by
    /// value and `y` and `w` by reference. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(
    ///     &y,
    ///     z.clone(),
    ///     &w,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(
    ///     &y, z, &w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_round_assign_ref_val_ref(
        &mut self,
        y: &Self,
        z: Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            y,
            &z,
            w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `w` is taken by
    /// value and `y` and `z` by reference. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(
    ///     &y,
    ///     &z,
    ///     w.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(
    ///     &y, &z, w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_val(
        &mut self,
        y: &Self,
        z: &Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            y,
            z,
            &w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. `y`, `z`, and `w`
    /// are taken by reference. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
    ///     &y, &z, &w, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
    ///     &y, &z, &w, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn mul_add_mul_gaussian_rational_prec_round_assign_ref_ref_ref(
        &mut self,
        y: &Self,
        z: &Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            y,
            z,
            w,
            false,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. All four are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) =
    ///     x.clone()
    ///         .mul_add_mul_gaussian_rational_prec(y.clone(), z.clone(), w.clone(), 5, 20);
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec(y, z, w, 20, 5);
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec(
        self,
        y: Self,
        z: Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            &y,
            &z,
            &w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `self`, `y`, and `z` are taken by value, and `w` by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_val_val_val_ref(y.clone(), z.clone(), &w, 5, 20);
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_val_val_val_ref(y, z, &w, 20, 5);
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_val_val_val_ref(
        self,
        y: Self,
        z: Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            &y,
            &z,
            w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `self`, `y`, and `w` are taken by value, and `z` by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_val_val_ref_val(y.clone(), &z, w.clone(), 5, 20);
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_val_val_ref_val(y, &z, w, 20, 5);
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_val_val_ref_val(
        self,
        y: Self,
        z: &Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            &y,
            z,
            &w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `self` and `y` are taken by value and `z` and `w` by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_val_val_ref_ref(y.clone(), &z, &w, 5, 20);
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_val_val_ref_ref(y, &z, &w, 20, 5);
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_val_val_ref_ref(
        self,
        y: Self,
        z: &Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            &y,
            z,
            w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `self`, `z`, and `w` are taken by value, and `y` by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_val_ref_val_val(&y, z.clone(), w.clone(), 5, 20);
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_val_ref_val_val(&y, z, w, 20, 5);
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_val_ref_val_val(
        self,
        y: &Self,
        z: Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            y,
            &z,
            &w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `self` and `z` are taken by value and `y` and `w` by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_val_ref_val_ref(&y, z.clone(), &w, 5, 20);
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_val_ref_val_ref(&y, z, &w, 20, 5);
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_val_ref_val_ref(
        self,
        y: &Self,
        z: Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            y,
            &z,
            w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `self` and `w` are taken by value and `y` and `z` by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_val_ref_ref_val(&y, &z, w.clone(), 5, 20);
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_val_ref_ref_val(&y, &z, w, 20, 5);
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_val_ref_ref_val(
        self,
        y: &Self,
        z: &Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            y,
            z,
            &w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. `self` is taken by value, and `y`, `z`, and `w` by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&y, &z, &w, 5, 20);
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(&y, &z, &w, 20, 5);
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_val_ref_ref_ref(
        self,
        y: &Self,
        z: &Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            &self,
            y,
            z,
            w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result to the
    /// nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. All four are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded result are less than, equal
    /// to, or greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul`](MulAddMul::mul_add_mul) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &z, &w, 5, 20);
    /// assert_eq!(r.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(&y, &z, &w, 20, 5);
    /// assert_eq!(r.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn mul_add_mul_gaussian_rational_prec_ref_ref_ref_ref(
        &self,
        y: &Self,
        z: &Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_add_mul_gaussian_rational_helper(
            self,
            y,
            z,
            w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `y`,
    /// `z`, and `w` are taken by value. Two [`Ordering`]s are returned, indicating whether the real
    /// and imaginary parts of the rounded result are less than, equal to, or greater than those of
    /// the exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_assign(y.clone(), z.clone(), w.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_assign(y, z, w, 20, 5);
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_assign(
        &mut self,
        y: Self,
        z: Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            &y,
            &z,
            &w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `y`
    /// and `z` are taken by value and `w` by reference. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(
    ///     y.clone(),
    ///     z.clone(),
    ///     &w,
    ///     5,
    ///     20,
    /// );
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_assign_val_val_ref(y, z, &w, 20, 5);
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_assign_val_val_ref(
        &mut self,
        y: Self,
        z: Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            &y,
            &z,
            w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `y`
    /// and `w` are taken by value and `z` by reference. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(
    ///     y.clone(),
    ///     &z,
    ///     w.clone(),
    ///     5,
    ///     20,
    /// );
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_assign_val_ref_val(y, &z, w, 20, 5);
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_assign_val_ref_val(
        &mut self,
        y: Self,
        z: &Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            &y,
            z,
            &w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `y` is
    /// taken by value and `z` and `w` by reference. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(y.clone(), &z, &w, 5, 20);
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(y, &z, &w, 20, 5);
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_assign_val_ref_ref(
        &mut self,
        y: Self,
        z: &Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            &y,
            z,
            w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `z`
    /// and `w` are taken by value and `y` by reference. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(
    ///     &y,
    ///     z.clone(),
    ///     w.clone(),
    ///     5,
    ///     20,
    /// );
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_prec_assign_ref_val_val(&y, z, w, 20, 5);
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_assign_ref_val_val(
        &mut self,
        y: &Self,
        z: Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            y,
            &z,
            &w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `z` is
    /// taken by value and `y` and `w` by reference. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(&y, z.clone(), &w, 5, 20);
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(&y, z, &w, 20, 5);
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_assign_ref_val_ref(
        &mut self,
        y: &Self,
        z: Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            y,
            &z,
            w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `w` is
    /// taken by value and `y` and `z` by reference. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded result are less than, equal to, or
    /// greater than those of the exact result. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(&y, &z, w.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(&y, &z, w, 20, 5);
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_prec_assign_ref_ref_val(
        &mut self,
        y: &Self,
        z: &Self,
        w: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            y,
            z,
            &w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result to the nearest value
    /// with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits. `y`,
    /// `z`, and `w` are taken by reference. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you want the
    /// precision of each part to be the maximum of the precisions of all the parts of `self`, `y`,
    /// and `z`, consider using [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, 5, 20);
    /// assert_eq!(x.to_string(), "9.50-4.2861023i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(&y, &z, &w, 20, 5);
    /// assert_eq!(x.to_string(), "9.7326813-4.25i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn mul_add_mul_gaussian_rational_prec_assign_ref_ref_ref(
        &mut self,
        y: &Self,
        z: &Self,
        w: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            y,
            z,
            w,
            false,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. All four are taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded result are
    /// less than, equal to, or greater than those of the exact result. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// f(x,y,z,w,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`mul_add_mul`](MulAddMul::mul_add_mul)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x.clone().mul_add_mul_gaussian_rational_round(
    ///     y.clone(),
    ///     z.clone(),
    ///     w.clone(),
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(r.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_add_mul_gaussian_rational_round(y, z, w, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_round(
        self,
        y: Self,
        z: Self,
        w: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([&self, &y, &z]);
        mul_add_mul_gaussian_rational_helper(&self, &y, &z, &w, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. `self`, `y`, and `z` are taken by value, and
    /// `w` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// f(x,y,z,w,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`mul_add_mul`](MulAddMul::mul_add_mul)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_round_val_val_val_ref(
    ///         y.clone(),
    ///         z.clone(),
    ///         &w,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(r.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_val_val_val_ref(y, z, &w, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_round_val_val_val_ref(
        self,
        y: Self,
        z: Self,
        w: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([&self, &y, &z]);
        mul_add_mul_gaussian_rational_helper(&self, &y, &z, w, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. `self`, `y`, and `w` are taken by value, and
    /// `z` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// f(x,y,z,w,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`mul_add_mul`](MulAddMul::mul_add_mul)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_round_val_val_ref_val(
    ///         y.clone(),
    ///         &z,
    ///         w.clone(),
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(r.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_val_val_ref_val(y, &z, w, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_round_val_val_ref_val(
        self,
        y: Self,
        z: &Self,
        w: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([&self, &y, z]);
        mul_add_mul_gaussian_rational_helper(&self, &y, z, &w, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. `self` and `y` are taken by value and `z` and
    /// `w` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// f(x,y,z,w,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`mul_add_mul`](MulAddMul::mul_add_mul)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_round_val_val_ref_ref(y.clone(), &z, &w, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_val_val_ref_ref(y, &z, &w, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_round_val_val_ref_ref(
        self,
        y: Self,
        z: &Self,
        w: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([&self, &y, z]);
        mul_add_mul_gaussian_rational_helper(&self, &y, z, w, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. `self`, `z`, and `w` are taken by value, and
    /// `y` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// f(x,y,z,w,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`mul_add_mul`](MulAddMul::mul_add_mul)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_round_val_ref_val_val(
    ///         &y,
    ///         z.clone(),
    ///         w.clone(),
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(r.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_val_ref_val_val(&y, z, w, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_round_val_ref_val_val(
        self,
        y: &Self,
        z: Self,
        w: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([&self, y, &z]);
        mul_add_mul_gaussian_rational_helper(&self, y, &z, &w, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. `self` and `z` are taken by value and `y` and
    /// `w` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// f(x,y,z,w,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`mul_add_mul`](MulAddMul::mul_add_mul)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_round_val_ref_val_ref(&y, z.clone(), &w, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_val_ref_val_ref(&y, z, &w, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_round_val_ref_val_ref(
        self,
        y: &Self,
        z: Self,
        w: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([&self, y, &z]);
        mul_add_mul_gaussian_rational_helper(&self, y, &z, w, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. `self` and `w` are taken by value and `y` and
    /// `z` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// f(x,y,z,w,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`mul_add_mul`](MulAddMul::mul_add_mul)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_round_val_ref_ref_val(&y, &z, w.clone(), Floor, Ceiling);
    /// assert_eq!(r.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_val_ref_ref_val(&y, &z, w, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_round_val_ref_ref_val(
        self,
        y: &Self,
        z: &Self,
        w: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([&self, y, z]);
        mul_add_mul_gaussian_rational_helper(&self, y, z, &w, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. `self` is taken by value, and `y`, `z`, and `w`
    /// by reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// f(x,y,z,w,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`mul_add_mul`](MulAddMul::mul_add_mul)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_add_mul_gaussian_rational_round_val_ref_ref_ref(&y, &z, &w, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_val_ref_ref_ref(&y, &z, &w, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_add_mul_gaussian_rational_round_val_ref_ref_ref(
        self,
        y: &Self,
        z: &Self,
        w: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([&self, y, z]);
        mul_add_mul_gaussian_rational_helper(&self, y, z, w, false, (prec, prec), (rm_re, rm_im))
    }

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`], rounding the real part of the result with
    /// `rm_re` and the imaginary part with `rm_im`. All four are taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// f(x,y,z,w,m_r,m_i) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] instead. If you know you'll be
    /// using `Nearest` for both parts, consider using [`mul_add_mul`](MulAddMul::mul_add_mul)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(&y, &z, &w, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(&y, &z, &w, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(
        &self,
        y: &Self,
        z: &Self,
        w: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max_part_prec([self, y, z]);
        mul_add_mul_gaussian_rational_helper(self, y, z, w, false, (prec, prec), (rm_re, rm_im))
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. `y`, `z`, and `w` are taken by value. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you know
    /// you'll be using `Nearest` for both parts, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_round_assign(
    ///     y.clone(),
    ///     z.clone(),
    ///     w.clone(),
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_round_assign(y, z, w, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_round_assign(
        &mut self,
        y: Self,
        z: Self,
        w: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max_part_prec([self, &y, &z]);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            &y,
            &z,
            &w,
            false,
            (prec, prec),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. `y` and `z` are taken by value and `w` by reference. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// result are less than, equal to, or greater than those of the exact result. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you know
    /// you'll be using `Nearest` for both parts, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_round_assign_val_val_ref(
    ///     y.clone(),
    ///     z.clone(),
    ///     &w,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_assign_val_val_ref(y, z, &w, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_round_assign_val_val_ref(
        &mut self,
        y: Self,
        z: Self,
        w: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max_part_prec([self, &y, &z]);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            &y,
            &z,
            w,
            false,
            (prec, prec),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. `y` and `w` are taken by value and `z` by reference. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// result are less than, equal to, or greater than those of the exact result. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you know
    /// you'll be using `Nearest` for both parts, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_round_assign_val_ref_val(
    ///     y.clone(),
    ///     &z,
    ///     w.clone(),
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_assign_val_ref_val(y, &z, w, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_round_assign_val_ref_val(
        &mut self,
        y: Self,
        z: &Self,
        w: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max_part_prec([self, &y, z]);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            &y,
            z,
            &w,
            false,
            (prec, prec),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. `y` is taken by value and `z` and `w` by reference. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// result are less than, equal to, or greater than those of the exact result. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you know
    /// you'll be using `Nearest` for both parts, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_round_assign_val_ref_ref(
    ///     y.clone(),
    ///     &z,
    ///     &w,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_assign_val_ref_ref(y, &z, &w, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_round_assign_val_ref_ref(
        &mut self,
        y: Self,
        z: &Self,
        w: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max_part_prec([self, &y, z]);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            &y,
            z,
            w,
            false,
            (prec, prec),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. `z` and `w` are taken by value and `y` by reference. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// result are less than, equal to, or greater than those of the exact result. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you know
    /// you'll be using `Nearest` for both parts, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_round_assign_ref_val_val(
    ///     &y,
    ///     z.clone(),
    ///     w.clone(),
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_assign_ref_val_val(&y, z, w, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_round_assign_ref_val_val(
        &mut self,
        y: &Self,
        z: Self,
        w: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max_part_prec([self, y, &z]);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            y,
            &z,
            &w,
            false,
            (prec, prec),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. `z` is taken by value and `y` and `w` by reference. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// result are less than, equal to, or greater than those of the exact result. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you know
    /// you'll be using `Nearest` for both parts, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_round_assign_ref_val_ref(
    ///     &y,
    ///     z.clone(),
    ///     &w,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_assign_ref_val_ref(&y, z, &w, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_round_assign_ref_val_ref(
        &mut self,
        y: &Self,
        z: Self,
        w: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max_part_prec([self, y, &z]);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            y,
            &z,
            w,
            false,
            (prec, prec),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. `w` is taken by value and `y` and `z` by reference. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// result are less than, equal to, or greater than those of the exact result. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you know
    /// you'll be using `Nearest` for both parts, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_add_mul_gaussian_rational_round_assign_ref_ref_val(
    ///     &y,
    ///     &z,
    ///     w.clone(),
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_assign_ref_ref_val(&y, &z, w, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_add_mul_gaussian_rational_round_assign_ref_ref_val(
        &mut self,
        y: &Self,
        z: &Self,
        w: GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max_part_prec([self, y, z]);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            y,
            z,
            &w,
            false,
            (prec, prec),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. `y`, `z`, and `w` are taken by reference. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded result are less
    /// than, equal to, or greater than those of the exact result. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`. See [`RoundingMode`] for a description of the possible rounding
    /// modes.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy+zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy+zw)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd+eg-fh$ and the imaginary part is
    /// $ad+bc+eh+fg$. For each part, special cases, overflow, and underflow are handled as in
    /// [`Float::dot_prec_round`](crate::Float::dot_prec_round), with a zero part of `w` treated as
    /// a positive zero. Since infinite products are not given special treatment, unlike in
    /// multiplication, both parts may be NaN even if an input is infinite.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`] instead. If you know
    /// you'll be using `Nearest` for both parts, consider using
    /// [`mul_add_mul_assign`](MulAddMulAssign::mul_add_mul_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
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
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(&y, &z, &w, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "9.732685208-4.286105394i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(&y, &z, &w, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(
        &mut self,
        y: &Self,
        z: &Self,
        w: &GaussianRational,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max_part_prec([self, y, z]);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_add_mul_gaussian_rational_helper(
            self,
            y,
            z,
            w,
            false,
            (prec, prec),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }
}

impl MulAddMul<Self, Self, GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`]. All four are taken by value. Both parts of the
    /// result have the maximum of the precisions of all the parts of `self`, `y`, and `z`, and are
    /// rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// f(x,y,z,w) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec`]. If
    /// you want both of these things, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(
    ///     x.mul_add_mul(y, z, w).to_string(),
    ///     "9.732685328-4.286105454i"
    /// );
    /// ```
    #[inline]
    fn mul_add_mul(self, y: Self, z: Self, w: GaussianRational) -> Self {
        self.mul_add_mul_gaussian_rational_round(y, z, w, Nearest, Nearest)
            .0
    }
}

impl MulAddMul<Self, Self, &GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`]. `self`, `y`, and `z` are taken by value, and
    /// `w` by reference. Both parts of the result have the maximum of the precisions of all the
    /// parts of `self`, `y`, and `z`, and are rounded, only once, to the nearest values of that
    /// precision.
    ///
    /// $$
    /// f(x,y,z,w) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec`]. If
    /// you want both of these things, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(
    ///     x.mul_add_mul(y, z, &w).to_string(),
    ///     "9.732685328-4.286105454i"
    /// );
    /// ```
    #[inline]
    fn mul_add_mul(self, y: Self, z: Self, w: &GaussianRational) -> Self {
        self.mul_add_mul_gaussian_rational_round_val_val_val_ref(y, z, w, Nearest, Nearest)
            .0
    }
}

impl MulAddMul<Self, &Self, GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`]. `self`, `y`, and `w` are taken by value, and
    /// `z` by reference. Both parts of the result have the maximum of the precisions of all the
    /// parts of `self`, `y`, and `z`, and are rounded, only once, to the nearest values of that
    /// precision.
    ///
    /// $$
    /// f(x,y,z,w) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec`]. If
    /// you want both of these things, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(
    ///     x.mul_add_mul(y, &z, w).to_string(),
    ///     "9.732685328-4.286105454i"
    /// );
    /// ```
    #[inline]
    fn mul_add_mul(self, y: Self, z: &Self, w: GaussianRational) -> Self {
        self.mul_add_mul_gaussian_rational_round_val_val_ref_val(y, z, w, Nearest, Nearest)
            .0
    }
}

impl MulAddMul<Self, &Self, &GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`]. `self` and `y` are taken by value and `z` and
    /// `w` by reference. Both parts of the result have the maximum of the precisions of all the
    /// parts of `self`, `y`, and `z`, and are rounded, only once, to the nearest values of that
    /// precision.
    ///
    /// $$
    /// f(x,y,z,w) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec`]. If
    /// you want both of these things, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(
    ///     x.mul_add_mul(y, &z, &w).to_string(),
    ///     "9.732685328-4.286105454i"
    /// );
    /// ```
    #[inline]
    fn mul_add_mul(self, y: Self, z: &Self, w: &GaussianRational) -> Self {
        self.mul_add_mul_gaussian_rational_round_val_val_ref_ref(y, z, w, Nearest, Nearest)
            .0
    }
}

impl MulAddMul<&Self, Self, GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`]. `self`, `z`, and `w` are taken by value, and
    /// `y` by reference. Both parts of the result have the maximum of the precisions of all the
    /// parts of `self`, `y`, and `z`, and are rounded, only once, to the nearest values of that
    /// precision.
    ///
    /// $$
    /// f(x,y,z,w) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec`]. If
    /// you want both of these things, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(
    ///     x.mul_add_mul(&y, z, w).to_string(),
    ///     "9.732685328-4.286105454i"
    /// );
    /// ```
    #[inline]
    fn mul_add_mul(self, y: &Self, z: Self, w: GaussianRational) -> Self {
        self.mul_add_mul_gaussian_rational_round_val_ref_val_val(y, z, w, Nearest, Nearest)
            .0
    }
}

impl MulAddMul<&Self, Self, &GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`]. `self` and `z` are taken by value and `y` and
    /// `w` by reference. Both parts of the result have the maximum of the precisions of all the
    /// parts of `self`, `y`, and `z`, and are rounded, only once, to the nearest values of that
    /// precision.
    ///
    /// $$
    /// f(x,y,z,w) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec`]. If
    /// you want both of these things, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(
    ///     x.mul_add_mul(&y, z, &w).to_string(),
    ///     "9.732685328-4.286105454i"
    /// );
    /// ```
    #[inline]
    fn mul_add_mul(self, y: &Self, z: Self, w: &GaussianRational) -> Self {
        self.mul_add_mul_gaussian_rational_round_val_ref_val_ref(y, z, w, Nearest, Nearest)
            .0
    }
}

impl MulAddMul<&Self, &Self, GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`]. `self` and `w` are taken by value and `y` and
    /// `z` by reference. Both parts of the result have the maximum of the precisions of all the
    /// parts of `self`, `y`, and `z`, and are rounded, only once, to the nearest values of that
    /// precision.
    ///
    /// $$
    /// f(x,y,z,w) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec`]. If
    /// you want both of these things, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(
    ///     x.mul_add_mul(&y, &z, w).to_string(),
    ///     "9.732685328-4.286105454i"
    /// );
    /// ```
    #[inline]
    fn mul_add_mul(self, y: &Self, z: &Self, w: GaussianRational) -> Self {
        self.mul_add_mul_gaussian_rational_round_val_ref_ref_val(y, z, w, Nearest, Nearest)
            .0
    }
}

impl MulAddMul<&Self, &Self, &GaussianRational> for ComplexFloat {
    type Output = Self;

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`]. `self` is taken by value, and `y`, `z`, and `w`
    /// by reference. Both parts of the result have the maximum of the precisions of all the parts
    /// of `self`, `y`, and `z`, and are rounded, only once, to the nearest values of that
    /// precision.
    ///
    /// $$
    /// f(x,y,z,w) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec`]. If
    /// you want both of these things, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(
    ///     x.mul_add_mul(&y, &z, &w).to_string(),
    ///     "9.732685328-4.286105454i"
    /// );
    /// ```
    #[inline]
    fn mul_add_mul(self, y: &Self, z: &Self, w: &GaussianRational) -> Self {
        self.mul_add_mul_gaussian_rational_round_val_ref_ref_ref(y, z, w, Nearest, Nearest)
            .0
    }
}

impl MulAddMul<&ComplexFloat, &ComplexFloat, &GaussianRational> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes the sum of the product of two [`ComplexFloat`]s and the product of a
    /// [`ComplexFloat`] and a [`GaussianRational`]. All four are taken by reference. Both parts of
    /// the result have the maximum of the precisions of all the parts of `self`, `y`, and `z`, and
    /// are rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// f(x,y,z,w) = xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round`] instead. If you want to specify the
    /// output precisions, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec`]. If
    /// you want both of these things, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMul;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// assert_eq!(
    ///     (&x).mul_add_mul(&y, &z, &w).to_string(),
    ///     "9.732685328-4.286105454i"
    /// );
    /// ```
    #[inline]
    fn mul_add_mul(self, y: &ComplexFloat, z: &ComplexFloat, w: &GaussianRational) -> ComplexFloat {
        self.mul_add_mul_gaussian_rational_round_ref_ref_ref_ref(y, z, w, Nearest, Nearest)
            .0
    }
}

impl MulAddMulAssign<Self, Self, GaussianRational> for ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place. `y`, `z`, and `w` are taken by value. Both parts of the
    /// result have the maximum of the precisions of all the parts of `self`, `y`, and `z`, and are
    /// rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`] instead. If you want to specify
    /// the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMulAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// x.mul_add_mul_assign(y, z, w);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// ```
    #[inline]
    fn mul_add_mul_assign(&mut self, y: Self, z: Self, w: GaussianRational) {
        self.mul_add_mul_gaussian_rational_round_assign(y, z, w, Nearest, Nearest);
    }
}

impl MulAddMulAssign<Self, Self, &GaussianRational> for ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place. `y` and `z` are taken by value and `w` by reference. Both
    /// parts of the result have the maximum of the precisions of all the parts of `self`, `y`, and
    /// `z`, and are rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`] instead. If you want to specify
    /// the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMulAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// x.mul_add_mul_assign(y, z, &w);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// ```
    #[inline]
    fn mul_add_mul_assign(&mut self, y: Self, z: Self, w: &GaussianRational) {
        self.mul_add_mul_gaussian_rational_round_assign_val_val_ref(y, z, w, Nearest, Nearest);
    }
}

impl MulAddMulAssign<Self, &Self, GaussianRational> for ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place. `y` and `w` are taken by value and `z` by reference. Both
    /// parts of the result have the maximum of the precisions of all the parts of `self`, `y`, and
    /// `z`, and are rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`] instead. If you want to specify
    /// the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMulAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// x.mul_add_mul_assign(y, &z, w);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// ```
    #[inline]
    fn mul_add_mul_assign(&mut self, y: Self, z: &Self, w: GaussianRational) {
        self.mul_add_mul_gaussian_rational_round_assign_val_ref_val(y, z, w, Nearest, Nearest);
    }
}

impl MulAddMulAssign<Self, &Self, &GaussianRational> for ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place. `y` is taken by value and `z` and `w` by reference. Both
    /// parts of the result have the maximum of the precisions of all the parts of `self`, `y`, and
    /// `z`, and are rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`] instead. If you want to specify
    /// the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMulAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// x.mul_add_mul_assign(y, &z, &w);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// ```
    #[inline]
    fn mul_add_mul_assign(&mut self, y: Self, z: &Self, w: &GaussianRational) {
        self.mul_add_mul_gaussian_rational_round_assign_val_ref_ref(y, z, w, Nearest, Nearest);
    }
}

impl MulAddMulAssign<&Self, Self, GaussianRational> for ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place. `z` and `w` are taken by value and `y` by reference. Both
    /// parts of the result have the maximum of the precisions of all the parts of `self`, `y`, and
    /// `z`, and are rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`] instead. If you want to specify
    /// the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMulAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// x.mul_add_mul_assign(&y, z, w);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// ```
    #[inline]
    fn mul_add_mul_assign(&mut self, y: &Self, z: Self, w: GaussianRational) {
        self.mul_add_mul_gaussian_rational_round_assign_ref_val_val(y, z, w, Nearest, Nearest);
    }
}

impl MulAddMulAssign<&Self, Self, &GaussianRational> for ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place. `z` is taken by value and `y` and `w` by reference. Both
    /// parts of the result have the maximum of the precisions of all the parts of `self`, `y`, and
    /// `z`, and are rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`] instead. If you want to specify
    /// the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMulAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// x.mul_add_mul_assign(&y, z, &w);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// ```
    #[inline]
    fn mul_add_mul_assign(&mut self, y: &Self, z: Self, w: &GaussianRational) {
        self.mul_add_mul_gaussian_rational_round_assign_ref_val_ref(y, z, w, Nearest, Nearest);
    }
}

impl MulAddMulAssign<&Self, &Self, GaussianRational> for ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place. `w` is taken by value and `y` and `z` by reference. Both
    /// parts of the result have the maximum of the precisions of all the parts of `self`, `y`, and
    /// `z`, and are rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`] instead. If you want to specify
    /// the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMulAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// x.mul_add_mul_assign(&y, &z, w);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// ```
    #[inline]
    fn mul_add_mul_assign(&mut self, y: &Self, z: &Self, w: GaussianRational) {
        self.mul_add_mul_gaussian_rational_round_assign_ref_ref_val(y, z, w, Nearest, Nearest);
    }
}

impl MulAddMulAssign<&Self, &Self, &GaussianRational> for ComplexFloat {
    /// Multiplies a [`ComplexFloat`] by another and adds the product of a [`ComplexFloat`] and a
    /// [`GaussianRational`], in place. `y`, `z`, and `w` are taken by reference. Both parts of the
    /// result have the maximum of the precisions of all the parts of `self`, `y`, and `z`, and are
    /// rounded, only once, to the nearest values of that precision.
    ///
    /// $$
    /// x \gets xy+zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy+zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy+zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy+zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy+zw)$ and $p_i$ in place of $\Re(xy+zw)$
    ///   and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round`] for the special cases,
    /// overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_round_assign`] instead. If you want to specify
    /// the output precisions, consider using
    /// [`ComplexFloat::mul_add_mul_gaussian_rational_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::mul_add_mul_gaussian_rational_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulAddMulAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = GaussianRational::from_str("-2/3+5i/7").unwrap();
    /// x.mul_add_mul_assign(&y, &z, &w);
    /// assert_eq!(x.to_string(), "9.732685328-4.286105454i");
    /// ```
    #[inline]
    fn mul_add_mul_assign(&mut self, y: &Self, z: &Self, w: &GaussianRational) {
        self.mul_add_mul_gaussian_rational_round_assign_ref_ref_ref(y, z, w, Nearest, Nearest);
    }
}
