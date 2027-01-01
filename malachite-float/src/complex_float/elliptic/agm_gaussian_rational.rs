// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::elliptic::agm_parts::unrounded_agm_rational;
use crate::complex_big_exponent_float::rounding::round_with_signed_zeros;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering;
use malachite_base::num::basic::traits::Zero;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_q::gaussian_rational::GaussianRational;

fn agm_gaussian_rational_helper(
    x: &GaussianRational,
    y: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let [real, imaginary] = unrounded_agm_rational(x, y, [prec_re, prec_im]);
    let zeros = ComplexFloat {
        real: Float::ZERO,
        imaginary: Float::ZERO,
    };
    round_with_signed_zeros(
        ComplexBigExponentFloat { real, imaginary },
        zeros,
        (prec_re, prec_im),
        rms,
    )
}

impl ComplexFloat {
    /// Takes the AGM (arithmetic-geometric mean) of two
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`, and returning the result as a [`ComplexFloat`]. Both numbers
    /// are taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded AGM are less than, equal to, or greater than those of the
    /// exact AGM. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// The AGM is symmetric, and $\text{AGM}(zx,zy)=z\,\text{AGM}(x,y)$. The numbers are not
    /// rounded first, so each part of the result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=0$ if $x=0$, $y=0$, or $x=-y$
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::agm_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the numerators and denominators of the parts of `x`
    /// and `y`.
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
    /// let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::agm_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     y.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "-0.121+0.32724237i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::agm_gaussian_rational_prec_round(x, y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.11868763+0.328i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn agm_gaussian_rational_prec_round(
        x: GaussianRational,
        y: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        agm_gaussian_rational_helper(&x, &y, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`, and returning the result as a [`ComplexFloat`]. Both numbers
    /// are taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded AGM are less than, equal to, or greater than those of the
    /// exact AGM. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// The AGM is symmetric, and $\text{AGM}(zx,zy)=z\,\text{AGM}(x,y)$. The numbers are not
    /// rounded first, so each part of the result is rounded only once.
    ///
    /// Special cases:
    /// - $f(x,y)=0$ if $x=0$, $y=0$, or $x=-y$
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::agm_gaussian_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the numerators and denominators of the parts of `x`
    /// and `y`.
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
    /// let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::agm_gaussian_rational_prec_round_ref(&x, &y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.121+0.32724237i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::agm_gaussian_rational_prec_round_ref(&x, &y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.11868763+0.328i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn agm_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        y: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        agm_gaussian_rational_helper(x, y, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits, and returning the result as a [`ComplexFloat`]. Both
    /// numbers are taken by value. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded AGM are less than, equal to, or greater than those of the
    /// exact AGM. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::agm_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::agm_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the numerators and denominators of the parts of `x`
    /// and `y`.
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
    /// let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::agm_gaussian_rational_prec(x.clone(), y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.117+0.32724190i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::agm_gaussian_rational_prec(x, y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.11868763+0.328i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn agm_gaussian_rational_prec(
        x: GaussianRational,
        y: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        agm_gaussian_rational_helper(&x, &y, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Takes the AGM (arithmetic-geometric mean) of two
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational)s, rounding the real
    /// part of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits, and returning the result as a [`ComplexFloat`]. Both
    /// numbers are taken by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded AGM are less than, equal to, or greater than those
    /// of the exact AGM. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexFloat::agm_gaussian_rational_prec_round`] for the special cases, overflow, and
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::agm_gaussian_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^2 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the numerators and denominators of the parts of `x`
    /// and `y`.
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
    /// let x = GaussianRational::from_str("-2/3+i/5").unwrap();
    /// let y = GaussianRational::from_str("1/3+i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::agm_gaussian_rational_prec_ref(&x, &y, 5, 20);
    /// assert_eq!(z.to_string(), "-0.117+0.32724190i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::agm_gaussian_rational_prec_ref(&x, &y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.11868763+0.328i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn agm_gaussian_rational_prec_ref(
        x: &GaussianRational,
        y: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        agm_gaussian_rational_helper(x, y, (prec_re, prec_im), (Nearest, Nearest))
    }
}
