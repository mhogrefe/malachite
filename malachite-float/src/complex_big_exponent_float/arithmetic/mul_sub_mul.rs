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
use malachite_base::num::arithmetic::traits::{MulSubMul, MulSubMulAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn mul_sub_mul_helper(
    x: &ComplexBigExponentFloat,
    y: &ComplexBigExponentFloat,
    z: &ComplexBigExponentFloat,
    w: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    // (a + bi)(c + di) - (e + fi)(g + hi) = (ac - bd - eg + fh) + (ad + bc - eh - fg)i
    let (a, b) = (&x.real, &x.imaginary);
    let (c, d) = (&y.real, &y.imaginary);
    let (e, f) = (&z.real, &z.imaginary);
    let (g, h) = (&w.real, &w.imaginary);
    let (real, o_re) = sum_helper(
        [&(a * c), &-(b * d), &-(e * g), &(f * h)].into_iter(),
        prec_re,
        rm_re,
    );
    let (imaginary, o_im) = sum_helper(
        [&(a * d), &(b * c), &-(e * h), &-(f * g)].into_iter(),
        prec_im,
        rm_im,
    );
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

fn mul_sub_mul_exact(
    x: &ComplexBigExponentFloat,
    y: &ComplexBigExponentFloat,
    z: &ComplexBigExponentFloat,
    w: &ComplexBigExponentFloat,
) -> ComplexBigExponentFloat {
    let (a, b) = (&x.real, &x.imaginary);
    let (c, d) = (&y.real, &y.imaginary);
    let (e, f) = (&z.real, &z.imaginary);
    let (g, h) = (&w.real, &w.imaginary);
    ComplexBigExponentFloat {
        real: a * c - b * d - e * g + f * h,
        imaginary: a * d + b * c - e * h - f * g,
    }
}

impl ComplexBigExponentFloat {
    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. All four are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x.clone().mul_sub_mul_prec_round(
    ///     y.clone(),
    ///     z.clone(),
    ///     w.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(r.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) = x.mul_sub_mul_prec_round(y, z, w, 20, 5, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_round(
        self,
        y: Self,
        z: Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, &y, &z, &w, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. `self`, `y`, and `z` are taken by value, and
    /// `w` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x.clone().mul_sub_mul_prec_round_val_val_val_ref(
    ///     y.clone(),
    ///     z.clone(),
    ///     &w,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(r.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_val_val_val_ref(y, z, &w, 20, 5, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_round_val_val_val_ref(
        self,
        y: Self,
        z: Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, &y, &z, w, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. `self`, `y`, and `w` are taken by value, and
    /// `z` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x.clone().mul_sub_mul_prec_round_val_val_ref_val(
    ///     y.clone(),
    ///     &z,
    ///     w.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(r.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_val_val_ref_val(y, &z, w, 20, 5, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_round_val_val_ref_val(
        self,
        y: Self,
        z: &Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, &y, z, &w, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. `self` and `y` are taken by value and `z` and
    /// `w` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x.clone().mul_sub_mul_prec_round_val_val_ref_ref(
    ///     y.clone(),
    ///     &z,
    ///     &w,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(r.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_val_val_ref_ref(y, &z, &w, 20, 5, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_round_val_val_ref_ref(
        self,
        y: Self,
        z: &Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, &y, z, w, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. `self`, `z`, and `w` are taken by value, and
    /// `y` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x.clone().mul_sub_mul_prec_round_val_ref_val_val(
    ///     &y,
    ///     z.clone(),
    ///     w.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(r.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_val_ref_val_val(&y, z, w, 20, 5, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_round_val_ref_val_val(
        self,
        y: &Self,
        z: Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, y, &z, &w, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. `self` and `z` are taken by value and `y` and
    /// `w` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x.clone().mul_sub_mul_prec_round_val_ref_val_ref(
    ///     &y,
    ///     z.clone(),
    ///     &w,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(r.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_val_ref_val_ref(&y, z, &w, 20, 5, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_round_val_ref_val_ref(
        self,
        y: &Self,
        z: Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, y, &z, w, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. `self` and `w` are taken by value and `y` and
    /// `z` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x.clone().mul_sub_mul_prec_round_val_ref_ref_val(
    ///     &y,
    ///     &z,
    ///     w.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(r.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_val_ref_ref_val(&y, &z, w, 20, 5, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_round_val_ref_ref_val(
        self,
        y: &Self,
        z: &Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, y, z, &w, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. `self` is taken by value, and `y`, `z`, and
    /// `w` by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_sub_mul_prec_round_val_ref_ref_ref(&y, &z, &w, 5, 20, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_val_ref_ref_ref(&y, &z, &w, 20, 5, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_round_val_ref_ref_ref(
        self,
        y: &Self,
        z: &Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, y, z, w, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. All four are taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i,m_r,m_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, 5, 20, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (r, o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_ref_ref_ref_ref(&y, &z, &w, 20, 5, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn mul_sub_mul_prec_round_ref_ref_ref_ref(
        &self,
        y: &Self,
        z: &Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(self, y, z, w, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. `y`, `z`, and `w` are taken by value.
    /// Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_assign(y.clone(), z.clone(), w.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_round_assign(y, z, w, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_round_assign(
        &mut self,
        y: Self,
        z: Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, &y, &z, &w, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. `y` and `z` are taken by value and
    /// `w` by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_round_assign_val_val_ref(
    ///     y.clone(),
    ///     z.clone(),
    ///     &w,
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_assign_val_val_ref(y, z, &w, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_round_assign_val_val_ref(
        &mut self,
        y: Self,
        z: Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, &y, &z, w, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. `y` and `w` are taken by value and
    /// `z` by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_round_assign_val_ref_val(
    ///     y.clone(),
    ///     &z,
    ///     w.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_assign_val_ref_val(y, &z, w, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_round_assign_val_ref_val(
        &mut self,
        y: Self,
        z: &Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, &y, z, &w, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. `y` is taken by value and `z` and `w`
    /// by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_assign_val_ref_ref(y.clone(), &z, &w, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_assign_val_ref_ref(y, &z, &w, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_round_assign_val_ref_ref(
        &mut self,
        y: Self,
        z: &Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, &y, z, w, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. `z` and `w` are taken by value and
    /// `y` by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_round_assign_ref_val_val(
    ///     &y,
    ///     z.clone(),
    ///     w.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(x.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_assign_ref_val_val(&y, z, w, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_round_assign_ref_val_val(
        &mut self,
        y: &Self,
        z: Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, y, &z, &w, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. `z` is taken by value and `y` and `w`
    /// by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_assign_ref_val_ref(&y, z.clone(), &w, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_assign_ref_val_ref(&y, z, &w, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_round_assign_ref_val_ref(
        &mut self,
        y: &Self,
        z: Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, y, &z, w, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. `w` is taken by value and `y` and `z`
    /// by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded result are less than, equal to, or greater than those of the exact
    /// result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_assign_ref_ref_val(&y, &z, w.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_assign_ref_ref_val(&y, &z, w, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_round_assign_ref_ref_val(
        &mut self,
        y: &Self,
        z: &Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, y, z, &w, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`,
    /// and the imaginary part to `prec_im` bits with `rm_im`. `y`, `z`, and `w` are taken by
    /// reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r+1}$.
    /// - If $\Re(xy-zw)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$, $p_i$, and $m_i$ in place of
    ///   $\Re(xy-zw)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "10.0-2.7460747i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.mul_sub_mul_prec_round_assign_ref_ref_ref(&y, &z, &w, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn mul_sub_mul_prec_round_assign_ref_ref_ref(
        &mut self,
        y: &Self,
        z: &Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = mul_sub_mul_helper(self, y, z, w, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. All four are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_sub_mul_prec(y.clone(), z.clone(), w.clone(), 5, 20);
    /// assert_eq!(r.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (r, o_re, o_im) = x.mul_sub_mul_prec(y, z, w, 20, 5);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec(
        self,
        y: Self,
        z: Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, &y, &z, &w, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. `self`, `y`, and `z` are taken by
    /// value, and `w` by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) =
    ///     x.clone()
    ///         .mul_sub_mul_prec_val_val_val_ref(y.clone(), z.clone(), &w, 5, 20);
    /// assert_eq!(r.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (r, o_re, o_im) = x.mul_sub_mul_prec_val_val_val_ref(y, z, &w, 20, 5);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_val_val_val_ref(
        self,
        y: Self,
        z: Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, &y, &z, w, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. `self`, `y`, and `w` are taken by
    /// value, and `z` by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) =
    ///     x.clone()
    ///         .mul_sub_mul_prec_val_val_ref_val(y.clone(), &z, w.clone(), 5, 20);
    /// assert_eq!(r.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (r, o_re, o_im) = x.mul_sub_mul_prec_val_val_ref_val(y, &z, w, 20, 5);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_val_val_ref_val(
        self,
        y: Self,
        z: &Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, &y, z, &w, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. `self` and `y` are taken by value
    /// and `z` and `w` by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_sub_mul_prec_val_val_ref_ref(y.clone(), &z, &w, 5, 20);
    /// assert_eq!(r.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (r, o_re, o_im) = x.mul_sub_mul_prec_val_val_ref_ref(y, &z, &w, 20, 5);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_val_val_ref_ref(
        self,
        y: Self,
        z: &Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, &y, z, w, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. `self`, `z`, and `w` are taken by
    /// value, and `y` by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) =
    ///     x.clone()
    ///         .mul_sub_mul_prec_val_ref_val_val(&y, z.clone(), w.clone(), 5, 20);
    /// assert_eq!(r.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (r, o_re, o_im) = x.mul_sub_mul_prec_val_ref_val_val(&y, z, w, 20, 5);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_val_ref_val_val(
        self,
        y: &Self,
        z: Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, y, &z, &w, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. `self` and `z` are taken by value
    /// and `y` and `w` by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_sub_mul_prec_val_ref_val_ref(&y, z.clone(), &w, 5, 20);
    /// assert_eq!(r.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (r, o_re, o_im) = x.mul_sub_mul_prec_val_ref_val_ref(&y, z, &w, 20, 5);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_val_ref_val_ref(
        self,
        y: &Self,
        z: Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, y, &z, w, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. `self` and `w` are taken by value
    /// and `y` and `z` by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded result are less than, equal to, or greater than
    /// those of the exact result. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_sub_mul_prec_val_ref_ref_val(&y, &z, w.clone(), 5, 20);
    /// assert_eq!(r.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (r, o_re, o_im) = x.mul_sub_mul_prec_val_ref_ref_val(&y, &z, w, 20, 5);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_val_ref_ref_val(
        self,
        y: &Self,
        z: &Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, y, z, &w, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. `self` is taken by value, and `y`,
    /// `z`, and `w` by reference. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded result are less than, equal to, or greater than those of
    /// the exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x
    ///     .clone()
    ///     .mul_sub_mul_prec_val_ref_ref_ref(&y, &z, &w, 5, 20);
    /// assert_eq!(r.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (r, o_re, o_im) = x.mul_sub_mul_prec_val_ref_ref_ref(&y, &z, &w, 20, 5);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn mul_sub_mul_prec_val_ref_ref_ref(
        self,
        y: &Self,
        z: &Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(&self, y, z, w, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. All four are taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded result are less than, equal to, or greater than those of the exact result. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,z,w,p_r,p_i) = xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let (r, o_re, o_im) = x.mul_sub_mul_prec_ref_ref_ref_ref(&y, &z, &w, 5, 20);
    /// assert_eq!(r.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (r, o_re, o_im) = x.mul_sub_mul_prec_ref_ref_ref_ref(&y, &z, &w, 20, 5);
    /// assert_eq!(r.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn mul_sub_mul_prec_ref_ref_ref_ref(
        &self,
        y: &Self,
        z: &Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        mul_sub_mul_helper(self, y, z, w, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. `y`, `z`, and `w` are taken by
    /// value. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign(y.clone(), z.clone(), w.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign(y, z, w, 20, 5);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_assign(
        &mut self,
        y: Self,
        z: Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, &y, &z, &w, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. `y` and `z` are taken by value
    /// and `w` by reference. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_val_val_ref(y.clone(), z.clone(), &w, 5, 20);
    /// assert_eq!(x.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_val_val_ref(y, z, &w, 20, 5);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_assign_val_val_ref(
        &mut self,
        y: Self,
        z: Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, &y, &z, w, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. `y` and `w` are taken by value
    /// and `z` by reference. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_val_ref_val(y.clone(), &z, w.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_val_ref_val(y, &z, w, 20, 5);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_assign_val_ref_val(
        &mut self,
        y: Self,
        z: &Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, &y, z, &w, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. `y` is taken by value and `z`
    /// and `w` by reference. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_val_ref_ref(y.clone(), &z, &w, 5, 20);
    /// assert_eq!(x.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_val_ref_ref(y, &z, &w, 20, 5);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_assign_val_ref_ref(
        &mut self,
        y: Self,
        z: &Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, &y, z, w, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. `z` and `w` are taken by value
    /// and `y` by reference. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_ref_val_val(&y, z.clone(), w.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_ref_val_val(&y, z, w, 20, 5);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_assign_ref_val_val(
        &mut self,
        y: &Self,
        z: Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, y, &z, &w, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. `z` is taken by value and `y`
    /// and `w` by reference. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_ref_val_ref(&y, z.clone(), &w, 5, 20);
    /// assert_eq!(x.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_ref_val_ref(&y, z, &w, 20, 5);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_assign_ref_val_ref(
        &mut self,
        y: &Self,
        z: Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, y, &z, w, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. `w` is taken by value and `y`
    /// and `z` by reference. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded result are less than, equal to, or greater than those of the
    /// exact result. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_ref_ref_val(&y, &z, w.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_ref_ref_val(&y, &z, w, 20, 5);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn mul_sub_mul_prec_assign_ref_ref_val(
        &mut self,
        y: &Self,
        z: &Self,
        w: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, y, z, &w, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }

    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. `y`, `z`, and `w` are taken by
    /// reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts
    /// of the rounded result are less than, equal to, or greater than those of the exact result.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets xy-zw+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(xy-zw)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(xy-zw)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(xy-zw)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(xy-zw)$ and $p_i$ in place of $\Re(xy-zw)$
    ///   and $p_r$.
    ///
    /// Each part is rounded only once: the products are not rounded. If $x=a+bi$, $y=c+di$,
    /// $z=e+fi$, and $w=g+hi$, the real part is $ac-bd-eg+fh$ and the imaginary part is
    /// $ad+bc-eh-fg$. For each part, special cases are handled as in
    /// [`BigExponentFloat::dot_prec_round`](crate::BigExponentFloat::dot_prec_round). Since
    /// infinite products are not given special treatment, unlike in multiplication, both parts may
    /// be NaN even if an input is infinite.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::mul_sub_mul_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n \log n \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is `max(prec_re,
    /// prec_im)`.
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
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_ref_ref_ref(&y, &z, &w, 5, 20);
    /// assert_eq!(x.to_string(), "10.5-2.746078i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.mul_sub_mul_prec_assign_ref_ref_ref(&y, &z, &w, 20, 5);
    /// assert_eq!(x.to_string(), "10.280258-2.75i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn mul_sub_mul_prec_assign_ref_ref_ref(
        &mut self,
        y: &Self,
        z: &Self,
        w: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            mul_sub_mul_helper(self, y, z, w, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }
}

impl MulSubMul<Self, Self, Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s.
    /// All four are taken by value. The result is exact.
    ///
    /// $$
    /// f(x,y,z,w) = xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// assert_eq!(
    ///     x.mul_sub_mul(y, z, w).to_string(),
    ///     "10.280261642506437-2.7460784241202796i"
    /// );
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: Self, z: Self, w: Self) -> Self {
        mul_sub_mul_exact(&self, &y, &z, &w)
    }
}

impl MulSubMul<Self, Self, &Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s.
    /// `self`, `y`, and `z` are taken by value, and `w` by reference. The result is exact.
    ///
    /// $$
    /// f(x,y,z,w) = xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// assert_eq!(
    ///     x.mul_sub_mul(y, z, &w).to_string(),
    ///     "10.280261642506437-2.7460784241202796i"
    /// );
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: Self, z: Self, w: &Self) -> Self {
        mul_sub_mul_exact(&self, &y, &z, w)
    }
}

impl MulSubMul<Self, &Self, Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s.
    /// `self`, `y`, and `w` are taken by value, and `z` by reference. The result is exact.
    ///
    /// $$
    /// f(x,y,z,w) = xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// assert_eq!(
    ///     x.mul_sub_mul(y, &z, w).to_string(),
    ///     "10.280261642506437-2.7460784241202796i"
    /// );
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: Self, z: &Self, w: Self) -> Self {
        mul_sub_mul_exact(&self, &y, z, &w)
    }
}

impl MulSubMul<Self, &Self, &Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s.
    /// `self` and `y` are taken by value and `z` and `w` by reference. The result is exact.
    ///
    /// $$
    /// f(x,y,z,w) = xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// assert_eq!(
    ///     x.mul_sub_mul(y, &z, &w).to_string(),
    ///     "10.280261642506437-2.7460784241202796i"
    /// );
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: Self, z: &Self, w: &Self) -> Self {
        mul_sub_mul_exact(&self, &y, z, w)
    }
}

impl MulSubMul<&Self, Self, Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s.
    /// `self`, `z`, and `w` are taken by value, and `y` by reference. The result is exact.
    ///
    /// $$
    /// f(x,y,z,w) = xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// assert_eq!(
    ///     x.mul_sub_mul(&y, z, w).to_string(),
    ///     "10.280261642506437-2.7460784241202796i"
    /// );
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: &Self, z: Self, w: Self) -> Self {
        mul_sub_mul_exact(&self, y, &z, &w)
    }
}

