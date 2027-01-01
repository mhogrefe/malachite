// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::mul_rational::shift_finite;
use crate::big_exponent_float::exponential::unsigned_pow_x_minus_1::*;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::exp::exp_error_exponent;
use crate::complex_big_exponent_float::rounding::{nudged, refine_absolute, working_prec};
use crate::complex_big_exponent_float::trigonometric::from_polar_form::{
    cos_and_sin, from_polar_form_helper,
};
use core::cmp::Ordering::{self, *};
use core::cmp::{max, min};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, One, Two, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, SaturatingFrom};
use malachite_base::num::factorization::traits::ExpressAsPower;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::platform::Limb;
use malachite_q::Rational;

// The base B of a power. An `Unsigned` base is greater than 2, and not 10.
#[derive(Clone, Copy, Debug)]
pub(crate) enum PowerBase {
    Two,
    Ten,
    Unsigned(u64),
}

impl PowerBase {
    // The base is greater than 1.
    pub(crate) const fn from_unsigned(base: u64) -> Self {
        match base {
            2 => Self::Two,
            10 => Self::Ten,
            _ => Self::Unsigned(base),
        }
    }

    // If B = C^k for some k > 1, returns C and the greatest such k.
    pub(crate) fn root(self) -> Option<(Self, u64)> {
        match self {
            Self::Unsigned(base) => {
                let (root, k) = base.express_as_power()?;
                Some((Self::from_unsigned(root), k))
            }
            _ => None,
        }
    }

    // A number e such that ln(B) < 2^e and log_2(B) <= 2^e.
    pub(crate) const fn ln_exponent(self) -> u64 {
        match self {
            Self::Two | Self::Ten => 2,
            Self::Unsigned(_) => 6,
        }
    }

    // ln(B), rounded to the nearest number with w bits.
    pub(crate) fn ln(self, w: u64) -> BigExponentFloat {
        match self {
            Self::Two => BigExponentFloat::from(Float::ln_2_prec(w).0),
            Self::Ten => BigExponentFloat::from(Float::ln_10_prec(w).0),
            Self::Unsigned(base) => BigExponentFloat::from(base).ln_prec(w).0,
        }
    }

    // B^a, for a finite a.
    pub(crate) fn power_prec_round(
        self,
        a: &BigExponentFloat,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        match self {
            Self::Two => {
                BigExponentFloat::power_of_2_of_big_exponent_float_prec_round_ref(a, prec, rm)
            }
            Self::Ten => {
                BigExponentFloat::power_of_10_of_big_exponent_float_prec_round_ref(a, prec, rm)
            }
            Self::Unsigned(base) => {
                BigExponentFloat::unsigned_pow_prec_round_ref(base, a, prec, rm)
            }
        }
    }

    pub(crate) fn power_rational_prec_round(
        self,
        a: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        match self {
            Self::Two => BigExponentFloat::power_of_2_rational_prec_round_ref(a, prec, rm),
            Self::Ten => BigExponentFloat::power_of_10_rational_prec_round_ref(a, prec, rm),
            Self::Unsigned(base) => {
                BigExponentFloat::unsigned_pow_rational_prec_round_ref(base, a, prec, rm)
            }
        }
    }

    // B^a - 1, for a finite a.
    pub(crate) fn power_x_minus_1_prec_round(
        self,
        a: &BigExponentFloat,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        match self {
            Self::Two => a.power_of_2_x_minus_1_prec_round_ref(prec, rm),
            Self::Ten => a.power_of_10_x_minus_1_prec_round_ref(prec, rm),
            Self::Unsigned(_) => unsigned_power_x_minus_1_prec_round(self, a, prec, rm),
        }
    }

    pub(crate) fn power_x_minus_1_rational_prec_round(
        self,
        a: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        match self {
            Self::Two => {
                BigExponentFloat::power_of_2_x_minus_1_rational_prec_round_ref(a, prec, rm)
            }
            Self::Ten => {
                BigExponentFloat::power_of_10_x_minus_1_rational_prec_round_ref(a, prec, rm)
            }
            Self::Unsigned(_) => unsigned_power_x_minus_1_rational_prec_round(self, a, prec, rm),
        }
    }

    // B^n, if it has at most `prec` bits. B is not a perfect power.
    pub(crate) fn short_power(self, n: &Integer, prec: u64) -> Option<BigExponentFloat> {
        if matches!(self, Self::Two) {
            return Some(shift_finite(BigExponentFloat::ONE, n));
        }
        // B has an odd factor of at least 3, so B^n has more than n bits if n > 0, and isn't dyadic
        // if n < 0.
        if *n < 0u32 || *n > prec {
            return None;
        }
        let (power, o) = self.power_rational_prec_round(&Rational::from(n), prec, Nearest);
        (o == Equal).then_some(power)
    }
}

