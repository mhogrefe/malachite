// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::mul::{
    complex_big_exponent_float_mantissa, round_scaled_gaussian_integer,
};
use crate::complex_big_exponent_float::arithmetic::pow_integer::{
    pow_by_squaring, pow_integer_helper,
};
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::{MulIPow, Pow, PowAssign};
use malachite_base::num::basic::traits::One;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

// z^n, exactly
fn pow_exact(z: &ComplexBigExponentFloat, n: u64) -> ComplexBigExponentFloat {
    let is_nonzero_and_finite = |x: &BigExponentFloat| x.is_finite() && *x != 0u32;
    match (
        is_nonzero_and_finite(&z.real),
        is_nonzero_and_finite(&z.imaginary),
    ) {
        _ if n == 0 => ComplexBigExponentFloat::ONE,
        (true, true) => {
            if let Some((z, e)) = complex_big_exponent_float_mantissa(z, 0) {
                let e = e * Integer::from(n);
                round_scaled_gaussian_integer(z.pow(n), &e, (None, None)).0
            } else {
                pow_by_squaring(z, &Natural::from(n), |x, y| x * y)
            }
        }
        (true, false) if z.imaginary == 0u32 => ComplexBigExponentFloat::from((&z.real).pow(n)),
        (false, true) if z.real == 0u32 => {
            ComplexBigExponentFloat::from((&z.imaginary).pow(n)).mul_i_pow(n)
        }
        // The power is zero, infinite, or NaN.
        _ => pow_integer_helper(z, &Integer::from(n), (1, 1), (Nearest, Nearest)).0,
    }
}