impl MulSubMul<&Self, Self, &Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s.
    /// `self` and `z` are taken by value and `y` and `w` by reference. The result is exact.
    ///
    /// $$
    /// f(x,y,z,w) = xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// assert_eq!(
    ///     x.mul_sub_mul(&y, z, &w).to_string(),
    ///     "10.280261642506437-2.7460784241202796i"
    /// );
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: &Self, z: Self, w: &Self) -> Self {
        mul_sub_mul_exact(&self, y, &z, w)
    }
}

impl MulSubMul<&Self, &Self, Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s.
    /// `self` and `w` are taken by value and `y` and `z` by reference. The result is exact.
    ///
    /// $$
    /// f(x,y,z,w) = xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// assert_eq!(
    ///     x.mul_sub_mul(&y, &z, w).to_string(),
    ///     "10.280261642506437-2.7460784241202796i"
    /// );
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: &Self, z: &Self, w: Self) -> Self {
        mul_sub_mul_exact(&self, y, z, &w)
    }
}

impl MulSubMul<&Self, &Self, &Self> for ComplexBigExponentFloat {
    type Output = Self;

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s.
    /// `self` is taken by value, and `y`, `z`, and `w` by reference. The result is exact.
    ///
    /// $$
    /// f(x,y,z,w) = xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// assert_eq!(
    ///     x.mul_sub_mul(&y, &z, &w).to_string(),
    ///     "10.280261642506437-2.7460784241202796i"
    /// );
    /// ```
    #[inline]
    fn mul_sub_mul(self, y: &Self, z: &Self, w: &Self) -> Self {
        mul_sub_mul_exact(&self, y, z, w)
    }
}