// Whether B^c cos(b ln(B)) > 1, or `None` if it is extremely close to call. b is nonzero, and |c
// ln(B)| and |b ln(B)| are at most 1/2. `c` and `b` round c and b to the nearest numbers with a
// given precision. |b| < 2^`b_exponent`.
//
// Let L be ln(B). Taking logarithms, and since -ln(cos(t)) is between t^2/2 and t^2/2 (1 + t^2/4)
// (see `exceeds_limit` in `exp.rs`), 2c is compared with a number between b^2 L and b^2 L (1 + b^2
// L^2/4). If the answer isn't clear with a high precision, then 2c / b^2 is extremely close to L,
// which is irrational, so that c or b has many bits.
fn power_exceeds_1<C: Fn(u64) -> BigExponentFloat, D: Fn(u64) -> BigExponentFloat>(
    base: PowerBase,
    c: C,
    b: D,
    b_exponent: &Integer,
) -> Option<bool> {
    // (b L)^2 / 4 < 2^`tail_exponent`
    let tail_exponent = ((b_exponent + Integer::from(base.ln_exponent())) << 1u32) - Integer::TWO;
    let max_w = u64::saturating_from(tail_exponent.unsigned_abs_ref()).saturating_add(Limb::WIDTH);
    let mut w = Limb::WIDTH;
    while w <= max_w {
        let twice_c = c(w) << 1u32;
        if twice_c <= 0u32 {
            return Some(false);
        }
        let limit = b(w).square_prec(w).0.mul_prec(base.ln(w), w).0;
        // Both numbers are less than 2^e. The errors are less than 2^(e - w) for 2c, and 2^(e + 3 -
        // w) + 2^(e + `tail_exponent`) for the limit.
        let e = max(twice_c.get_exponent(), limit.get_exponent()).unwrap();
        let error_exponent = e + max(-Integer::from(w - 4), tail_exponent.clone()) + Integer::ONE;
        let difference = twice_c.sub_prec_ref_ref(&limit, w).0;
        // The difference is at least 2^(its exponent - 1), and it is rounded.
        if difference
            .get_exponent()
            .is_some_and(|d| *d > error_exponent + Integer::ONE)
        {
            return Some(difference > 0u32);
        }
        w <<= 1;
    }
    None
}

// b ln(B). The absolute error is less than 2^(-w - 2), and less than 2^(e - w - 2) if b ln(B) <
// 2^e. `b` rounds b to the nearest number with a given precision, and |b| < 2^`b_exponent`.
pub(crate) fn power_angle<F: Fn(u64) -> BigExponentFloat>(
    base: PowerBase,
    b: F,
    b_exponent: &Integer,
    w: u64,
) -> BigExponentFloat {
    let extra_prec = if *b_exponent > 0u32 {
        u64::exact_from(b_exponent)
    } else {
        0
    } + base.ln_exponent()
        + 4;
    let prec = w + extra_prec;
    b(prec).mul_prec(base.ln(prec), prec).0
}

// An approximation of B^a sin(b ln(B)), and an e such that its error is less than 2^e, given
// approximations r of B^a, `angle` of b ln(B), and `sin` of the sine of `angle`. The errors of r
// and the sine are less than 1.01 * 2^-w, relatively, and that of the angle is as in `power_angle`.
pub(crate) fn power_imaginary_part(
    r: &BigExponentFloat,
    angle: &BigExponentFloat,
    sin: BigExponentFloat,
    w: u64,
) -> (BigExponentFloat, Integer) {
    // The product is rounded too. All the errors are relative to B^a min(1, 2^e), where the angle
    // is less than 2^e.
    let e = min(angle.get_exponent().unwrap().clone(), Integer::ZERO);
    let error_exponent = r.get_exponent().unwrap() + e + Integer::TWO - Integer::from(w);
    (sin.mul_prec_val_ref(r, w).0, error_exponent)
}

// The parts of B^(a + bi) = B^a cos(b ln(B)) + B^a sin(b ln(B)) i, not yet rounded: rounding either
// part of the result to the corresponding precision, with any rounding mode, gives the same value
// and `Ordering` as rounding that part of the exact power. a and b are rational, and b is nonzero.
//
// `power` and `b` round B^a and b to the nearest numbers with a given precision. If a is an integer
// or less than 1/4 in absolute value, `fraction` is (n, c), where a is the sum of an integer n and
// of c, which is rounded to a given precision by the function c.
//
// Each part is computed in a Ziv loop. The loop ends, because both parts are transcendental: by the
// Gelfond-Schneider theorem, B^(ib) is, so its real and imaginary parts are, and B^a is algebraic.
//
// The loop for the real part would take too long if b and c were tiny, because then the real part
// is extremely close to B^n, which may have few bits. In that case, only the side of B^n that it is
// on is determined. The imaginary part isn't close to a number with few bits: if b is tiny, it is
// close to B^a b ln(B), and ln(B) is irrational.
pub(crate) fn unrounded_power<
    C: Fn(u64) -> BigExponentFloat,
    D: Fn(u64) -> BigExponentFloat,
    E: Fn(u64) -> BigExponentFloat,
