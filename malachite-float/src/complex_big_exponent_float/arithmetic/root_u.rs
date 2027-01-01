// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::pow::{PowOperand, pow_helper};
use core::cmp::Ordering::{self, *};
use malachite_base::num::basic::traits::{NaN, One};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// The principal value of z^(1 / n)
pub(crate) fn root_helper(
    z: &PowOperand,
    n: Integer,
    (prec_re, prec_im): (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    if n == 0u32 {
        return (
            ComplexBigExponentFloat {
                real: BigExponentFloat::NAN,
                imaginary: BigExponentFloat::NAN,
            },
            Equal,
            Equal,
        );
    }
    let exponent = GaussianRational::from(Rational::from_integers(Integer::ONE, n));
    pow_helper(
        z,
        &PowOperand::of_gaussian_rational(&exponent),
        (prec_re, prec_im),
        rms,
    )
}

impl ComplexBigExponentFloat {
    /// Takes the principal $n$th root of a [`ComplexBigExponentFloat`], where $n$ is a [`u64`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded root are less than, equal to, or greater than those of the exact root.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// its branch cut is the negative real axis (if $n>1$). In particular,
    /// $\sqrt[3]{-8}=1+\sqrt3i$. The [real function](crate::BigExponentFloat::root_u_prec_round)
    /// gives the root -2 instead.
    ///
    /// Special cases:
    /// - $f(x,0)=\text{NaN}+\text{NaN}i$ for any $x$
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$
    /// - If $x$ is infinite, let $t$ be its argument, with the special cases of
    ///   [`ComplexBigExponentFloat::arg_prec_round`]. The parts of $f(x,n)$ are infinities with the
    ///   signs of $\cos(t/n)$ and $\sin(t/n)$, but a part is zero if its cosine or sine is
    /// - $f(0,n)=0$ if $n>0$
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::root_u_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `n` and of the parts of `self` and of their
    /// exponents.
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
    /// let (z, o_re, o_im) = x.clone().root_u_prec_round(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.19-0.6496983i");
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
            &PowOperand::of_float(&self),
            Integer::from(n),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Takes the principal $n$th root of a [`ComplexBigExponentFloat`], where $n$ is a [`u64`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded root are less than, equal to, or greater than those of the exact root.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// its branch cut is the negative real axis (if $n>1$). In particular,
    /// $\sqrt[3]{-8}=1+\sqrt3i$. The [real function](crate::BigExponentFloat::root_u_prec_round)
    /// gives the root -2 instead.
    ///
    /// Special cases:
    /// - $f(x,0)=\text{NaN}+\text{NaN}i$ for any $x$
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$
    /// - If $x$ is infinite, let $t$ be its argument, with the special cases of
    ///   [`ComplexBigExponentFloat::arg_prec_round`]. The parts of $f(x,n)$ are infinities with the
    ///   signs of $\cos(t/n)$ and $\sin(t/n)$, but a part is zero if its cosine or sine is
    /// - $f(0,n)=0$ if $n>0$
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::root_u_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `n` and of the parts of `self` and of their
    /// exponents.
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
    /// let (z, o_re, o_im) = x.root_u_prec_round_ref(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.19-0.6496983i");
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
            &PowOperand::of_float(self),
            Integer::from(n),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Takes the principal $n$th root of a [`ComplexBigExponentFloat`] in place, where $n$ is a
    /// [`u64`], rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded root are less than, equal to,
    /// or greater than those of the exact root. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::root_u_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::root_u_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `n` and of the parts of `self` and of their
    /// exponents.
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
    /// let (o_re, o_im) = x.root_u_prec_round_assign(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.19-0.6496983i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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
            &PowOperand::of_float(self),
            Integer::from(n),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = z;
        (o_re, o_im)
    }

    /// Takes the principal $n$th root of a [`ComplexBigExponentFloat`], where $n$ is a [`u64`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded root are less than, equal to, or greater than those of the
    /// exact root. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::root_u_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::root_u_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `n` and of the parts of `self` and of their
    /// exponents.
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
    /// let (z, o_re, o_im) = x.clone().root_u_prec(3, 5, 20);
    /// assert_eq!(z.to_string(), "1.2-0.6496983i");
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
            &PowOperand::of_float(&self),
            Integer::from(n),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Takes the principal $n$th root of a [`ComplexBigExponentFloat`], where $n$ is a [`u64`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded root are less than, equal to, or greater than those of the
    /// exact root. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::root_u_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::root_u_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `n` and of the parts of `self` and of their
    /// exponents.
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
    /// let (z, o_re, o_im) = x.root_u_prec_ref(3, 5, 20);
    /// assert_eq!(z.to_string(), "1.2-0.6496983i");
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
            &PowOperand::of_float(self),
            Integer::from(n),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Takes the principal $n$th root of a [`ComplexBigExponentFloat`] in place, where $n$ is a
    /// [`u64`], rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are returned,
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
    /// See [`ComplexBigExponentFloat::root_u_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::root_u_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^{3/2} \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of `n` and of the parts of `self` and of their
    /// exponents.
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
    /// let (o_re, o_im) = x.root_u_prec_assign(3, 5, 20);
    /// assert_eq!(x.to_string(), "1.2-0.6496983i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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
            &PowOperand::of_float(self),
            Integer::from(n),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = z;
        (o_re, o_im)
    }
}