impl MulSubMul<&ComplexBigExponentFloat, &ComplexBigExponentFloat, &ComplexBigExponentFloat>
    for &ComplexBigExponentFloat
{
    type Output = ComplexBigExponentFloat;

    /// Computes the difference between the products of two pairs of [`ComplexBigExponentFloat`]s.
    /// All four are taken by reference. The result is exact.
    ///
    /// $$
    /// f(x,y,z,w) = xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMul;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// assert_eq!(
    ///     (&x).mul_sub_mul(&y, &z, &w).to_string(),
    ///     "10.280261642506437-2.7460784241202796i"
    /// );
    /// ```
    #[inline]
    fn mul_sub_mul(
        self,
        y: &ComplexBigExponentFloat,
        z: &ComplexBigExponentFloat,
        w: &ComplexBigExponentFloat,
    ) -> ComplexBigExponentFloat {
        mul_sub_mul_exact(self, y, z, w)
    }
}

impl MulSubMulAssign<Self, Self, Self> for ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place. `y`, `z`, and `w` are taken by value. The result is exact.
    ///
    /// $$
    /// x \gets xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// x.mul_sub_mul_assign(y, z, w);
    /// assert_eq!(x.to_string(), "10.280261642506437-2.7460784241202796i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: Self, z: Self, w: Self) {
        *self = mul_sub_mul_exact(self, &y, &z, &w);
    }
}