>(
    base: PowerBase,
    power: C,
    b: D,
    fraction: Option<(Integer, E)>,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    // |b| < 2^`b_exponent`
    let b_exponent = b(1).get_exponent().unwrap().clone();
    let real = fraction.and_then(|(n, c)| {
        let ln_exponent = Integer::from(base.ln_exponent());
        let c_exponent = c(1).get_exponent().map(|e| e + &ln_exponent);
        let g = exp_error_exponent(c_exponent, &b_exponent + ln_exponent);
        // `nudged` requires more than this.
        if g > -Integer::from(prec_re) {
            return None;
        }
        let t = base.short_power(&n, prec_re + 1)?;
        let greater = power_exceeds_1(base, c, &b, &b_exponent)?;
        nudged(t, !greater, &g, prec_re)
    });
    // B^a and b ln(B)
    let polar_form = |w: u64| (power(w), power_angle(base, &b, &b_exponent, w));
    // The errors of the cosine, B^a, and the product are less than 1.01 * 2^-w, and that of the
    // angle is less than 2^(-w - 2), all relative to B^a.
    let real_part = |r: &BigExponentFloat, cos: BigExponentFloat, w: u64| {
        let error_exponent = r.get_exponent().unwrap() + Integer::TWO - Integer::from(w);
        (cos.mul_prec_val_ref(r, w).0, error_exponent)
    };
    let w = working_prec(max(prec_re, prec_im));
    let (r, angle) = polar_form(w);
    let [(cos, _), (sin, _)] = cos_and_sin(&angle, None, w);
    ComplexBigExponentFloat {
        real: real.unwrap_or_else(|| {
            refine_absolute(real_part(&r, cos, w), prec_re, w, |w| {
                let (r, angle) = polar_form(w);
                real_part(&r, angle.cos_prec(w).0, w)
            })
        }),
        imaginary: refine_absolute(power_imaginary_part(&r, &angle, sin, w), prec_im, w, |w| {
            let (r, angle) = polar_form(w);
            power_imaginary_part(&r, &angle, angle.sin_prec_ref(w).0, w)
        }),
    }
}

// `unrounded_power` for numbers that are given exactly. a and b are finite, and b is nonzero.
pub(crate) fn unrounded_power_of_parts(
    base: PowerBase,
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    precs: (u64, u64),
) -> ComplexBigExponentFloat {
    if let Some((root, k)) = base.root() {
        let k = BigExponentFloat::from(k);
        return unrounded_power_of_parts(root, &(a * &k), &(b * k), precs);
    }
    let zero = BigExponentFloat::ZERO;
    let fraction = if a.get_exponent().is_none_or(|e| *e < -1i32) {
        Some((Integer::ZERO, a))
    } else {
        Integer::try_from(a).ok().map(|n| (n, &zero))
    };
    unrounded_power(
        base,
        |w| base.power_prec_round(a, w, Nearest).0,
        |w| b.round_to_prec_ref(w).0,
        fraction.map(|(n, c)| (n, |w| c.round_to_prec_ref(w).0)),
        precs,
    )
}

pub(crate) fn power_helper(
    base: PowerBase,
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    if !b.is_finite() || a.is_nan() {
        // B^a, but 1 stands for any finite nonzero value.
        let r = if a.is_nan() {
            BigExponentFloat::NAN
        } else if a.is_finite() {
            BigExponentFloat::ONE
        } else if *a > 0u32 {
            BigExponentFloat::INFINITY
        } else {
            BigExponentFloat::ZERO
        };
        return from_polar_form_helper(&r, b, None, (prec_re, prec_im), (rm_re, rm_im));
    }
    if *b == 0u32 {
        let (real, o_re) = if a.is_finite() {
            base.power_prec_round(a, prec_re, rm_re)
        } else if *a > 0u32 {
            (BigExponentFloat::INFINITY, Equal)
        } else {
            (BigExponentFloat::ZERO, Equal)
        };
        return (ComplexBigExponentFloat::from(real), o_re, Equal);
    }
    if a.is_finite() {
        unrounded_power_of_parts(base, a, b, (prec_re, prec_im))
            .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
    } else if *a < 0u32 {
        (ComplexBigExponentFloat::ZERO, Equal, Equal)
    } else {
        // Only the signs of cos(b ln(B)) and sin(b ln(B)) matter.
        let signs = unrounded_power_of_parts(base, &BigExponentFloat::ZERO, b, (1, 1));
        let infinity = |x: BigExponentFloat| {
            if x > 0u32 {
                BigExponentFloat::INFINITY
            } else {
                BigExponentFloat::NEGATIVE_INFINITY
            }
        };
        (
            ComplexBigExponentFloat {
                real: infinity(signs.real),
                imaginary: infinity(signs.imaginary),
            },
            Equal,
            Equal,
        )
    }
}

