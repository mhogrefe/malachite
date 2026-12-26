// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::sum::sum_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::exp_x_minus_1::series_is_fast;
use crate::complex_big_exponent_float::exponential::ln::{special_real_part, unrounded_ln_abs};
use crate::complex_big_exponent_float::rounding::{beside, refine, working_prec};
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{Abs, Square};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{One, Two};
use malachite_base::num::conversion::traits::SaturatingFrom;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::platform::Limb;

// The arguments of `unrounded_ln_abs` for w = 1 + a + bi. a and b are finite.
pub(crate) fn abs_1_plus_squared_terms(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
) -> (
    Vec<BigExponentFloat>,
    Vec<(BigExponentFloat, BigExponentFloat)>,
) {
    // 1 + a + bi may be close to 1, -1, i, or -i.
    let mut offsets = vec![(a.clone(), b.clone())];
    if *a < 0u32 {
        let e = a.get_exponent().unwrap();
        if *e == 1u32 || *e == 2u32 {
            offsets.push((-a - BigExponentFloat::TWO, b.clone()));
        }
        if *e == 0u32 || *e == 1u32 {
            // If b is tiny, 1 + a + bi isn't close to i or -i, and |b| - 1 may have too many bits.
            if b.get_exponent().is_some_and(|e| *e == 0u32 || *e == 1u32) {
                offsets.push((b.abs() - BigExponentFloat::ONE, a + BigExponentFloat::ONE));
            }
        }
    }
    (
        vec![BigExponentFloat::ONE, a << 1u32, a.square(), b.square()],
        offsets,
    )
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as ln|1 + a + bi|. a
// and b are finite.
pub(crate) fn unrounded_ln_abs_1_plus(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    prec: u64,
) -> BigExponentFloat {
    let (terms, offsets) = abs_1_plus_squared_terms(a, b);
    unrounded_ln_abs(&terms, &offsets, prec)
}

// Whether the argument of 1 + a + bi is greater than t, or `None` if that isn't clear when using
// the working precision w. Let r = b / (1 + a). 1 + a > 0, |r| < 2^e, e < 0, and t is r rounded to
// a lower precision.
//
// The argument is arctan(r), and arctan(r) - t = (r - t) - (r - arctan(r)). The first term is (b -
// t - ta) / (1 + a), whose numerator is a sum of three exact numbers, so it can be computed
// accurately even if it is tiny. The second term is between (1 - r^2)r^3 / 3 and r^3 / 3.
fn arg_1_plus_is_greater(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    t: &BigExponentFloat,
    e: &Integer,
    w: u64,
) -> Option<bool> {
    let denominator = a.add_prec_ref_val(BigExponentFloat::ONE, w).0;
    let numerator = sum_helper([b, &-t, &-(t * a)].into_iter(), w, Nearest).0;
    let first = numerator.div_prec_val_ref(&denominator, w).0;
    let r = b.div_prec_ref_val(denominator, w).0;
    let second = ((&r).square() * r)
        .div_prec(const { BigExponentFloat::const_from_unsigned(3) }, w)
        .0;
    let second_exponent = second.get_exponent().unwrap();
    // `first` and `second` are less than 2^m in absolute value. The relative errors of the
    // roundings are less than 2^(2 - w) for `first` and 2^(3 - w) for `second`, and using r^3 / 3
    // for the second term gives another relative error of less than 2^(2e + 1).
    let m = first
        .get_exponent()
        .map_or(second_exponent, |e| max(e, second_exponent));
    let error_exponent = max(
        m - Integer::from(w - 5),
        second_exponent + (e << 1u32) + Integer::ONE,
    ) + Integer::ONE;
    let difference = first.sub_prec_val_ref(&second, w).0;
    // The difference is at least 2^(its exponent - 1).
    if difference
        .get_exponent()
        .is_some_and(|e| *e > error_exponent)
    {
        Some(difference > 0u32)
    } else {
        None
    }
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as the argument of 1
// + a + bi. a and b are finite, a is not -1, and b is not 0.
//
// The argument is irrational, because its tangent is a nonzero rational number, so the loop ends.
// But if b / (1 + a) is tiny, the argument may be extremely close to a number t with few bits, such
// as b if a is 0. Then it is only determined whether the argument is greater than t.
//
// This has been proved correct in Lean, as part of the Azurite project, except that there the
// approximations are replaced by intervals.
pub(crate) fn unrounded_arg_1_plus(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    prec: u64,
) -> BigExponentFloat {
    let mut w = working_prec(prec);
    if *a > -1i32 {
        let r = b
            .div_prec_ref_val(a.add_prec_ref_val(BigExponentFloat::ONE, w).0, w)
            .0;
        // |b / (1 + a)| < 2^e
        let e = r.get_exponent().unwrap() + Integer::ONE;
        if series_is_fast(&e, prec) {
            let t = r.round_to_prec(prec + 1).0;
            let max_w = u64::saturating_from(&(e.unsigned_abs_ref() << 1u32));
            let mut increment = Limb::WIDTH;
            while w <= max_w {
                if let Some(greater) = arg_1_plus_is_greater(a, b, &t, &e, w) {
                    return beside(t, greater, prec);
                }
                w += increment;
                increment = w >> 1;
            }
        }
    }
    // A relative error of d in 1 + a changes the argument by a relative error of at most about d,
    // since the derivative of the argument t with respect to ln|1 + a| is -sin(t)cos(t).
    let approximate = |w| {
        b.atan2_prec_ref_val(a.add_prec_ref_val(BigExponentFloat::ONE, w).0, w)
            .0
    };
    refine(approximate(w), prec, w, approximate)
}

fn ln_1_plus_x_helper(
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    if !a.is_finite() || !b.is_finite() {
        let (imaginary, o_im) = x.arg_prec_round_ref(prec_im, rm_im);
        return (
            ComplexBigExponentFloat {
                real: special_real_part(x),
                imaginary,
            },
            Equal,
            o_im,
        );
    }
    let (real, o_re) = unrounded_ln_abs_1_plus(a, b, prec_re).round_to_prec_round(prec_re, rm_re);
    let sign = a.partial_cmp(&-1i32).unwrap();
    let (imaginary, o_im) = if *b == 0u32 || sign == Equal {
        // Only the sign of 1 + a matters.
        b.atan2_prec_round_ref_val(BigExponentFloat::from(sign as i32), prec_im, rm_im)
    } else {
        unrounded_arg_1_plus(a, b, prec_im).round_to_prec_round(prec_im, rm_im)
    };
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

impl ComplexBigExponentFloat {
    /// Computes $\ln(1+x)$, where $x$ is a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \ln(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\ln(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\ln(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln(1+x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\ln(1+x))$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $\ln|1+x|+\arg(1+x)i$, where the argument is in $(-\pi,\pi]$:
    /// this is the principal logarithm of $1+x$, whose branch cut is the part of the real axis to
    /// the left of -1. $1+x$ is not rounded first, so the result is accurate even if $x$ is close
    /// to 0 or $|1+x|$ is close to 1. Each part is rounded only once.
    ///
    /// Special cases:
    /// - If $x$ is -1, the real part is $-\infty$
    /// - If a part of $x$ is infinite, the real part is $\infty$, even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - The special cases of the imaginary part are those of
    ///   [`ComplexBigExponentFloat::arg_prec_round`] for $1+x$. In particular, it is $\pi$ if $x$
    ///   is real and less than -1
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_1_plus_x_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.clone().ln_1_plus_x_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.06-1.1147709i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_1_plus_x_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.107796-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_1_plus_x_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_1_plus_x_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $\ln(1+x)$, where $x$ is a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded value are
    /// less than, equal to, or greater than those of the exact value. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \ln(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\ln(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\ln(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln(1+x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\ln(1+x))$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $\ln|1+x|+\arg(1+x)i$, where the argument is in $(-\pi,\pi]$:
    /// this is the principal logarithm of $1+x$, whose branch cut is the part of the real axis to
    /// the left of -1. $1+x$ is not rounded first, so the result is accurate even if $x$ is close
    /// to 0 or $|1+x|$ is close to 1. Each part is rounded only once.
    ///
    /// Special cases:
    /// - If $x$ is -1, the real part is $-\infty$
    /// - If a part of $x$ is infinite, the real part is $\infty$, even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - The special cases of the imaginary part are those of
    ///   [`ComplexBigExponentFloat::arg_prec_round`] for $1+x$. In particular, it is $\pi$ if $x$
    ///   is real and less than -1
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_1_plus_x_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.ln_1_plus_x_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.06-1.1147709i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.ln_1_plus_x_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.107796-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_1_plus_x_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        ln_1_plus_x_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\ln(1+x)$, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \ln(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\ln(1+x))$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\ln(1+x))|\rfloor-p_r+1}$.
    /// - If $\Re(\ln(1+x))$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\ln(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln(1+x))$, $p_i$, and $m_i$ in place of
    ///   $\Re(\ln(1+x))$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_1_plus_x_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::ln_1_plus_x_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (o_re, o_im) = x.ln_1_plus_x_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.06-1.1147709i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_1_plus_x_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.107796-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn ln_1_plus_x_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = ln_1_plus_x_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Computes $\ln(1+x)$, where $x$ is a [`ComplexBigExponentFloat`], rounding the real part of
    /// the result to the nearest value with `prec_re` bits, and the imaginary part to the nearest
    /// value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = \ln(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\ln(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln(1+x))$ and $p_i$ in place of
    ///   $\Re(\ln(1+x))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_1_plus_x_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_1_plus_x_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.clone().ln_1_plus_x_prec(5, 20);
    /// assert_eq!(z.to_string(), "1.12-1.114773i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.ln_1_plus_x_prec(20, 5);
    /// assert_eq!(z.to_string(), "1.107796-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_1_plus_x_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        ln_1_plus_x_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $\ln(1+x)$, where $x$ is a [`ComplexBigExponentFloat`], rounding the real part of
    /// the result to the nearest value with `prec_re` bits, and the imaginary part to the nearest
    /// value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = \ln(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\ln(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln(1+x))$ and $p_i$ in place of
    ///   $\Re(\ln(1+x))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_1_plus_x_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_1_plus_x_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (z, o_re, o_im) = x.ln_1_plus_x_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "1.12-1.114773i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.ln_1_plus_x_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "1.107796-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn ln_1_plus_x_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        ln_1_plus_x_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\ln(1+x)$, rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets \ln(1+x)+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\ln(1+x))$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\ln(1+x))$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\ln(1+x))|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\ln(1+x))$ and $p_i$ in place of
    ///   $\Re(\ln(1+x))$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::ln_1_plus_x_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::ln_1_plus_x_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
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
    /// let (o_re, o_im) = x.ln_1_plus_x_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "1.12-1.114773i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.ln_1_plus_x_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "1.107796-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn ln_1_plus_x_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = ln_1_plus_x_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }
}
