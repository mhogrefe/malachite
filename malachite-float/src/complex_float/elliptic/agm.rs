// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::elliptic::agm_parts::unrounded_agm;
use crate::complex_big_exponent_float::rounding::round_with_signed_zeros;
use crate::complex_float::arithmetic::pow_integer::signed_zero;
use crate::complex_float::arithmetic::square::square_prec_of;
use core::cmp::{Ordering, max};
use malachite_base::num::arithmetic::traits::NegAssign;
use malachite_base::num::elliptic::traits::{Agm, AgmAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

fn agm_helper(
    x: &ComplexFloat,
    y: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let [real, mut imaginary] = unrounded_agm(
        &ComplexBigExponentFloat::from(x),
        &ComplexBigExponentFloat::from(y),
        [prec_re, prec_im],
    );
    let real_is_negative = x.real.is_sign_negative() && y.real.is_sign_negative();
    let imaginary_is_negative = x.imaginary.is_sign_negative() && y.imaginary.is_sign_negative();
    // If the numbers are real and have opposite signs, the AGM is on a branch cut, and its value
    // for negative zeros is the conjugate of that for positive zeros.
    if imaginary_is_negative && x.imaginary == 0u32 && y.imaginary == 0u32 {
        imaginary.neg_assign();
    }
    let zeros = ComplexFloat {
        real: signed_zero(real_is_negative),
        imaginary: signed_zero(imaginary_is_negative),
    };
    round_with_signed_zeros(
        ComplexBigExponentFloat { real, imaginary },
        zeros,
        (prec_re, prec_im),
        rms,
    )
}

impl ComplexFloat {
    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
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
    /// $b_1/a_1$ has a positive imaginary part. But if the imaginary parts of $x$ and $y$ are both
    /// $-0.0$, the result is the conjugate of the one for positive zeros.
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
    /// If a part of the result is zero, it is $-0.0$ if that part is negative or $-0.0$ for both
    /// $x$ and $y$, and $0.0$ otherwise.
    ///
    /// If $x$ and $y$ are real and positive, the real part of the result is that of
    /// [`Float::agm_prec_round`](crate::Float::agm_prec_round). But if both are negative, the
    /// result is negative, while the function for real numbers returns `NaN`.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::agm_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::agm_round`] instead. If both of
    /// these things are true, consider using [`agm`](Agm::agm) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().agm_prec_round(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_round(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.3184242-1.12i");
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

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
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
    /// $b_1/a_1$ has a positive imaginary part. But if the imaginary parts of $x$ and $y$ are both
    /// $-0.0$, the result is the conjugate of the one for positive zeros.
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
    /// If a part of the result is zero, it is $-0.0$ if that part is negative or $-0.0$ for both
    /// $x$ and $y$, and $0.0$ otherwise.
    ///
    /// If $x$ and $y$ are real and positive, the real part of the result is that of
    /// [`Float::agm_prec_round`](crate::Float::agm_prec_round). But if both are negative, the
    /// result is negative, while the function for real numbers returns `NaN`.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::agm_prec_val_ref`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`ComplexFloat::agm_round_val_ref`]
    /// instead. If both of these things are true, consider using [`agm`](Agm::agm) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().agm_prec_round_val_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_round_val_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.3184242-1.12i");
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

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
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
    /// $b_1/a_1$ has a positive imaginary part. But if the imaginary parts of $x$ and $y$ are both
    /// $-0.0$, the result is the conjugate of the one for positive zeros.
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
    /// If a part of the result is zero, it is $-0.0$ if that part is negative or $-0.0$ for both
    /// $x$ and $y$, and $0.0$ otherwise.
    ///
    /// If $x$ and $y$ are real and positive, the real part of the result is that of
    /// [`Float::agm_prec_round`](crate::Float::agm_prec_round). But if both are negative, the
    /// result is negative, while the function for real numbers returns `NaN`.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::agm_prec_ref_val`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`ComplexFloat::agm_round_ref_val`]
    /// instead. If both of these things are true, consider using [`agm`](Agm::agm) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.agm_prec_round_ref_val(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_round_ref_val(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.3184242-1.12i");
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

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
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
    /// $b_1/a_1$ has a positive imaginary part. But if the imaginary parts of $x$ and $y$ are both
    /// $-0.0$, the result is the conjugate of the one for positive zeros.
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
    /// If a part of the result is zero, it is $-0.0$ if that part is negative or $-0.0$ for both
    /// $x$ and $y$, and $0.0$ otherwise.
    ///
    /// If $x$ and $y$ are real and positive, the real part of the result is that of
    /// [`Float::agm_prec_round`](crate::Float::agm_prec_round). But if both are negative, the
    /// result is negative, while the function for real numbers returns `NaN`.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::agm_prec_ref_ref`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`ComplexFloat::agm_round_ref_ref`]
    /// instead. If both of these things are true, consider using [`agm`](Agm::agm) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.agm_prec_round_ref_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_round_ref_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.3184242-1.12i");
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

    /// Replaces a [`ComplexFloat`] with the AGM (arithmetic-geometric mean) of it and another
    /// [`ComplexFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The second number is taken
    /// by value. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded AGM are less than, equal to, or greater than those of the exact AGM. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::agm_prec_assign`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`ComplexFloat::agm_round_assign`]
    /// instead. If both of these things are true, consider using
    /// [`agm_assign`](AgmAssign::agm_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_round_assign(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_round_assign(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.3184242-1.12i");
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

    /// Replaces a [`ComplexFloat`] with the AGM (arithmetic-geometric mean) of it and another
    /// [`ComplexFloat`], rounding each part of the result: the real part to `prec_re` bits with
    /// `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The second number is taken
    /// by reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded AGM are less than, equal to, or greater than those of the exact AGM.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::agm_prec_assign_ref`] instead. If you want both parts to have the precision
    /// of the most precise part of the inputs, consider using
    /// [`ComplexFloat::agm_round_assign_ref`] instead. If both of these things are true, consider
    /// using [`agm_assign`](AgmAssign::agm_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_round_assign_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_round_assign_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.3184242-1.12i");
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

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Both numbers are taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded AGM are less
    /// than, equal to, or greater than those of the exact AGM. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::agm_prec_round`] instead. If you want both parts to have the precision of
    /// the most precise part of the inputs, consider using [`agm`](Agm::agm) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().agm_prec(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "1.3184242-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn agm_prec(self, other: Self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        agm_helper(&self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The first number is taken by value and the second by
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
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::agm_prec_round_val_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using [`agm`](Agm::agm) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().agm_prec_val_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "1.3184242-1.12i");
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

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The first number is taken by reference and the second by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded AGM are less than, equal to, or greater than those of the exact AGM. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::agm_prec_round_ref_val`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using [`agm`](Agm::agm) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.agm_prec_ref_val(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "1.3184242-1.12i");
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

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Both numbers are taken by reference. Two [`Ordering`]s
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
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::agm_prec_round_ref_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using [`agm`](Agm::agm) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.agm_prec_ref_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "1.3184242-1.12i");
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

    /// Replaces a [`ComplexFloat`] with the AGM (arithmetic-geometric mean) of it and another
    /// [`ComplexFloat`], rounding the real part of the result to the nearest value with `prec_re`
    /// bits, and the imaginary part to the nearest value with `prec_im` bits. The second number is
    /// taken by value. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded AGM are less than, equal to, or greater than those of the exact AGM.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::agm_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using
    /// [`agm_assign`](AgmAssign::agm_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_assign(y.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_assign(y, 20, 5);
    /// assert_eq!(x.to_string(), "1.3184242-1.12i");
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

    /// Replaces a [`ComplexFloat`] with the AGM (arithmetic-geometric mean) of it and another
    /// [`ComplexFloat`], rounding the real part of the result to the nearest value with `prec_re`
    /// bits, and the imaginary part to the nearest value with `prec_im` bits. The second number is
    /// taken by reference. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded AGM are less than, equal to, or greater than those of the
    /// exact AGM. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::agm_prec_round_assign_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the inputs, consider using
    /// [`agm_assign`](AgmAssign::agm_assign) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_assign_ref(&y, 5, 20);
    /// assert_eq!(x.to_string(), "1.31-1.1269283i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_prec_assign_ref(&y, 20, 5);
    /// assert_eq!(x.to_string(), "1.3184242-1.12i");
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

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding the real part
    /// of the result with `rm_re` and the imaginary part with `rm_im`. Both numbers are taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded AGM are less than, equal to, or greater than those of the exact AGM. Whenever
    /// a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ and $m_i$ in place of
    ///   $\Re(\text{AGM}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::agm_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using [`agm`](Agm::agm) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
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
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().agm_round(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.318425044-1.126929194i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_round(y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.318425059-1.126929194i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn agm_round(
        self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(&self), square_prec_of(&other));
        agm_helper(&self, &other, (prec, prec), (rm_re, rm_im))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding the real part
    /// of the result with `rm_re` and the imaginary part with `rm_im`. The first number is taken by
    /// value and the second by reference. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded AGM are less than, equal to, or greater than
    /// those of the exact AGM. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ and $m_i$ in place of
    ///   $\Re(\text{AGM}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::agm_prec_round_val_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`agm`](Agm::agm) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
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
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().agm_round_val_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.318425044-1.126929194i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_round_val_ref(&y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.318425059-1.126929194i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn agm_round_val_ref(
        self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(&self), square_prec_of(other));
        agm_helper(&self, other, (prec, prec), (rm_re, rm_im))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding the real part
    /// of the result with `rm_re` and the imaginary part with `rm_im`. The first number is taken by
    /// reference and the second by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded AGM are less than, equal to, or greater than
    /// those of the exact AGM. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ and $m_i$ in place of
    ///   $\Re(\text{AGM}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::agm_prec_round_ref_val`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`agm`](Agm::agm) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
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
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.agm_round_ref_val(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.318425044-1.126929194i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_round_ref_val(y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.318425059-1.126929194i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn agm_round_ref_val(
        &self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(&other));
        agm_helper(self, &other, (prec, prec), (rm_re, rm_im))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding the real part
    /// of the result with `rm_re` and the imaginary part with `rm_im`. Both numbers are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded AGM are less than, equal to, or greater than those of the exact AGM.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ and $m_i$ in place of
    ///   $\Re(\text{AGM}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::agm_prec_round_ref_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`agm`](Agm::agm) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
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
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.agm_round_ref_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.318425044-1.126929194i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.agm_round_ref_ref(&y, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.318425059-1.126929194i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn agm_round_ref_ref(
        &self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(other));
        agm_helper(self, other, (prec, prec), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexFloat`] with the AGM (arithmetic-geometric mean) of it and another
    /// [`ComplexFloat`], rounding the real part of the result with `rm_re` and the imaginary part
    /// with `rm_im`. The second number is taken by value. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded AGM are less than, equal to,
    /// or greater than those of the exact AGM. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ and $m_i$ in place of
    ///   $\Re(\text{AGM}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::agm_prec_round_assign`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`agm_assign`](AgmAssign::agm_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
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
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_round_assign(y.clone(), Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.318425044-1.126929194i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_round_assign(y, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.318425059-1.126929194i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn agm_round_assign(
        &mut self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(&other));
        let (z, o_re, o_im) = agm_helper(self, &other, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Replaces a [`ComplexFloat`] with the AGM (arithmetic-geometric mean) of it and another
    /// [`ComplexFloat`], rounding the real part of the result with `rm_re` and the imaginary part
    /// with `rm_im`. The second number is taken by reference. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded AGM are less than, equal to,
    /// or greater than those of the exact AGM. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p+1}$.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ and $m_i$ in place of
    ///   $\Re(\text{AGM}(x,y))$ and $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::agm_prec_round_assign_ref`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`agm_assign`](AgmAssign::agm_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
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
    /// let y = ComplexFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_round_assign_ref(&y, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.318425044-1.126929194i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.agm_round_assign_ref(&y, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.318425059-1.126929194i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn agm_round_assign_ref(
        &mut self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = max(square_prec_of(self), square_prec_of(other));
        let (z, o_re, o_im) = agm_helper(self, other, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl Agm<Self> for ComplexFloat {
    type Output = Self;

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding both parts of
    /// the result to the nearest value. Both numbers are taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of the AGM is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ in place of
    ///   $\Re(\text{AGM}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::agm_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::agm_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::agm_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::elliptic::traits::Agm;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .agm(ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "1.318425059-1.126929194i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.1415927")
    ///         .unwrap()
    ///         .agm(ComplexFloat::from_str("-2.7182818").unwrap())
    ///         .to_string(),
    ///     "0.3887997270+0.9932295755i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.1415927-0.0i")
    ///         .unwrap()
    ///         .agm(ComplexFloat::from_str("-2.7182818-0.0i").unwrap())
    ///         .to_string(),
    ///     "0.3887997270-0.9932295755i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-1.000")
    ///         .unwrap()
    ///         .agm(ComplexFloat::from_str("-Infinity").unwrap())
    ///         .to_string(),
    ///     "-Infinity"
    /// );
    /// ```
    #[inline]
    fn agm(self, other: Self) -> Self {
        self.agm_round(other, Nearest, Nearest).0
    }
}

impl Agm<&Self> for ComplexFloat {
    type Output = Self;

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding both parts of
    /// the result to the nearest value. The first number is taken by value and the second by
    /// reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of the AGM is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ in place of
    ///   $\Re(\text{AGM}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::agm_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::agm_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::agm_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::elliptic::traits::Agm;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .agm(&ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "1.318425059-1.126929194i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.1415927")
    ///         .unwrap()
    ///         .agm(&ComplexFloat::from_str("-2.7182818").unwrap())
    ///         .to_string(),
    ///     "0.3887997270+0.9932295755i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.1415927-0.0i")
    ///         .unwrap()
    ///         .agm(&ComplexFloat::from_str("-2.7182818-0.0i").unwrap())
    ///         .to_string(),
    ///     "0.3887997270-0.9932295755i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-1.000")
    ///         .unwrap()
    ///         .agm(&ComplexFloat::from_str("-Infinity").unwrap())
    ///         .to_string(),
    ///     "-Infinity"
    /// );
    /// ```
    #[inline]
    fn agm(self, other: &Self) -> Self {
        self.agm_round_val_ref(other, Nearest, Nearest).0
    }
}

impl Agm<ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding both parts of
    /// the result to the nearest value. The first number is taken by reference and the second by
    /// value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of the AGM is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ in place of
    ///   $\Re(\text{AGM}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::agm_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::agm_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::agm_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::elliptic::traits::Agm;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .agm(ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "1.318425059-1.126929194i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.1415927").unwrap())
    ///         .agm(ComplexFloat::from_str("-2.7182818").unwrap())
    ///         .to_string(),
    ///     "0.3887997270+0.9932295755i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.1415927-0.0i").unwrap())
    ///         .agm(ComplexFloat::from_str("-2.7182818-0.0i").unwrap())
    ///         .to_string(),
    ///     "0.3887997270-0.9932295755i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-1.000").unwrap())
    ///         .agm(ComplexFloat::from_str("-Infinity").unwrap())
    ///         .to_string(),
    ///     "-Infinity"
    /// );
    /// ```
    #[inline]
    fn agm(self, other: ComplexFloat) -> ComplexFloat {
        self.agm_round_ref_val(other, Nearest, Nearest).0
    }
}

impl Agm<&ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Takes the AGM (arithmetic-geometric mean) of two [`ComplexFloat`]s, rounding both parts of
    /// the result to the nearest value. Both numbers are taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of the AGM is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y) = \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ in place of
    ///   $\Re(\text{AGM}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::agm_round`] instead.
    /// If you want to specify the output precisions, consider using [`ComplexFloat::agm_prec`]. If
    /// you want both of these things, consider using [`ComplexFloat::agm_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::elliptic::traits::Agm;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .agm(&ComplexFloat::from_str("1.5+0.5i").unwrap())
    ///         .to_string(),
    ///     "1.318425059-1.126929194i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.1415927").unwrap())
    ///         .agm(&ComplexFloat::from_str("-2.7182818").unwrap())
    ///         .to_string(),
    ///     "0.3887997270+0.9932295755i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.1415927-0.0i").unwrap())
    ///         .agm(&ComplexFloat::from_str("-2.7182818-0.0i").unwrap())
    ///         .to_string(),
    ///     "0.3887997270-0.9932295755i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-1.000").unwrap())
    ///         .agm(&ComplexFloat::from_str("-Infinity").unwrap())
    ///         .to_string(),
    ///     "-Infinity"
    /// );
    /// ```
    #[inline]
    fn agm(self, other: &ComplexFloat) -> ComplexFloat {
        self.agm_round_ref_ref(other, Nearest, Nearest).0
    }
}

impl AgmAssign<Self> for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with the AGM (arithmetic-geometric mean) of it and another
    /// [`ComplexFloat`], rounding both parts of the result to the nearest value. The second number
    /// is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of the AGM is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ in place of
    ///   $\Re(\text{AGM}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::agm_round_assign`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::agm_prec_assign`]. If you want both of these things, consider using
    /// [`ComplexFloat::agm_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::elliptic::traits::AgmAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.agm_assign(ComplexFloat::from_str("1.5+0.5i").unwrap());
    /// assert_eq!(x.to_string(), "1.318425059-1.126929194i");
    /// ```
    #[inline]
    fn agm_assign(&mut self, other: Self) {
        self.agm_round_assign(other, Nearest, Nearest);
    }
}

impl AgmAssign<&Self> for ComplexFloat {
    /// Replaces a [`ComplexFloat`] with the AGM (arithmetic-geometric mean) of it and another
    /// [`ComplexFloat`], rounding both parts of the result to the nearest value. The second number
    /// is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the inputs. If a part of the AGM is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \text{AGM}(x,y)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\text{AGM}(x,y))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or
    ///   assumed to be 0.
    /// - If $\Re(\text{AGM}(x,y))$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\text{AGM}(x,y))|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\text{AGM}(x,y))$ in place of
    ///   $\Re(\text{AGM}(x,y))$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::agm_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::agm_round_assign`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::agm_prec_assign`]. If you want both of these things, consider using
    /// [`ComplexFloat::agm_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::elliptic::traits::AgmAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.agm_assign(&ComplexFloat::from_str("1.5+0.5i").unwrap());
    /// assert_eq!(x.to_string(), "1.318425059-1.126929194i");
    /// ```
    #[inline]
    fn agm_assign(&mut self, other: &Self) {
        self.agm_round_assign_ref(other, Nearest, Nearest);
    }
}