impl ComplexBigExponentFloat {
    /// Computes $2^x$, where $x$ is a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 2^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the power is $2^a\cos(b\ln 2)+2^a\sin(b\ln 2)i$. Each part is rounded only
    /// once.
    ///
    /// Special cases:
    /// - $f(a)=2^a$, even if $a$ is NaN
    /// - $f(-\infty+bi)=0$, even if $b$ is NaN or infinite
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
    /// [`ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `pow`, and $e$ is the maximum of the
    /// exponents of the parts of `pow` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the power cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
    ///         x.clone(),
    ///         5,
    ///         20,
    ///         Floor,
    ///         Ceiling,
    ///     );
    /// assert_eq!(z.to_string(), "-0.391-1.1985607i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round(
    ///         x, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "-0.38839483-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn power_of_2_of_complex_big_exponent_float_prec_round(
        pow: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        power_helper(PowerBase::Two, &pow, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $2^x$, where $x$ is a [`ComplexBigExponentFloat`], rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded power are
    /// less than, equal to, or greater than those of the exact power. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = 2^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x)$, $p_r$, and $m_r$.
    ///
    /// If $x=a+bi$, the power is $2^a\cos(b\ln 2)+2^a\sin(b\ln 2)i$. Each part is rounded only
    /// once.
    ///
    /// Special cases:
    /// - $f(a)=2^a$, even if $a$ is NaN
    /// - $f(-\infty+bi)=0$, even if $b$ is NaN or infinite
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
    /// [`ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `pow`, and $e$ is the maximum of the
    /// exponents of the parts of `pow` (0 if they are negative).
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the power cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round_ref(
    ///         &x, 5, 20, Floor, Ceiling,
    ///     );
    /// assert_eq!(z.to_string(), "-0.391-1.1985607i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round_ref(
    ///         &x, 20, 5, Nearest, Nearest,
    ///     );
    /// assert_eq!(z.to_string(), "-0.38839483-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn power_of_2_of_complex_big_exponent_float_prec_round_ref(
        pow: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        power_helper(PowerBase::Two, pow, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $2^x$, rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded power are less than, equal to, or greater than those of the exact power.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets 2^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(2^x)|\rfloor-p_r+1}$.
    /// - If $\Re(2^x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(2^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(2^x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round`] for the
    /// special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_assign`] instead.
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
    /// corresponding part of the power cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.power_of_2_of_complex_big_exponent_float_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.391-1.1985607i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.power_of_2_of_complex_big_exponent_float_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.38839483-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn power_of_2_of_complex_big_exponent_float_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            power_helper(PowerBase::Two, self, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Computes $2^x$, where $x$ is a [`ComplexBigExponentFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded power are
    /// less than, equal to, or greater than those of the exact power. Whenever a part of the result
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = 2^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x)$ and $p_i$ in place of $\Re(2^x)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round`] for the
    /// special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `pow`, and $e$ is the maximum of the
    /// exponents of the parts of `pow` (0 if they are negative).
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
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec(
    ///         x.clone(),
    ///         5,
    ///         20,
    ///     );
    /// assert_eq!(z.to_string(), "-0.391-1.198563i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "-0.38839483-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn power_of_2_of_complex_big_exponent_float_prec(
        pow: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        power_helper(PowerBase::Two, &pow, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $2^x$, where $x$ is a [`ComplexBigExponentFloat`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = 2^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x)$ and $p_i$ in place of $\Re(2^x)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round`] for the
    /// special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `pow`, and $e$ is the maximum of the
    /// exponents of the parts of `pow` (0 if they are negative).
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
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "-0.391-1.198563i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "-0.38839483-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn power_of_2_of_complex_big_exponent_float_prec_ref(
        pow: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        power_helper(PowerBase::Two, pow, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $2^x$, rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded power are less than, equal to, or greater than those of the exact
    /// power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets 2^x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(2^x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(2^x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(2^x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(2^x)$ and $p_i$ in place of $\Re(2^x)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round`] for the
    /// special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::power_of_2_of_complex_big_exponent_float_prec_round_assign`]
    /// instead.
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
    /// let (o_re, o_im) = x.power_of_2_of_complex_big_exponent_float_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "-0.391-1.198563i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.power_of_2_of_complex_big_exponent_float_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "-0.38839483-1.19i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn power_of_2_of_complex_big_exponent_float_prec_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) =
            power_helper(PowerBase::Two, self, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }
}