impl MulSubMulAssign<Self, Self, &Self> for ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place. `y` and `z` are taken by value and `w` by reference. The result is exact.
    ///
    /// $$
    /// x \gets xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// x.mul_sub_mul_assign(y, z, &w);
    /// assert_eq!(x.to_string(), "10.280261642506437-2.7460784241202796i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: Self, z: Self, w: &Self) {
        *self = mul_sub_mul_exact(self, &y, &z, w);
    }
}

impl MulSubMulAssign<Self, &Self, Self> for ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place. `y` and `w` are taken by value and `z` by reference. The result is exact.
    ///
    /// $$
    /// x \gets xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// x.mul_sub_mul_assign(y, &z, w);
    /// assert_eq!(x.to_string(), "10.280261642506437-2.7460784241202796i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: Self, z: &Self, w: Self) {
        *self = mul_sub_mul_exact(self, &y, z, &w);
    }
}

impl MulSubMulAssign<Self, &Self, &Self> for ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place. `y` is taken by value and `z` and `w` by reference. The result is exact.
    ///
    /// $$
    /// x \gets xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// x.mul_sub_mul_assign(y, &z, &w);
    /// assert_eq!(x.to_string(), "10.280261642506437-2.7460784241202796i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: Self, z: &Self, w: &Self) {
        *self = mul_sub_mul_exact(self, &y, z, w);
    }
}

