// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::hyperbolic::sinh_cosh::unrounded_real;
use crate::complex_big_exponent_float::hyperbolic::tanh::*;
use core::cmp::{Ordering, max};
use malachite_base::num::arithmetic::traits::{MulSubMul, Sign, Square};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// This is `tiny_parts` from `tanh.rs` for `Rational`s.
//
// If a and b are tiny, the loop for a part only takes too long if the number that the part is close
// to, which is a or b, is dyadic. Otherwise its distance from the numbers with one more bit than
// the precision is limited by its denominator.
fn tiny_parts_rational(
    a: &Rational,
    b: &Rational,
    precs: TanhParts<u64>,
) -> TanhParts<Option<BigExponentFloat>> {
    let e = Integer::from(max(a.floor_log_base_2_abs(), b.floor_log_base_2_abs()) + 1);
    if !are_tiny(&e, precs) {
        return [None, None];
    }
    let (a_squared, b_squared) = (a.square(), b.square());
    let part = |v: &Rational, c: u32, d: u32, prec: u64| {
        let v = BigExponentFloat::try_from(v).ok()?;
        // It isn't 0, since 3 isn't the square of a rational number.
        let difference =
            (&b_squared).mul_sub_mul(&Rational::from(c), &a_squared, &Rational::from(d));
        let exponent = Integer::from(difference.floor_log_base_2_abs() + 1);
        tiny_part(v, difference.sign(), &exponent, &e, prec)
    };
    [part(a, 3, 1, precs[0]), part(b, 1, 3, precs[1])]
}

// This is `unrounded_tanh` from `tanh.rs` for `Rational`s.
pub(crate) fn unrounded_tanh_rational(
    a: &Rational,
    b: &Rational,
    precs: TanhParts<u64>,
) -> TanhParts<BigExponentFloat> {
    if *b == 0u32 {
        [
            unrounded_real(precs[0], |p| {
                BigExponentFloat::tanh_rational_prec_round_ref(a, p, Down)
            }),
            BigExponentFloat::ZERO,
        ]
    } else if *a == 0u32 {
        [
            BigExponentFloat::ZERO,
            unrounded_real(precs[1], |p| {
                BigExponentFloat::tan_rational_prec_round_ref(b, p, Down)
            }),
        ]
    } else {
        let mut parts = tiny_parts_rational(a, b, precs);
        if parts[0].is_none() {
            parts[0] = real_part_beside_1(
                *a > 0u32,
                &(Integer::from(a.floor_log_base_2_abs()) + Integer::ONE),
                || BigExponentFloat::cos_rational_prec(b << 1u32, 10).0,
                precs[0],
            );
        }
        refine_parts(
            parts,
            precs,
            |w| {
                let (sinh, cosh, _, _) = BigExponentFloat::sinh_cosh_rational_prec_ref(a, w);
                (sinh, cosh)
            },
            |w| {
                let (sin, cos, _, _) = BigExponentFloat::sin_cos_rational_prec_ref(b, w);
                (sin, cos)
            },
        )
    }
}

// This is `tanh_parts` from `tanh.rs` for `Rational`s.
pub(crate) fn tanh_rational_parts(
    a: &Rational,
    b: &Rational,
    precs: TanhParts<u64>,
    rms: TanhParts<RoundingMode>,
) -> TanhParts<(BigExponentFloat, Ordering)> {
    assert!(!precs.contains(&0));
    let [real, imaginary] = unrounded_tanh_rational(a, b, precs);
    [real.round_to_prec_round(precs[0], rms[0]), imaginary.round_to_prec_round(precs[1], rms[1])]
}

fn tanh_gaussian_rational_helper(
    x: &GaussianRational,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    let [(real, o_re), (imaginary, o_im)] = tanh_rational_parts(
        &x.real(),
        &x.imaginary(),
        [prec_re, prec_im],
        [rm_re, rm_im],
    );
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Computes the hyperbolic tangent of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded hyperbolic
    /// tangent are less than, equal to, or greater than those of the exact hyperbolic tangent.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tanh x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the hyperbolic tangent is $(\sinh(a)\cosh a+\sin(b)\cos(b)i)/(\sinh^2 a+\cos^2
    /// b)$. Each part is rounded only once.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::tanh_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{3/2} \log n \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::tanh_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     5,
    ///     20,
    ///     Floor,
    ///     Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.656-0.40878916i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::tanh_gaussian_rational_prec_round(x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.6782112-0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn tanh_gaussian_rational_prec_round(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tanh_gaussian_rational_helper(&x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the hyperbolic tangent of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`GaussianRational`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded hyperbolic tangent are less than, equal to, or greater than those of the exact
    /// hyperbolic tangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r+1}$.
    /// - If $\Re(\tanh x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\tanh x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the hyperbolic tangent is $(\sinh(a)\cosh a+\sin(b)\cos(b)i)/(\sinh^2 a+\cos^2
    /// b)$. Each part is rounded only once.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::tanh_gaussian_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{3/2} \log n \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the numerators and the denominator of `x`.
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
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::tanh_gaussian_rational_prec_round_ref(
    ///     &x, 5, 20, Floor, Ceiling,
    /// );
    /// assert_eq!(z.to_string(), "0.656-0.40878916i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::tanh_gaussian_rational_prec_round_ref(
    ///     &x, 20, 5, Nearest, Nearest,
    /// );
    /// assert_eq!(z.to_string(), "0.6782112-0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tanh_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        tanh_gaussian_rational_helper(x, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the hyperbolic tangent of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to the nearest value with `prec_re` bits, and the imaginary
    /// part to the nearest value with `prec_im` bits. The [`GaussianRational`] is taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded hyperbolic tangent are less than, equal to, or greater than those of the exact
    /// hyperbolic tangent. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $p_i$ in place of $\Re(\tanh
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::tanh_gaussian_rational_prec_round`] for more information.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::tanh_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{3/2} \log n \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::tanh_gaussian_rational_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "0.688-0.40878916i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::tanh_gaussian_rational_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "0.6782112-0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn tanh_gaussian_rational_prec(
        x: GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        tanh_gaussian_rational_helper(&x, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the hyperbolic tangent of a
    /// [`GaussianRational`](malachite_q::gaussian_rational::GaussianRational), rounding each part
    /// of the result: the real part to the nearest value with `prec_re` bits, and the imaginary
    /// part to the nearest value with `prec_im` bits. The [`GaussianRational`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded hyperbolic tangent are less than, equal to, or greater than those of
    /// the exact hyperbolic tangent. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
    ///
    /// If a part is equidistant from two values with the specified precision, the one with fewer 1s
    /// in its binary expansion is chosen. See [`RoundingMode`] for a description of the `Nearest`
    /// rounding mode.
    ///
    /// $$
    /// f(x,p_r,p_i) = \tanh x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\tanh x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\tanh x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\tanh x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\tanh x)$ and $p_i$ in place of $\Re(\tanh
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::tanh_gaussian_rational_prec_round`] for more information.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::tanh_gaussian_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n^{3/2} \log n \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::tanh_gaussian_rational_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "0.688-0.40878916i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::tanh_gaussian_rational_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "0.6782112-0.406i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn tanh_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        tanh_gaussian_rational_helper(x, (prec_re, prec_im), (Nearest, Nearest))
    }
}