impl ComplexBigExponentFloat {
    /// Raises a [`ComplexBigExponentFloat`] to the power of a [`u64`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^n)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, even if the parts of $x$ have very different sizes.
    ///
    /// Special cases:
    /// - $f(x,0)=1$ for any $x$, even if a part of $x$ is NaN
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$ if $n>0$
    /// - If $x$ is infinite, let $t$ be its argument, with the special cases of
    ///   [`ComplexBigExponentFloat::arg_prec_round`]. If $n>0$, the parts of $f(x,n)$ are
    ///   infinities with the signs of $\cos(nt)$ and $\sin(nt)$, but a part is zero if its cosine
    ///   or sine is
    /// - $f(0,n)=0$ if $n>0$
    ///
    /// The powers of an infinite $x$ depend only on its argument, so $(\infty+i)^2=\infty$, while
    /// [`ComplexBigExponentFloat::square_prec_round`] multiplies the parts and gives $\infty+\infty
    /// i$.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_u_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    ///
    /// let (z, o_re, o_im) = x.clone().pow_u_prec_round(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-7.50+19.17944i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_u_prec_round(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-7.352020+19.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_u_prec_round(
        self,
        n: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_integer_helper(&self, &Integer::from(n), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a [`u64`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded power are
    /// less than, equal to, or greater than those of the exact power. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^n)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, even if the parts of $x$ have very different sizes.
    ///
    /// Special cases:
    /// - $f(x,0)=1$ for any $x$, even if a part of $x$ is NaN
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$ if $n>0$
    /// - If $x$ is infinite, let $t$ be its argument, with the special cases of
    ///   [`ComplexBigExponentFloat::arg_prec_round`]. If $n>0$, the parts of $f(x,n)$ are
    ///   infinities with the signs of $\cos(nt)$ and $\sin(nt)$, but a part is zero if its cosine
    ///   or sine is
    /// - $f(0,n)=0$ if $n>0$
    ///
    /// The powers of an infinite $x$ depend only on its argument, so $(\infty+i)^2=\infty$, while
    /// [`ComplexBigExponentFloat::square_prec_round`] multiplies the parts and gives $\infty+\infty
    /// i$.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_u_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    ///
    /// let (z, o_re, o_im) = x.pow_u_prec_round_ref(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-7.50+19.17944i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_u_prec_round_ref(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-7.352020+19.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_u_prec_round_ref(
        &self,
        n: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_integer_helper(self, &Integer::from(n), (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a [`u64`] in place, rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded power are less than, equal to, or greater than those of the
    /// exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^n)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::pow_u_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_u_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_u_prec_round_assign(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-7.50+19.17944i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_u_prec_round_assign(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-7.352020+19.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_u_prec_round_assign(
        &mut self,
        n: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) =
            pow_integer_helper(self, &Integer::from(n), (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a [`u64`], rounding the real part of
    /// the result to the nearest value with `prec_re` bits, and the imaginary part to the nearest
    /// value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $p_i$ in place of $\Re(x^n)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::pow_u_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_u_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    ///
    /// let (z, o_re, o_im) = x.clone().pow_u_prec(3, 5, 20);
    /// assert_eq!(z.to_string(), "-7.25+19.17944i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_u_prec(3, 20, 5);
    /// assert_eq!(z.to_string(), "-7.352020+19.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_u_prec(self, n: u64, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        pow_integer_helper(
            &self,
            &Integer::from(n),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a [`u64`], rounding the real part of
    /// the result to the nearest value with `prec_re` bits, and the imaginary part to the nearest
    /// value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $p_i$ in place of $\Re(x^n)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::pow_u_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_u_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    ///
    /// let (z, o_re, o_im) = x.pow_u_prec_ref(3, 5, 20);
    /// assert_eq!(z.to_string(), "-7.25+19.17944i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_u_prec_ref(3, 20, 5);
    /// assert_eq!(z.to_string(), "-7.352020+19.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_u_prec_ref(&self, n: u64, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        pow_integer_helper(
            self,
            &Integer::from(n),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of a [`u64`] in place, rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded power are less than, equal to, or greater than those
    /// of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $p_i$ in place of $\Re(x^n)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::pow_u_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_u_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_u_prec_assign(3, 5, 20);
    /// assert_eq!(x.to_string(), "-7.25+19.17944i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_u_prec_assign(3, 20, 5);
    /// assert_eq!(x.to_string(), "-7.352020+19.0i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_u_prec_assign(
        &mut self,
        n: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_integer_helper(
            self,
            &Integer::from(n),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }
}

impl Pow<u64> for ComplexBigExponentFloat {
    type Output = Self;

    /// Raises a [`ComplexBigExponentFloat`] to the power of a [`u64`], taking the
    /// [`ComplexBigExponentFloat`] by value. The power is exact.
    ///
    /// $$
    /// f(x,n) = x^n.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::pow_u_prec_round`] for the special cases.
    ///
    /// If the exponents of the parts of `self` are very different, the power may need a lot of
    /// memory. To avoid that, use [`ComplexBigExponentFloat::pow_u_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(nm \log (nm) \log\log (nm))$
    ///
    /// $M(n, m) = O(nm \log (nm))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the number of bits between the highest
    /// and the lowest bit of the parts of `self`, and $m$ is `n`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .pow(3)
    ///         .to_string(),
    ///     "-7.3520188287085944919060065+19.179442506421513267439846i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("3.000")
    ///         .unwrap()
    ///         .pow(3)
    ///         .to_string(),
    ///     "27.0"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.000i")
    ///         .unwrap()
    ///         .pow(3)
    ///         .to_string(),
    ///     "-1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .pow(3)
    ///         .to_string(),
    ///     "-Infinity"
    /// );
    /// ```
    #[inline]
    fn pow(self, n: u64) -> Self {
        pow_exact(&self, n)
    }
}

impl Pow<u64> for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Raises a [`ComplexBigExponentFloat`] to the power of a [`u64`], taking the
    /// [`ComplexBigExponentFloat`] by reference. The power is exact.
    ///
    /// $$
    /// f(x,n) = x^n.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::pow_u_prec_round`] for the special cases.
    ///
    /// If the exponents of the parts of `self` are very different, the power may need a lot of
    /// memory. To avoid that, use [`ComplexBigExponentFloat::pow_u_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(nm \log (nm) \log\log (nm))$
    ///
    /// $M(n, m) = O(nm \log (nm))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the number of bits between the highest
    /// and the lowest bit of the parts of `self`, and $m$ is `n`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .pow(3)
    ///         .to_string(),
    ///     "-7.3520188287085944919060065+19.179442506421513267439846i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("3.000").unwrap())
    ///         .pow(3)
    ///         .to_string(),
    ///     "27.0"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.000i").unwrap())
    ///         .pow(3)
    ///         .to_string(),
    ///     "-1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .pow(3)
    ///         .to_string(),
    ///     "-Infinity"
    /// );
    /// ```
    #[inline]
    fn pow(self, n: u64) -> ComplexBigExponentFloat {
        pow_exact(self, n)
    }
}

impl PowAssign<u64> for ComplexBigExponentFloat {
    /// Raises a [`ComplexBigExponentFloat`] to the power of a [`u64`] in place. The power is exact.
    ///
    /// $$
    /// x \gets x^n.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::pow_u_prec_round`] for the special cases.
    ///
    /// If the exponents of the parts of `self` are very different, the power may need a lot of
    /// memory. To avoid that, use [`ComplexBigExponentFloat::pow_u_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(nm \log (nm) \log\log (nm))$
    ///
    /// $M(n, m) = O(nm \log (nm))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the number of bits between the highest
    /// and the lowest bit of the parts of `self`, and $m$ is `n`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::PowAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.pow_assign(3);
    /// assert_eq!(
    ///     x.to_string(),
    ///     "-7.3520188287085944919060065+19.179442506421513267439846i"
    /// );
    /// ```
    #[inline]
    fn pow_assign(&mut self, n: u64) {
        *self = pow_exact(self, n);
    }
}
