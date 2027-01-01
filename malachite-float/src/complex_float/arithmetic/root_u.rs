// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::arithmetic::pow::{ComplexOperand, pow_helper};
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::{Root, RootAssign};
use malachite_base::num::basic::traits::{NaN, One};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// The principal value of z^(1 / n)
pub(crate) fn root_helper(
    z: &ComplexOperand,
    n: Integer,
    (prec_re, prec_im): (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    if n == 0u32 {
        return (
            ComplexFloat {
                real: Float::NAN,
                imaginary: Float::NAN,
            },
            Equal,
            Equal,
        );
    }
    let exponent = GaussianRational::from(Rational::from_integers(Integer::ONE, n));
    pow_helper(
        z,
        &ComplexOperand::Rational(&exponent),
        (prec_re, prec_im),
        rms,
    )
}

impl ComplexFloat {
    /// Takes the principal $n$th root of a [`ComplexFloat`], where $n$ is a [`u64`], rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded root are less
    /// than, equal to, or greater than those of the exact root. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = x^{1/n}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^{1/n})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(x^{1/n})|\rfloor-p_r+1}$.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(x^{1/n})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^{1/n})$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^{1/n})$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, even if the parts of $x$ have very different sizes.
    ///
    /// If $x=re^{it}$ with $t\in(-\pi,\pi]$, the root is $r^{1/n}e^{it/n}$. As a function of $x$,
    /// its branch cut is the negative real axis (if $n>1$). If $x$ is on the branch cut, the sign
    /// of its zero imaginary part determines the side: $\sqrt[3]{-8\pm0.0i}=1\pm\sqrt3i$. The [real
    /// function](crate::Float::root_u_prec_round) gives the root -2 instead.
    ///
    /// Special cases:
    /// - $f(x,0)=\text{NaN}+\text{NaN}i$ for any $x$
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$
    /// - If $x$ is infinite or zero, let $t$ be its argument, with the special cases of
    ///   [`ComplexFloat::arg_prec_round`]. The parts of $f(x,n)$ are infinities or zeros, like $x$,
    ///   with the signs of $\cos(t/n)$ and $\sin(t/n)$, but a part is zero if its cosine or sine is
    ///
    /// If the real or the imaginary part of the root is zero because $\cos(t/n)$ or $\sin(t/n)$ is,
    /// its sign doesn't depend on the rounding mode. It is the sign that the part would have if a
    /// zero part of $x$, or a finite part of an infinite $x$, were replaced by a tiny number with
    /// the same sign.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::root_u_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::root_u_round`] instead. If
    /// both of these things are true, consider using [`root`](Root::root) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `n` and of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().root_u_prec_round(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.19-0.64969826i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.root_u_prec_round(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.2390881-0.656i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn root_u_prec_round(
        self,
        n: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        root_helper(
            &ComplexOperand::Float(&self),
            Integer::from(n),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Takes the principal $n$th root of a [`ComplexFloat`], where $n$ is a [`u64`], rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded root are
    /// less than, equal to, or greater than those of the exact root. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = x^{1/n}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^{1/n})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(x^{1/n})|\rfloor-p_r+1}$.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(x^{1/n})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^{1/n})$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^{1/n})$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, even if the parts of $x$ have very different sizes.
    ///
    /// If $x=re^{it}$ with $t\in(-\pi,\pi]$, the root is $r^{1/n}e^{it/n}$. As a function of $x$,
    /// its branch cut is the negative real axis (if $n>1$). If $x$ is on the branch cut, the sign
    /// of its zero imaginary part determines the side: $\sqrt[3]{-8\pm0.0i}=1\pm\sqrt3i$. The [real
    /// function](crate::Float::root_u_prec_round) gives the root -2 instead.
    ///
    /// Special cases:
    /// - $f(x,0)=\text{NaN}+\text{NaN}i$ for any $x$
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$
    /// - If $x$ is infinite or zero, let $t$ be its argument, with the special cases of
    ///   [`ComplexFloat::arg_prec_round`]. The parts of $f(x,n)$ are infinities or zeros, like $x$,
    ///   with the signs of $\cos(t/n)$ and $\sin(t/n)$, but a part is zero if its cosine or sine is
    ///
    /// If the real or the imaginary part of the root is zero because $\cos(t/n)$ or $\sin(t/n)$ is,
    /// its sign doesn't depend on the rounding mode. It is the sign that the part would have if a
    /// zero part of $x$, or a finite part of an infinite $x$, were replaced by a tiny number with
    /// the same sign.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::root_u_prec_ref`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::root_u_round_ref`]
    /// instead. If both of these things are true, consider using [`root`](Root::root) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `n` and of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.root_u_prec_round_ref(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.19-0.64969826i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.root_u_prec_round_ref(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.2390881-0.656i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn root_u_prec_round_ref(
        &self,
        n: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        root_helper(
            &ComplexOperand::Float(self),
            Integer::from(n),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Takes the principal $n$th root of a [`ComplexFloat`] in place, where $n$ is a [`u64`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded root are less than, equal to, or greater
    /// than those of the exact root. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^{1/n}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^{1/n})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(x^{1/n})|\rfloor-p_r+1}$.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(x^{1/n})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^{1/n})$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^{1/n})$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::root_u_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::root_u_prec_assign`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`ComplexFloat::root_u_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`root_assign`](RootAssign::root_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `n` and of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.root_u_prec_round_assign(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.19-0.64969826i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.root_u_prec_round_assign(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.2390881-0.656i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn root_u_prec_round_assign(
        &mut self,
        n: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = root_helper(
            &ComplexOperand::Float(self),
            Integer::from(n),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Takes the principal $n$th root of a [`ComplexFloat`], where $n$ is a [`u64`], rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded root are less than, equal to, or greater than those of the exact root. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the root is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = x^{1/n}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^{1/n})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^{1/n})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^{1/n})$ and $p_i$ in place of
    ///   $\Re(x^{1/n})$ and $p_r$.
    ///
    /// See [`ComplexFloat::root_u_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::root_u_prec_round`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`root`](Root::root) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `n` and of the parts of `self`.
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
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().root_u_prec(3, 5, 20);
    /// assert_eq!(z.to_string(), "1.25-0.64969826i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.root_u_prec(3, 20, 5);
    /// assert_eq!(z.to_string(), "1.2390881-0.656i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn root_u_prec(self, n: u64, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        root_helper(
            &ComplexOperand::Float(&self),
            Integer::from(n),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Takes the principal $n$th root of a [`ComplexFloat`], where $n$ is a [`u64`], rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded root are less than, equal to, or greater than those of the exact root. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the root is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = x^{1/n}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^{1/n})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^{1/n})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^{1/n})$ and $p_i$ in place of
    ///   $\Re(x^{1/n})$ and $p_r$.
    ///
    /// See [`ComplexFloat::root_u_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::root_u_prec_round_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using [`root`](Root::root)
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `n` and of the parts of `self`.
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
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.root_u_prec_ref(3, 5, 20);
    /// assert_eq!(z.to_string(), "1.25-0.64969826i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.root_u_prec_ref(3, 20, 5);
    /// assert_eq!(z.to_string(), "1.2390881-0.656i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn root_u_prec_ref(
        &self,
        n: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        root_helper(
            &ComplexOperand::Float(self),
            Integer::from(n),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Takes the principal $n$th root of a [`ComplexFloat`] in place, where $n$ is a [`u64`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded root are less than, equal to,
    /// or greater than those of the exact root. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of the root is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^{1/n}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^{1/n})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^{1/n})|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^{1/n})$ and $p_i$ in place of
    ///   $\Re(x^{1/n})$ and $p_r$.
    ///
    /// See [`ComplexFloat::root_u_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::root_u_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`root_assign`](RootAssign::root_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `n` and of the parts of `self`.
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
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.root_u_prec_assign(3, 5, 20);
    /// assert_eq!(x.to_string(), "1.25-0.64969826i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.root_u_prec_assign(3, 20, 5);
    /// assert_eq!(x.to_string(), "1.2390881-0.656i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn root_u_prec_assign(
        &mut self,
        n: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = root_helper(
            &ComplexOperand::Float(self),
            Integer::from(n),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Takes the principal $n$th root of a [`ComplexFloat`], where $n$ is a [`u64`], rounding the
    /// real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded root are less than, equal to, or greater than
    /// those of the exact root. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m_r,m_i) = x^{1/n}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^{1/n})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(x^{1/n})|\rfloor-p+1}$.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(x^{1/n})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^{1/n})$ and $m_i$ in place of
    ///   $\Re(x^{1/n})$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::root_u_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::root_u_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`root`](Root::root) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of `n` and of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().root_u_round(3, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.239088371-0.6496986523i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.root_u_round(3, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.239088386-0.6496986598i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn root_u_round(
        self,
        n: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        root_helper(
            &ComplexOperand::Float(&self),
            Integer::from(n),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Takes the principal $n$th root of a [`ComplexFloat`], where $n$ is a [`u64`], rounding the
    /// real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded root are less than, equal to, or greater
    /// than those of the exact root. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m_r,m_i) = x^{1/n}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^{1/n})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(x^{1/n})|\rfloor-p+1}$.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(x^{1/n})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^{1/n})$ and $m_i$ in place of
    ///   $\Re(x^{1/n})$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::root_u_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::root_u_prec_round_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`root`](Root::root) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of `n` and of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.root_u_round_ref(3, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.239088371-0.6496986523i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.root_u_round_ref(3, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.239088386-0.6496986598i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn root_u_round_ref(
        &self,
        n: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        root_helper(
            &ComplexOperand::Float(self),
            Integer::from(n),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Takes the principal $n$th root of a [`ComplexFloat`] in place, where $n$ is a [`u64`],
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// root are less than, equal to, or greater than those of the exact root. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^{1/n}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^{1/n})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(x^{1/n})|\rfloor-p+1}$.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(x^{1/n})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^{1/n})$ and $m_i$ in place of
    ///   $\Re(x^{1/n})$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::root_u_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::root_u_prec_round_assign`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`root_assign`](RootAssign::root_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of `n` and of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.root_u_round_assign(3, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.239088371-0.6496986523i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.root_u_round_assign(3, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.239088386-0.6496986598i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn root_u_round_assign(
        &mut self,
        n: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = root_helper(
            &ComplexOperand::Float(self),
            Integer::from(n),
            (prec, prec),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }
}

impl Root<u64> for ComplexFloat {
    type Output = Self;

    /// Takes the principal $n$th root of a [`ComplexFloat`], where $n$ is a [`u64`], rounding both
    /// parts of the result to the nearest value. The [`ComplexFloat`] is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the root is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = x^{1/n}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^{1/n})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^{1/n})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^{1/n})$ in place of $\Re(x^{1/n})$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::root_u_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::root_u_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::root_u_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::root_u_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of `n` and of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Root;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .root(3u64)
    ///         .to_string(),
    ///     "1.239088386-0.6496986598i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-8.000")
    ///         .unwrap()
    ///         .root(3u64)
    ///         .to_string(),
    ///     "1.0+2.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i")
    ///         .unwrap()
    ///         .root(3u64)
    ///         .to_string(),
    ///     "1.0+0.50i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .root(3u64)
    ///         .to_string(),
    ///     "Infinity+Infinity*i"
    /// );
    /// ```
    #[inline]
    fn root(self, n: u64) -> Self {
        self.root_u_round(n, Nearest, Nearest).0
    }
}

impl Root<u64> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Takes the principal $n$th root of a [`ComplexFloat`], where $n$ is a [`u64`], rounding both
    /// parts of the result to the nearest value. The [`ComplexFloat`] is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the root is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = x^{1/n}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^{1/n})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^{1/n})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^{1/n})$ in place of $\Re(x^{1/n})$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::root_u_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::root_u_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::root_u_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::root_u_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of `n` and of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Root;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .root(3u64)
    ///         .to_string(),
    ///     "1.239088386-0.6496986598i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-8.000").unwrap())
    ///         .root(3u64)
    ///         .to_string(),
    ///     "1.0+2.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .root(3u64)
    ///         .to_string(),
    ///     "1.0+0.50i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .root(3u64)
    ///         .to_string(),
    ///     "Infinity+Infinity*i"
    /// );
    /// ```
    #[inline]
    fn root(self, n: u64) -> ComplexFloat {
        self.root_u_round_ref(n, Nearest, Nearest).0
    }
}

impl RootAssign<u64> for ComplexFloat {
    /// Takes the principal $n$th root of a [`ComplexFloat`] in place, where $n$ is a [`u64`],
    /// rounding both parts of the result to the nearest value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the root is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^{1/n}+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^{1/n})$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(x^{1/n})$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^{1/n})|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^{1/n})$ in place of $\Re(x^{1/n})$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::root_u_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::root_u_round_assign`] instead. If you want to specify the output precisions,
    /// consider using [`ComplexFloat::root_u_prec_assign`]. If you want both of these things,
    /// consider using [`ComplexFloat::root_u_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of `n` and of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::RootAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.root_assign(3u64);
    /// assert_eq!(x.to_string(), "1.239088386-0.6496986598i");
    /// ```
    #[inline]
    fn root_assign(&mut self, n: u64) {
        self.root_u_round_assign(n, Nearest, Nearest);
    }
}
