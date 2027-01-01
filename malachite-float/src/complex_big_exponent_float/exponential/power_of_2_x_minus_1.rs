// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::power_of_2_of_complex_big_exponent_float::*;
use crate::complex_big_exponent_float::rounding::{beside, nudged, refine_absolute, working_prec};
use crate::complex_big_exponent_float::trigonometric::from_polar_form::cos_and_sin;
use core::cmp::Ordering::{self, *};
use core::cmp::{max, min};
use malachite_base::num::basic::traits::{NegativeOne, One, Two, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;

// B^a and B^a - 1, computed with a working precision of w bits, for a real a.
pub(crate) struct PowerAndDifference {
    // The relative error is at most 2^(1 - w).
    pub(crate) power: BigExponentFloat,
    pub(crate) difference: BigExponentFloat,
    // The error of `difference` is at most 2^`error_exponent`.
    pub(crate) error_exponent: Option<Integer>,
}

impl PowerAndDifference {
    // Given an approximation of B^a - 1 that is rounded to nearest. B^a is greater than 1/2, so
    // that |B^a - 1| < B^a.
    pub(crate) fn from_difference(difference: BigExponentFloat, w: u64) -> Self {
        Self {
            power: difference.add_prec_ref_val(BigExponentFloat::ONE, w).0,
            error_exponent: difference.get_exponent().map(|e| e - Integer::from(w)),
            difference,
        }
    }

    // Given an approximation of B^a that is rounded to nearest. a is not close to 0.
    pub(crate) fn from_power(power: BigExponentFloat, w: u64) -> Self {
        let difference = power.sub_prec_ref_val(BigExponentFloat::ONE, w).0;
        Self {
            error_exponent: max(power.get_exponent(), difference.get_exponent())
                .map(|e| e - Integer::from(w)),
            power,
            difference,
        }
    }
}

// The parts of B^(a + bi) - 1 = (B^a cos(b ln(B)) - 1) + B^a sin(b ln(B)) i, not yet rounded:
// rounding either part of the result to the corresponding precision, with any rounding mode, gives
// the same value and `Ordering` as rounding that part of the exact result. a and b are rational,
// and b is nonzero.
//
// `power` computes B^a and B^a - 1, `b` rounds b to the nearest number with a given precision, and
// `integer` is a, if a is a nonzero integer. If a <= -`prec_re` - 2, `is_very_negative` is true.
//
// The imaginary part is that of B^(a + bi): see `unrounded_power`. Let L be ln(B), P = B^a, and v =
// 1 - cos(bL). The real part is (P - 1) - Pv. P - 1 and v can be computed with small relative
// errors even if a and b are tiny, so the real part can too, unless its two terms nearly cancel.
// The loops end, because the parts are transcendental, like those of B^(a + bi).
//
// If a is tiny, or 0, the real part is about aL - (bL)^2 / 2, which is not extremely close to a
// number with few bits, since L is irrational. But it is if a is a nonzero integer n and b is tiny.
// Then the real part is slightly less than B^n - 1. If B is 2 and n is large, that is itself
// slightly less than 2^n. If a is very negative, the real part is so close to -1 that only the sign
// of cos(bL) matters: |P cos(bL)| < 2^(-p - 2), where p is the precision, and -1 is the only number
// with p + 1 bits that is within 2^(-p - 1) of -1.
pub(crate) fn unrounded_power_x_minus_1<
    C: Fn(u64) -> PowerAndDifference,
    D: Fn(u64) -> BigExponentFloat,
>(
    base: PowerBase,
    power: C,
    b: D,
    integer: Option<Integer>,
    is_very_negative: bool,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    // |b| < 2^`b_exponent`
    let b_exponent = b(1).get_exponent().unwrap().clone();
    let polar_form = |w: u64| (power(w), power_angle(base, &b, &b_exponent, w));
    let w = working_prec(max(prec_re, prec_im));
    let (r, angle) = polar_form(w);
    let [(cos, _), (sin, _)] = cos_and_sin(&angle, None, w);
    // The error of B^a may be twice as great as in `unrounded_power`.
    let imaginary_part = |r: &BigExponentFloat, angle: &BigExponentFloat, sin, w| {
        let (q, error_exponent) = power_imaginary_part(r, angle, sin, w);
        (q, error_exponent + Integer::ONE)
    };
    let imaginary = refine_absolute(
        imaginary_part(&r.power, &angle, sin.clone(), w),
        prec_im,
        w,
        |w| {
            let (r, angle) = polar_form(w);
            imaginary_part(&r.power, &angle, angle.sin_prec_ref(w).0, w)
        },
    );
    let real = if is_very_negative {
        // The error of the cosine, including that of the angle, is less than 2^(1 - w). Only the
        // sign of the exact cosine is needed.
        let mut cos = cos;
        let mut w = w;
        while *cos.get_exponent().unwrap() < Integer::TWO - Integer::from(w) {
            w <<= 1;
            cos = power_angle(base, &b, &b_exponent, w).cos_prec(w).0;
        }
        beside(BigExponentFloat::NEGATIVE_ONE, cos > 0u32, prec_re)
    } else if let Some(real) =
        integer.and_then(|n| beside_integer_power(base, &n, &b_exponent, prec_re))
    {
        real
    } else {
        refine_absolute(real_part(&r, &angle, &cos, sin, w), prec_re, w, |w| {
            let (r, angle) = polar_form(w);
            let [(cos, _), (sin, _)] = cos_and_sin(&angle, None, w);
            real_part(&r, &angle, &cos, sin, w)
        })
    };
    ComplexBigExponentFloat { real, imaginary }
}

// If B^n cos(b ln(B)) - 1 is so close to B^n - 1, or to B^n, that all numbers in between round to
// `prec` bits in the same way, returns such a number. n is a nonzero integer, and 0 < |b| <
// 2^`b_exponent`.
fn beside_integer_power(
    base: PowerBase,
    n: &Integer,
    b_exponent: &Integer,
    prec: u64,
) -> Option<BigExponentFloat> {
    // 1 - cos(b ln(B)) < (b ln(B))^2 / 2 < 2^g
    let g = ((b_exponent + Integer::from(base.ln_exponent())) << 1u32) - Integer::ONE;
    let limit = Integer::from(prec + 2);
    // `nudged` requires more than this.
    if g > -&limit {
        return None;
    }
    // If n is greater than this, B^n - 1 has more than `prec` + 1 bits, unless B is 2: it is odd if
    // B is even, and for an odd B it has at most log_2(B) + log_2(n) + 1 trailing zeros, while B^n
    // has at least n log_2(B) bits.
    let max_n = match base {
        PowerBase::Unsigned(_) => prec + 66,
        _ => prec + 2,
    };
    if *n > max_n {
        // Now 2^n (1 - 2^g) - 1 = 2^n (1 - 2^g - 2^-n).
        matches!(base, PowerBase::Two)
            .then(|| base.short_power(n, 1))
            .flatten()
            .and_then(|power| nudged(power, true, &(max(g, -n) + Integer::ONE), prec))
    } else {
        // |B^n - 1| is at least 2^(n - 1), or 1/2 if n is negative. B^n has at most n log_2(B) + 1
        // bits.
        let difference =
            base.short_power(n, (max_n << base.ln_exponent()) + 1)? - BigExponentFloat::ONE;
        nudged(difference, *n > 0u32, &(g + Integer::ONE), prec)
    }
}

// An approximation of (P - 1) - Pv, where P = B^a and v = 1 - cos(b ln(B)), and an e such that its
// error is less than 2^e, given approximations of P, P - 1, and b ln(B), and the cosine and sine of
// the latter, rounded to nearest.
fn real_part(
    r: &PowerAndDifference,
    angle: &BigExponentFloat,
    cos: &BigExponentFloat,
    mut sin: BigExponentFloat,
    w: u64,
) -> (BigExponentFloat, Integer) {
    let r_exponent = r.power.get_exponent().unwrap();
    // The error of the angle is less than 2^(`angle_exponent` - w - 2). It changes v by less than
    // that times 2 max(|sin(b ln(B))|, 2^(`angle_exponent` - w - 2)).
    let angle_exponent = min(angle.get_exponent().unwrap().clone(), Integer::ZERO);
    let angle_error_exponent = &angle_exponent - Integer::from(w + 2);
    let v_error_exponent = max(sin.get_exponent().unwrap(), &angle_error_exponent)
        + &angle_error_exponent
        + Integer::ONE;
    // 1 - cos(x) = sin(x)^2 / (1 + cos(x)). The roundings give a relative error of at most 6 *
    // 2^-w.
    let v = if *cos > 0u32 {
        sin.square_prec_assign(w);
        sin.div_prec(cos.add_prec_ref_val(BigExponentFloat::ONE, w).0, w)
            .0
    } else {
        BigExponentFloat::ONE.sub_prec_val_ref(cos, w).0
    };
    // Along with the error of P and another rounding, that is less than 2^(4 - w).
    let pv = v.mul_prec_val_ref(&r.power, w).0;
    let q = r.difference.sub_prec_ref_ref(&pv, w).0;
    let w = Integer::from(w);
    let mut e = max(
        r_exponent + v_error_exponent,
        pv.get_exponent().unwrap() + const { Integer::const_from_unsigned(4) } - &w,
    );
    if let Some(error_exponent) = &r.error_exponent {
        e = max(e, error_exponent.clone());
    }
    if let Some(q_exponent) = q.get_exponent() {
        e = max(e, q_exponent - w);
    }
    // There are four errors.
    (q, e + Integer::TWO)
}

// `unrounded_power_x_minus_1` for numbers that are given exactly. a and b are finite, and b is
// nonzero.
pub(crate) fn unrounded_power_x_minus_1_of_parts(
    base: PowerBase,
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    if let Some((root, k)) = base.root() {
        let k = BigExponentFloat::from(k);
        return unrounded_power_x_minus_1_of_parts(root, &(a * &k), &(b * k), (prec_re, prec_im));
    }
    let is_very_negative = *a <= -Integer::from(prec_re + 2);
    // Whether a > 0 or |a| < 2^-`base.ln_exponent()`. In the latter case, B^a > 1/2.
    let use_difference =
        *a >= 0u32 || *a.get_exponent().unwrap() <= -Integer::from(base.ln_exponent());
    unrounded_power_x_minus_1(
        base,
        |w| {
            if use_difference {
                let difference = base.power_x_minus_1_prec_round(a, w, Nearest).0;
                PowerAndDifference::from_difference(difference, w)
            } else {
                PowerAndDifference::from_power(base.power_prec_round(a, w, Nearest).0, w)
            }
        },
        |w| b.round_to_prec_ref(w).0,
        if is_very_negative || *a == 0u32 {
            None
        } else {
            Integer::try_from(a).ok()
        },
        is_very_negative,
        (prec_re, prec_im),
    )
}

pub(crate) fn power_x_minus_1_helper(
    base: PowerBase,
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    if !a.is_finite() || !b.is_finite() {
        let mut z = power_helper(base, x, (prec_re, prec_im), (rm_re, rm_im)).0;
        // The real part of the power is now infinite, NaN, or 0.
        if z.real == 0u32 {
            z.real = BigExponentFloat::NEGATIVE_ONE;
        }
        return (z, Equal, Equal);
    }
    if *b == 0u32 {
        let (real, o_re) = base.power_x_minus_1_prec_round(a, prec_re, rm_re);
        return (ComplexBigExponentFloat::from(real), o_re, Equal);
    }
    unrounded_power_x_minus_1_of_parts(base, a, b, (prec_re, prec_im))
        .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
}

impl ComplexBigExponentFloat {
    /// Computes $2^x-1$, where $x$ is a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded value are less
    /// than, equal to, or greater than those of the exact value. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x-1)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $(2^a\cos(b\ln 2)-1)+2^a\sin(b\ln 2)i$. The real part is accurate
    /// even if $2^a\cos(b\ln 2)$ is close to 1, in which case computing the power and then
    /// subtracting 1 would lose precision. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a)=2^a-1$, even if $a$ is NaN
    /// - $f(-\infty+bi)=-1$, even if $b$ is NaN or infinite
    /// - $f(\infty+bi)=\pm\infty\pm\infty i$ if $b$ is finite and nonzero, with the signs of
    ///   $\cos(b\ln 2)$ and $\sin(b\ln 2)$, and $\infty+\text{NaN}i$ if $b$ is NaN or infinite
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN, or $b$ is
    ///   infinite
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if $a$ or $b$ has an exponent $e > 0$, then $a$ is split into its integer and
    /// fractional parts, and $b\ln 2$ is reduced modulo $\pi/2$, which takes about $e$ bits of $\ln
    /// 2$ and $\pi$. The time and memory needed therefore grow with the exponent, without any
    /// limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::power_of_2_x_minus_1_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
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
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .power_of_2_x_minus_1_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.44-1.1985607i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.3883953-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn power_of_2_x_minus_1_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        power_x_minus_1_helper(PowerBase::Two, &self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $2^x-1$, where $x$ is a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded value are
    /// less than, equal to, or greater than those of the exact value. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x-1)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the result is $(2^a\cos(b\ln 2)-1)+2^a\sin(b\ln 2)i$. The real part is accurate
    /// even if $2^a\cos(b\ln 2)$ is close to 1, in which case computing the power and then
    /// subtracting 1 would lose precision. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a)=2^a-1$, even if $a$ is NaN
    /// - $f(-\infty+bi)=-1$, even if $b$ is NaN or infinite
    /// - $f(\infty+bi)=\pm\infty\pm\infty i$ if $b$ is finite and nonzero, with the signs of
    ///   $\cos(b\ln 2)$ and $\sin(b\ln 2)$, and $\infty+\text{NaN}i$ if $b$ is NaN or infinite
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN, or $b$ is
    ///   infinite
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if $a$ or $b$ has an exponent $e > 0$, then $a$ is split into its integer and
    /// fractional parts, and $b\ln 2$ is reduced modulo $\pi/2$, which takes about $e$ bits of $\ln
    /// 2$ and $\pi$. The time and memory needed therefore grow with the exponent, without any
    /// limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::power_of_2_x_minus_1_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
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
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-1.44-1.1985607i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-1.3883953-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn power_of_2_x_minus_1_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        power_x_minus_1_helper(PowerBase::Two, self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $2^x-1$, rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x-1)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x-1)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::power_of_2_x_minus_1_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::power_of_2_x_minus_1_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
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
    /// let (o_re, o_im) = x.power_of_2_x_minus_1_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-1.44-1.1985607i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.power_of_2_x_minus_1_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-1.3883953-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn power_of_2_x_minus_1_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            power_x_minus_1_helper(PowerBase::Two, self, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Computes $2^x-1$, where $x$ is a [`ComplexBigExponentFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded value are
    /// less than, equal to, or greater than those of the exact value. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$ and $p_i$ in place of $\Re(2^x-1)$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::power_of_2_x_minus_1_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::power_of_2_x_minus_1_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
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
    /// let (z, o_re, o_im) = x.clone().power_of_2_x_minus_1_prec(5, 20);
    /// assert_eq!(z.to_string(), "-1.38-1.198563i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec(20, 5);
    /// assert_eq!(z.to_string(), "-1.3883953-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn power_of_2_x_minus_1_prec(
        self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        power_x_minus_1_helper(
            PowerBase::Two,
            &self,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $2^x-1$, where $x$ is a [`ComplexBigExponentFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$ and $p_i$ in place of $\Re(2^x-1)$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::power_of_2_x_minus_1_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::power_of_2_x_minus_1_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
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
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "-1.38-1.198563i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.power_of_2_x_minus_1_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "-1.3883953-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn power_of_2_x_minus_1_prec_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        power_x_minus_1_helper(PowerBase::Two, self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $2^x-1$, rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets 2^x-1+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x-1)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x-1)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x-1)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x-1)$ and $p_i$ in place of $\Re(2^x-1)$
    ///   and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::power_of_2_x_minus_1_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::power_of_2_x_minus_1_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $e$ is the maximum of the
    /// exponents of the parts of `self` (0 if they are negative).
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
    /// let (o_re, o_im) = x.power_of_2_x_minus_1_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "-1.38-1.198563i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.power_of_2_x_minus_1_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "-1.3883953-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn power_of_2_x_minus_1_prec_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            power_x_minus_1_helper(PowerBase::Two, self, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }
}