impl MulSubMulAssign<&Self, Self, Self> for ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place. `z` and `w` are taken by value and `y` by reference. The result is exact.
    ///
    /// $$
    /// x \gets xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// x.mul_sub_mul_assign(&y, z, w);
    /// assert_eq!(x.to_string(), "10.280261642506437-2.7460784241202796i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: &Self, z: Self, w: Self) {
        *self = mul_sub_mul_exact(self, y, &z, &w);
    }
}

impl MulSubMulAssign<&Self, Self, &Self> for ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place. `z` is taken by value and `y` and `w` by reference. The result is exact.
    ///
    /// $$
    /// x \gets xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// x.mul_sub_mul_assign(&y, z, &w);
    /// assert_eq!(x.to_string(), "10.280261642506437-2.7460784241202796i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: &Self, z: Self, w: &Self) {
        *self = mul_sub_mul_exact(self, y, &z, w);
    }
}

impl MulSubMulAssign<&Self, &Self, Self> for ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place. `w` is taken by value and `y` and `z` by reference. The result is exact.
    ///
    /// $$
    /// x \gets xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// x.mul_sub_mul_assign(&y, &z, w);
    /// assert_eq!(x.to_string(), "10.280261642506437-2.7460784241202796i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: &Self, z: &Self, w: Self) {
        *self = mul_sub_mul_exact(self, y, z, &w);
    }
}

impl MulSubMulAssign<&Self, &Self, &Self> for ComplexBigExponentFloat {
    /// Multiplies a [`ComplexBigExponentFloat`] by another and subtracts the product of two more,
    /// in place. `y`, `z`, and `w` are taken by reference. The result is exact.
    ///
    /// $$
    /// x \gets xy-zw.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::mul_sub_mul_prec_round`] for the special cases.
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
    /// significant bits of the parts of `self`, `y`, `z`, and `w`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::MulSubMulAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    /// let z = ComplexBigExponentFloat::from_str("-1.6180340+0.5i").unwrap();
    /// let w = ComplexBigExponentFloat::from_str("0.70710678+0.25i").unwrap();
    /// x.mul_sub_mul_assign(&y, &z, &w);
    /// assert_eq!(x.to_string(), "10.280261642506437-2.7460784241202796i");
    /// ```
    #[inline]
    fn mul_sub_mul_assign(&mut self, y: &Self, z: &Self, w: &Self) {
        *self = mul_sub_mul_exact(self, y, z, w);
    }
}
