// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::elliptic::agm_parts::unrounded_agm;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn agm_helper(
    x: &ComplexBigExponentFloat,
    y: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let [real, imaginary] = unrounded_agm(x, y, [prec_re, prec_im]);
    ComplexBigExponentFloat { real, imaginary }.round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexBigExponentFloat`]s, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Both numbers are taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded AGM are less than,
    /// equal to, or greater than those of the exact AGM. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\text{AGM}(x,y))$, $p_r$, and $m_r$.
    ///
    /// The AGM is the common limit of two sequences $a$ and $b$, where $a_0=x$, $b_0=y$,
    /// $a_{n+1}=(a_n+b_n)/2$, and $b_{n+1}$ is the square root of $a_nb_n$ that is closer to
    /// $a_{n+1}$. The two square roots of $xy$ are equally close to $a_1$ if $y/x$ is a negative
    /// real number, so there is a branch cut there. In that case, $b_1$ is the one for which
    /// $b_1/a_1$ has a positive imaginary part.
    ///
    /// The AGM is symmetric, and $\text{AGM}(zx,zy)=z\,\text{AGM}(x,y)$. Each part is rounded only
    /// once, even if the parts of $x$ and $y$ have very different sizes.
    ///
    /// Special cases:
    /// - $f(x,y)=0$ if $x$ and $y$ are finite and $x=0$, $y=0$, or $x=-y$
    /// - $f(x,y)=\infty$ if $x$ and $y$ are real and positive and at least one of them is $\infty$,
    ///   and $f(x,y)=-\infty$ if $-x$ and $-y$ are
    /// - $f(x,y)=\infty i$ if $x/i$ and $y/i$ are real and positive and at least one of them is
    ///   $\infty$, and $f(x,y)=-\infty i$ if $-x/i$ and $-y/i$ are
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN, and in all other cases
    ///   where one is infinite
    ///
    /// If $x$ and $y$ are real and positive, the real part of the result is that of
    /// [`BigExponentFloat::agm_prec_round`](crate::BigExponentFloat::agm_prec_round). But if both
    /// are negative, the result is negative, while the function for real numbers returns `NaN`.
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::agm_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().agm_prec_round(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_round(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.318424-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn agm_prec_round(
        self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        agm_helper(&self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexBigExponentFloat`]s, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The first number is taken by value and the second by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded AGM are less than, equal to, or greater than those of the exact AGM. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\text{AGM}(x,y))$, $p_r$, and $m_r$.
    ///
    /// The AGM is the common limit of two sequences $a$ and $b$, where $a_0=x$, $b_0=y$,
    /// $a_{n+1}=(a_n+b_n)/2$, and $b_{n+1}$ is the square root of $a_nb_n$ that is closer to
    /// $a_{n+1}$. The two square roots of $xy$ are equally close to $a_1$ if $y/x$ is a negative
    /// real number, so there is a branch cut there. In that case, $b_1$ is the one for which
    /// $b_1/a_1$ has a positive imaginary part.
    ///
    /// The AGM is symmetric, and $\text{AGM}(zx,zy)=z\,\text{AGM}(x,y)$. Each part is rounded only
    /// once, even if the parts of $x$ and $y$ have very different sizes.
    ///
    /// Special cases:
    /// - $f(x,y)=0$ if $x$ and $y$ are finite and $x=0$, $y=0$, or $x=-y$
    /// - $f(x,y)=\infty$ if $x$ and $y$ are real and positive and at least one of them is $\infty$,
    ///   and $f(x,y)=-\infty$ if $-x$ and $-y$ are
    /// - $f(x,y)=\infty i$ if $x/i$ and $y/i$ are real and positive and at least one of them is
    ///   $\infty$, and $f(x,y)=-\infty i$ if $-x/i$ and $-y/i$ are
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN, and in all other cases
    ///   where one is infinite
    ///
    /// If $x$ and $y$ are real and positive, the real part of the result is that of
    /// [`BigExponentFloat::agm_prec_round`](crate::BigExponentFloat::agm_prec_round). But if both
    /// are negative, the result is negative, while the function for real numbers returns `NaN`.
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::agm_prec_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().agm_prec_round_val_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_round_val_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.318424-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn agm_prec_round_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        agm_helper(&self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexBigExponentFloat`]s, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The first number is taken by reference and the second by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded AGM are less than, equal to, or greater than those of the exact AGM. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\text{AGM}(x,y))$, $p_r$, and $m_r$.
    ///
    /// The AGM is the common limit of two sequences $a$ and $b$, where $a_0=x$, $b_0=y$,
    /// $a_{n+1}=(a_n+b_n)/2$, and $b_{n+1}$ is the square root of $a_nb_n$ that is closer to
    /// $a_{n+1}$. The two square roots of $xy$ are equally close to $a_1$ if $y/x$ is a negative
    /// real number, so there is a branch cut there. In that case, $b_1$ is the one for which
    /// $b_1/a_1$ has a positive imaginary part.
    ///
    /// The AGM is symmetric, and $\text{AGM}(zx,zy)=z\,\text{AGM}(x,y)$. Each part is rounded only
    /// once, even if the parts of $x$ and $y$ have very different sizes.
    ///
    /// Special cases:
    /// - $f(x,y)=0$ if $x$ and $y$ are finite and $x=0$, $y=0$, or $x=-y$
    /// - $f(x,y)=\infty$ if $x$ and $y$ are real and positive and at least one of them is $\infty$,
    ///   and $f(x,y)=-\infty$ if $-x$ and $-y$ are
    /// - $f(x,y)=\infty i$ if $x/i$ and $y/i$ are real and positive and at least one of them is
    ///   $\infty$, and $f(x,y)=-\infty i$ if $-x/i$ and $-y/i$ are
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN, and in all other cases
    ///   where one is infinite
    ///
    /// If $x$ and $y$ are real and positive, the real part of the result is that of
    /// [`BigExponentFloat::agm_prec_round`](crate::BigExponentFloat::agm_prec_round). But if both
    /// are negative, the result is negative, while the function for real numbers returns `NaN`.
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::agm_prec_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.agm_prec_round_ref_val(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_round_ref_val(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.318424-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn agm_prec_round_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        agm_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexBigExponentFloat`]s, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Both numbers are taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded AGM are less than,
    /// equal to, or greater than those of the exact AGM. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\text{AGM}(x,y))$, $p_r$, and $m_r$.
    ///
    /// The AGM is the common limit of two sequences $a$ and $b$, where $a_0=x$, $b_0=y$,
    /// $a_{n+1}=(a_n+b_n)/2$, and $b_{n+1}$ is the square root of $a_nb_n$ that is closer to
    /// $a_{n+1}$. The two square roots of $xy$ are equally close to $a_1$ if $y/x$ is a negative
    /// real number, so there is a branch cut there. In that case, $b_1$ is the one for which
    /// $b_1/a_1$ has a positive imaginary part.
    ///
    /// The AGM is symmetric, and $\text{AGM}(zx,zy)=z\,\text{AGM}(x,y)$. Each part is rounded only
    /// once, even if the parts of $x$ and $y$ have very different sizes.
    ///
    /// Special cases:
    /// - $f(x,y)=0$ if $x$ and $y$ are finite and $x=0$, $y=0$, or $x=-y$
    /// - $f(x,y)=\infty$ if $x$ and $y$ are real and positive and at least one of them is $\infty$,
    ///   and $f(x,y)=-\infty$ if $-x$ and $-y$ are
    /// - $f(x,y)=\infty i$ if $x/i$ and $y/i$ are real and positive and at least one of them is
    ///   $\infty$, and $f(x,y)=-\infty i$ if $-x/i$ and $-y/i$ are
    /// - $f(x,y)=\text{NaN}+\text{NaN}i$ if a part of $x$ or $y$ is NaN, and in all other cases
    ///   where one is infinite
    ///
    /// If $x$ and $y$ are real and positive, the real part of the result is that of
    /// [`BigExponentFloat::agm_prec_round`](crate::BigExponentFloat::agm_prec_round). But if both
    /// are negative, the result is negative, while the function for real numbers returns `NaN`.
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::agm_prec_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.agm_prec_round_ref_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_round_ref_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.318424-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn agm_prec_round_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        agm_helper(self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with the AGM (arithmetic-geometric mean) of it and
    /// another [`ComplexBigExponentFloat`], rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// second number is taken by value. Two [`Ordering`]s are returned, indicating whether the real
    /// and imaginary parts of the rounded AGM are less than, equal to, or greater than those of the
    /// exact AGM. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\text{AGM}(x,y))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::agm_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::agm_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_round_assign(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_round_assign(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.318424-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn agm_prec_round_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = agm_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexBigExponentFloat`] with the AGM (arithmetic-geometric mean) of it and
    /// another [`ComplexBigExponentFloat`], rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// second number is taken by reference. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded AGM are less than, equal to, or greater than those
    /// of the exact AGM. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r+1}$.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$, $p_i$, and $m_i$ in place
    ///   of $\Re(\text{AGM}(x,y))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::agm_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::agm_prec_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_round_assign_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_round_assign_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.318424-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn agm_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = agm_helper(self, other, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexBigExponentFloat`]s, rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. Both numbers are taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded AGM are
    /// less than, equal to, or greater than those of the exact AGM. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the AGM is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ and $p_i$ in place of
    ///   $\Re(\text{AGM}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::agm_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::agm_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().agm_prec(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "1.318424-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn agm_prec(self, other: Self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        agm_helper(&self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexBigExponentFloat`]s, rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The first number is taken by value and the second by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded AGM are less than, equal to, or greater than those of the exact AGM.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the AGM is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ and $p_i$ in place of
    ///   $\Re(\text{AGM}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::agm_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::agm_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().agm_prec_val_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "1.318424-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn agm_prec_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        agm_helper(&self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexBigExponentFloat`]s, rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The first number is taken by reference and the second
    /// by value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded AGM are less than, equal to, or greater than those of the exact AGM.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the AGM is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ and $p_i$ in place of
    ///   $\Re(\text{AGM}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::agm_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::agm_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.agm_prec_ref_val(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "1.318424-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn agm_prec_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        agm_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexBigExponentFloat`]s, rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. Both numbers are taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded AGM are less than, equal to, or greater than those of the exact AGM. Whenever a part
    /// of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the AGM is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ and $p_i$ in place of
    ///   $\Re(\text{AGM}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::agm_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::agm_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.agm_prec_ref_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "1.318424-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn agm_prec_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        agm_helper(self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with the AGM (arithmetic-geometric mean) of it and
    /// another [`ComplexBigExponentFloat`], rounding the real part of the result to the nearest
    /// value with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits.
    /// The second number is taken by value. Two [`Ordering`]s are returned, indicating whether the
    /// real and imaginary parts of the rounded AGM are less than, equal to, or greater than those
    /// of the exact AGM. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the AGM is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ and $p_i$ in place of
    ///   $\Re(\text{AGM}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::agm_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::agm_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_assign(y.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_assign(y, 20, 5);
    /// assert_eq!(x.to_string(), "1.318424-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn agm_prec_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = agm_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexBigExponentFloat`] with the AGM (arithmetic-geometric mean) of it and
    /// another [`ComplexBigExponentFloat`], rounding the real part of the result to the nearest
    /// value with `prec_re` bits, and the imaginary part to the nearest value with `prec_im` bits.
    /// The second number is taken by reference. Two [`Ordering`]s are returned, indicating whether
    /// the real and imaginary parts of the rounded AGM are less than, equal to, or greater than
    /// those of the exact AGM. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the AGM is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ and $p_i$ in place of
    ///   $\Re(\text{AGM}(x,y))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::agm_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::agm_prec_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_assign_ref(&y, 5, 20);
    /// assert_eq!(x.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_assign_ref(&y, 20, 5);
    /// assert_eq!(x.to_string(), "1.318424-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn agm_prec_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = agm_helper(self, other, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }
}
