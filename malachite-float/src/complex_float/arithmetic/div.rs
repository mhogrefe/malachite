// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::div::{cmp_quotient, unrounded_quotient};
use crate::complex_float::arithmetic::mul::{
    complex_float_mantissa, product_prec, recover_infinite_product, round_scaled_gaussian_integer,
};
use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use crate::float::arithmetic::mul_add_mul::mul_add_mul_helper;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use core::ops::{Div, DivAssign};
use malachite_base::num::arithmetic::traits::{
    Conjugate, NegAssign, PowerOf2, RoundToMultipleOfPowerOf2,
};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{
    Infinity, NaN, NegativeInfinity, NegativeOne, NegativeZero, One, Zero,
};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;
use malachite_nz::natural::arithmetic::float::round::float_can_round;
use malachite_nz::platform::Limb;

// The precision with which a quotient is first computed, when the final precision is `prec`.
pub(crate) fn working_prec(prec: u64) -> u64 {
    (prec + 16)
        .round_to_multiple_of_power_of_2(Limb::LOG_WIDTH, Ceiling)
        .0
}

// The rounding mode for computing a numerator, which is `Floor` or `Nearest`. It affects the sign
// of an exact zero.
const fn numerator_rm(rm: RoundingMode) -> RoundingMode {
    if matches!(rm, Floor) { Floor } else { Nearest }
}

// x * conjugate(y), with each part rounded once. A missing x stands for a 1 with an exact zero as
// its imaginary part.
fn numerator(
    x: Option<&ComplexFloat>,
    y: &ComplexFloat,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let Some(x) = x else {
        return (y.conjugate(), Equal, Equal);
    };
    let rms = (numerator_rm(rms.0), numerator_rm(rms.1));
    if let Some((x, x_e)) = complex_float_mantissa(x, 0)
        && let Some((mut y, y_e)) = complex_float_mantissa(y, 0)
    {
        y.imaginary.neg_assign();
        return round_scaled_gaussian_integer(x * y, x_e + y_e, precs, rms);
    }
    let (a, b) = (&x.real, &x.imaginary);
    let (c, d) = (&y.real, &y.imaginary);
    let (real, o_re) = mul_add_mul_helper(a, c, b, d, false, precs.0, rms.0);
    let (imaginary, o_im) = mul_add_mul_helper(b, c, a, d, true, precs.1, rms.1);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

// x / y, where x or y is infinite or NaN, or y is zero. A missing x stands for 1. The infinities
// and zeros are those of section G.5.1 of the C99 standard.
fn div_special(
    x: Option<&ComplexFloat>,
    y: &ComplexFloat,
    rms: (RoundingMode, RoundingMode),
) -> ComplexFloat {
    let one = ComplexFloat::ONE;
    let (a, b) = x.map_or((&one.real, &one.imaginary), |x| (&x.real, &x.imaginary));
    let (c, d) = (&y.real, &y.imaginary);
    let x_is_finite = a.is_finite() && b.is_finite();
    if *c == 0u32 && *d == 0u32 {
        let infinity = if c.is_sign_negative() {
            Float::NEGATIVE_INFINITY
        } else {
            Float::INFINITY
        };
        ComplexFloat {
            real: a * &infinity,
            imaginary: b * infinity,
        }
    } else if x_is_finite && abs_is_infinite(c, d) {
        // Infinite parts of y are replaced by 1 and finite ones by 0, with the same signs. The
        // parts of the result are zeros with the signs of the numerators' parts.
        let [real, imaginary] = [c, d].map(|p| match (p.is_infinite(), p.is_sign_negative()) {
            (true, false) => Float::ONE,
            (true, true) => Float::NEGATIVE_ONE,
            (false, true) if !p.is_nan() => Float::NEGATIVE_ZERO,
            _ => Float::ZERO,
        });
        let z = numerator(x, &ComplexFloat { real, imaginary }, (1, 1), rms).0;
        let [real, imaginary] = [z.real, z.imaginary].map(|p| {
            if p.is_sign_negative() {
                Float::NEGATIVE_ZERO
            } else {
                Float::ZERO
            }
        });
        ComplexFloat { real, imaginary }
    } else if abs_is_infinite(a, b) && c.is_finite() && d.is_finite() {
        let z = numerator(x, y, (1, 1), rms).0;
        if z.real.is_nan() && z.imaginary.is_nan() {
            let (real, imaginary) = recover_infinite_product((a, b), (c, &-d));
            ComplexFloat { real, imaginary }
        } else {
            z
        }
    } else {
        ComplexFloat {
            real: Float::NAN,
            imaginary: Float::NAN,
        }
    }
}

// Whether nothing that is computed on the way to a quotient involving x can overflow or underflow.
fn is_moderate(x: &ComplexFloat) -> bool {
    const LIMIT: u32 = 1 << 26;
    [&x.real, &x.imaginary].iter().all(|p| {
        p.get_exponent().is_none_or(|e| e.unsigned_abs() <= LIMIT)
            && p.significant_bits() <= const { LIMIT as u64 }
    })
}

// This is `unrounded_quotient` for `ComplexFloat`s, all of whose parts are moderate.
fn unrounded_quotient_moderate(
    x: Option<&ComplexFloat>,
    n: &Natural,
    y: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> ComplexFloat {
    let (w_re, w_im) = (working_prec(prec_re), working_prec(prec_im));
    let w = max(w_re, w_im);
    let (z, o_re, o_im) = numerator(x, y, (w_re, w_im), (rm_re, rm_im));
    let (mut denominator, mut o) = y.abs_squared_prec_ref(w);
    if *n != 1u32 {
        let o_2 = denominator.mul_prec_assign(Float::exact_from(n), w);
        o = if o == Equal { o_2 } else { o };
    }
    let part = |z: Float, z_o: Ordering, prec: u64, w: u64, rm: RoundingMode, is_real: bool| {
        if z == 0u32 {
            return z;
        }
        let (q, q_o) = z.div_prec_val_ref(&denominator, w);
        if z_o == Equal && o == Equal && q_o == Equal
            || rm != Exact && float_can_round(q.significand_ref().unwrap(), w - 3, prec, rm)
        {
            return q;
        }
        let mut t = Float::from_float_prec(q, prec + 1).0;
        let (a, b) = x.map_or((BigExponentFloat::ONE, BigExponentFloat::ZERO), |x| {
            (
                BigExponentFloat::from(&x.real),
                BigExponentFloat::from(&x.imaginary),
            )
        });
        let c = BigExponentFloat::from(&y.real);
        let d = BigExponentFloat::from(&y.imaginary);
        let big_t = BigExponentFloat::from(&t);
        let o = if is_real {
            cmp_quotient(a, b, n, &c, &d, big_t)
        } else {
            cmp_quotient(b, -a, n, &c, &d, big_t)
        };
        if o != Equal {
            // Less than the distance from t to any other value with `prec + 1` bits
            let offset =
                Float::power_of_2(i64::from(t.get_exponent().unwrap()) - i64::exact_from(prec) - 3);
            t.add_prec_assign(if o == Greater { offset } else { -offset }, prec + 4);
        }
        t
    };
    ComplexFloat {
        real: part(z.real, o_re, prec_re, w_re, rm_re, true),
        imaginary: part(z.imaginary, o_im, prec_im, w_im, rm_im, false),
    }
}

// x / (ny), with each part rounded once. A missing x stands for a 1 with an exact zero as its
// imaginary part, and n is positive.
pub(crate) fn div_helper(
    x: Option<&ComplexFloat>,
    n: &Natural,
    y: &ComplexFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (c, d) = (&y.real, &y.imaginary);
    if !(c.is_finite() && d.is_finite())
        || *c == 0u32 && *d == 0u32
        || x.is_some_and(|x| !(x.real.is_finite() && x.imaginary.is_finite()))
    {
        return (div_special(x, y, (rm_re, rm_im)), Equal, Equal);
    }
    if x.is_none_or(is_moderate) && is_moderate(y) && n.significant_bits() <= 1 << 26 {
        let z = unrounded_quotient_moderate(x, n, y, (prec_re, prec_im), (rm_re, rm_im));
        let (real, o_re) = Float::from_float_prec_round(z.real, prec_re, rm_re);
        let (imaginary, o_im) = Float::from_float_prec_round(z.imaginary, prec_im, rm_im);
        return (ComplexFloat { real, imaginary }, o_re, o_im);
    }
    let big_x = x.map(ComplexBigExponentFloat::from);
    let z = unrounded_quotient(
        big_x.as_ref(),
        n,
        &ComplexBigExponentFloat::from(y),
        (prec_re, prec_im),
    );
    // A `BigExponentFloat` zero has no sign.
    let zeros = if z.real == 0u32 || z.imaginary == 0u32 {
        numerator(x, y, (1, 1), (rm_re, rm_im)).0
    } else {
        ComplexFloat::ZERO
    };
    let part = |z: BigExponentFloat, zero: Float, prec: u64, rm: RoundingMode| {
        if z == 0u32 {
            (zero, Equal)
        } else {
            Float::from_big_exponent_float_prec_round(z, prec, rm)
        }
    };
    let (real, o_re) = part(z.real, zeros.real, prec_re, rm_re);
    let (imaginary, o_im) = part(z.imaginary, zeros.imaginary, prec_im, rm_im);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Divides two [`ComplexFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Both are taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::div_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::div_round`] instead. If both of
    /// these things are true, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().div_prec_round(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.688-0.41162i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_prec_round(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-0.67974758-0.422i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn div_prec_round(
        self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        div_helper(
            Some(&self),
            &Natural::ONE,
            &other,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Divides two [`ComplexFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The first is taken
    /// by value and the second by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded quotient are less than, equal to, or
    /// greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::div_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::div_round`] instead. If both of
    /// these things are true, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().div_prec_round_val_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.688-0.41162i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_prec_round_val_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-0.67974758-0.422i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[inline]
    pub fn div_prec_round_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        div_helper(
            Some(&self),
            &Natural::ONE,
            other,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Divides two [`ComplexFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The first is taken
    /// by reference and the second by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded quotient are less than, equal to, or
    /// greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::div_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::div_round`] instead. If both of
    /// these things are true, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_prec_round_ref_val(y.clone(), 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.688-0.41162i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_prec_round_ref_val(y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-0.67974758-0.422i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn div_prec_round_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        div_helper(
            Some(self),
            &Natural::ONE,
            &other,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Divides two [`ComplexFloat`]s, rounding each part of the result: the real part to `prec_re`
    /// bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Both are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::div_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::div_round`] instead. If both of
    /// these things are true, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_prec_round_ref_ref(&y, 5, 10, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.688-0.41162i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_prec_round_ref_ref(&y, 20, 5, Nearest, Up);
    /// assert_eq!(z.to_string(), "-0.67974758-0.422i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    /// ```
    #[inline]
    pub fn div_prec_round_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        div_helper(
            Some(self),
            &Natural::ONE,
            other,
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Divides a [`ComplexFloat`] by a [`ComplexFloat`] in place, rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] on the right-hand side is taken by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded quotient
    /// are less than, equal to, or greater than those of the exact quotient. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::div_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::div_round`] instead. If both of
    /// these things are true, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_prec_round_assign(y.clone(), 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.688-0.41162i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.div_prec_round_assign(y, 20, 5, Nearest, Up), (Less, Less));
    /// assert_eq!(x.to_string(), "-0.67974758-0.422i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn div_prec_round_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = div_helper(
            Some(self),
            &Natural::ONE,
            &other,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = result;
        (o_re, o_im)
    }

    /// Divides a [`ComplexFloat`] by a [`ComplexFloat`] in place, rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] on the right-hand side is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::div_prec`] instead. If you want both parts to have the precision of the most
    /// precise part of the inputs, consider using [`ComplexFloat::div_round`] instead. If both of
    /// these things are true, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the quotient cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_prec_round_assign_ref(&y, 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.688-0.41162i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_prec_round_assign_ref(&y, 20, 5, Nearest, Up),
    ///     (Less, Less)
    /// );
    /// assert_eq!(x.to_string(), "-0.67974758-0.422i");
    /// ```
    pub fn div_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = div_helper(
            Some(self),
            &Natural::ONE,
            other,
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        *self = result;
        (o_re, o_im)
    }

    /// Divides two [`ComplexFloat`]s, rounding each part of the result to the nearest value of the
    /// specified precision: `prec_re` for the real part and `prec_im` for the imaginary part. Both
    /// are taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded quotient are less than, equal to, or greater than those of
    /// the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::div_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the
    /// inputs, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().div_prec(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "-0.688-0.41211i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    ///
    /// let (z, o_re, o_im) = x.div_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.67974758-0.406i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn div_prec(self, other: Self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        div_helper(
            Some(&self),
            &Natural::ONE,
            &other,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Divides two [`ComplexFloat`]s, rounding each part of the result to the nearest value of the
    /// specified precision: `prec_re` for the real part and `prec_im` for the imaginary part. The
    /// first is taken by value and the second by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded quotient are less than, equal
    /// to, or greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::div_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the
    /// inputs, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().div_prec_val_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "-0.688-0.41211i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    ///
    /// let (z, o_re, o_im) = x.div_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.67974758-0.406i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[inline]
    pub fn div_prec_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        div_helper(
            Some(&self),
            &Natural::ONE,
            other,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Divides two [`ComplexFloat`]s, rounding each part of the result to the nearest value of the
    /// specified precision: `prec_re` for the real part and `prec_im` for the imaginary part. The
    /// first is taken by reference and the second by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded quotient are less than, equal
    /// to, or greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::div_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the
    /// inputs, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_prec_ref_val(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "-0.688-0.41211i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    ///
    /// let (z, o_re, o_im) = x.div_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.67974758-0.406i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn div_prec_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        div_helper(
            Some(self),
            &Natural::ONE,
            &other,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Divides two [`ComplexFloat`]s, rounding each part of the result to the nearest value of the
    /// specified precision: `prec_re` for the real part and `prec_im` for the imaginary part. Both
    /// are taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded quotient are less than, equal to, or greater than those of
    /// the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::div_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the
    /// inputs, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_prec_ref_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "-0.688-0.41211i");
    /// assert_eq!((o_re, o_im), (Less, Less));
    ///
    /// let (z, o_re, o_im) = x.div_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.67974758-0.406i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[inline]
    pub fn div_prec_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        div_helper(
            Some(self),
            &Natural::ONE,
            other,
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Divides a [`ComplexFloat`] by a [`ComplexFloat`] in place, rounding each part of the result
    /// to the nearest value of the specified precision: `prec_re` for the real part and `prec_im`
    /// for the imaginary part. The [`ComplexFloat`] on the right-hand side is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::div_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the
    /// inputs, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.div_prec_assign(y.clone(), 5, 10), (Less, Less));
    /// assert_eq!(x.to_string(), "-0.688-0.41211i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.div_prec_assign(y, 20, 5), (Less, Greater));
    /// assert_eq!(x.to_string(), "-0.67974758-0.406i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn div_prec_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = div_helper(
            Some(self),
            &Natural::ONE,
            &other,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = result;
        (o_re, o_im)
    }

    /// Divides a [`ComplexFloat`] by a [`ComplexFloat`] in place, rounding each part of the result
    /// to the nearest value of the specified precision: `prec_re` for the real part and `prec_im`
    /// for the imaginary part. The [`ComplexFloat`] on the right-hand side is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded quotient are less than, equal to, or greater than those of the exact quotient.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::div_prec_round`]
    /// instead. If you want both parts to have the precision of the most precise part of the
    /// inputs, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.div_prec_assign_ref(&y, 5, 10), (Less, Less));
    /// assert_eq!(x.to_string(), "-0.688-0.41211i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.div_prec_assign_ref(&y, 20, 5), (Less, Greater));
    /// assert_eq!(x.to_string(), "-0.67974758-0.406i");
    /// ```
    pub fn div_prec_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (result, o_re, o_im) = div_helper(
            Some(self),
            &Natural::ONE,
            other,
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        *self = result;
        (o_re, o_im)
    }

    /// Divides two [`ComplexFloat`]s, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. The precision of both parts of the result is the maximum of the
    /// precisions of all the parts of the inputs. Both are taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded quotient are
    /// less than, equal to, or greater than those of the exact quotient. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().div_round(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.6797471270-0.4120970070i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_round(y, Up, Down);
    /// assert_eq!(z.to_string(), "-0.6797471270-0.4120970070i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn div_round(
        self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = product_prec(&self, &other);
        div_helper(
            Some(&self),
            &Natural::ONE,
            &other,
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Divides two [`ComplexFloat`]s, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. The precision of both parts of the result is the maximum of the
    /// precisions of all the parts of the inputs. The first is taken by value and the second by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().div_round_val_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.6797471270-0.4120970070i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_round_val_ref(&y, Up, Down);
    /// assert_eq!(z.to_string(), "-0.6797471270-0.4120970070i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    pub fn div_round_val_ref(
        self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = product_prec(&self, other);
        div_helper(
            Some(&self),
            &Natural::ONE,
            other,
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Divides two [`ComplexFloat`]s, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. The precision of both parts of the result is the maximum of the
    /// precisions of all the parts of the inputs. The first is taken by reference and the second by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded quotient are less than, equal to, or greater than those of the exact
    /// quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_round_ref_val(y.clone(), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.6797471270-0.4120970070i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_round_ref_val(y, Up, Down);
    /// assert_eq!(z.to_string(), "-0.6797471270-0.4120970070i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn div_round_ref_val(
        &self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = product_prec(self, &other);
        div_helper(
            Some(self),
            &Natural::ONE,
            &other,
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Divides two [`ComplexFloat`]s, rounding the real part of the result with `rm_re` and the
    /// imaginary part with `rm_im`. The precision of both parts of the result is the maximum of the
    /// precisions of all the parts of the inputs. Both are taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded quotient
    /// are less than, equal to, or greater than those of the exact quotient. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,m_r,m_i) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_round_ref_ref(&y, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.6797471270-0.4120970070i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    ///
    /// let (z, o_re, o_im) = x.div_round_ref_ref(&y, Up, Down);
    /// assert_eq!(z.to_string(), "-0.6797471270-0.4120970070i");
    /// assert_eq!((o_re, o_im), (Less, Greater));
    /// ```
    pub fn div_round_ref_ref(
        &self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = product_prec(self, other);
        div_helper(
            Some(self),
            &Natural::ONE,
            other,
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Divides a [`ComplexFloat`] by a [`ComplexFloat`] in place, rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the
    /// result is the maximum of the precisions of all the parts of the inputs. The [`ComplexFloat`]
    /// on the right-hand side is taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded quotient are less than, equal to, or
    /// greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_round_assign(y.clone(), Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.6797471270-0.4120970070i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.div_round_assign(y, Up, Down), (Less, Greater));
    /// assert_eq!(x.to_string(), "-0.6797471270-0.4120970070i");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    pub fn div_round_assign(
        &mut self,
        other: Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = product_prec(self, &other);
        let (result, o_re, o_im) = div_helper(
            Some(self),
            &Natural::ONE,
            &other,
            (prec, prec),
            (rm_re, rm_im),
        );
        *self = result;
        (o_re, o_im)
    }

    /// Divides a [`ComplexFloat`] by a [`ComplexFloat`] in place, rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The precision of both parts of the
    /// result is the maximum of the precisions of all the parts of the inputs. The [`ComplexFloat`]
    /// on the right-hand side is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded quotient are less than, equal
    /// to, or greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r+1}$.
    /// - If $\Re(x/y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x/y)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider using `/` instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the quotient cannot be
    /// represented exactly with the precision described above.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.div_round_assign_ref(&y, Floor, Ceiling), (Less, Greater));
    /// assert_eq!(x.to_string(), "-0.6797471270-0.4120970070i");
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.div_round_assign_ref(&y, Up, Down), (Less, Greater));
    /// assert_eq!(x.to_string(), "-0.6797471270-0.4120970070i");
    /// ```
    pub fn div_round_assign_ref(
        &mut self,
        other: &Self,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = product_prec(self, other);
        let (result, o_re, o_im) = div_helper(
            Some(self),
            &Natural::ONE,
            other,
            (prec, prec),
            (rm_re, rm_im),
        );
        *self = result;
        (o_re, o_im)
    }
}

impl Div<Self> for ComplexFloat {
    type Output = Self;

    /// Divides two [`ComplexFloat`]s, taking both by value. The precision of both parts of the
    /// result is the maximum of the precisions of all the parts of the inputs. The parts are
    /// rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::div_round`] instead.
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::div_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (ComplexFloat::from_str("5.0+5.0i").unwrap()
    ///         / ComplexFloat::from_str("1.0+3.0i").unwrap())
    ///     .to_string(),
    ///     "2.0-1.0i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         / ComplexFloat::from_str("1.0+2.0i").unwrap())
    ///     .to_string(),
    ///     "Infinity-Infinity*i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("1.0+2.0i").unwrap()
    ///         / ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///     .to_string(),
    ///     "0.0"
    /// );
    /// ```
    #[inline]
    fn div(self, other: Self) -> Self {
        self.div_round(other, Nearest, Nearest).0
    }
}

impl Div<&Self> for ComplexFloat {
    type Output = Self;

    /// Divides two [`ComplexFloat`]s, taking the first by value and the second by reference. The
    /// precision of both parts of the result is the maximum of the precisions of all the parts of
    /// the inputs. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::div_round`] instead.
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::div_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (ComplexFloat::from_str("5.0+5.0i").unwrap()
    ///         / &ComplexFloat::from_str("1.0+3.0i").unwrap())
    ///         .to_string(),
    ///     "2.0-1.0i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         / &ComplexFloat::from_str("1.0+2.0i").unwrap())
    ///         .to_string(),
    ///     "Infinity-Infinity*i"
    /// );
    /// assert_eq!(
    ///     (ComplexFloat::from_str("1.0+2.0i").unwrap()
    ///         / &ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///         .to_string(),
    ///     "0.0"
    /// );
    /// ```
    #[inline]
    fn div(self, other: &Self) -> Self {
        self.div_round_val_ref(other, Nearest, Nearest).0
    }
}

impl Div<ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Divides two [`ComplexFloat`]s, taking the first by reference and the second by value. The
    /// precision of both parts of the result is the maximum of the precisions of all the parts of
    /// the inputs. The parts are rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::div_round`] instead.
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::div_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("5.0+5.0i").unwrap()
    ///         / ComplexFloat::from_str("1.0+3.0i").unwrap())
    ///     .to_string(),
    ///     "2.0-1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         / ComplexFloat::from_str("1.0+2.0i").unwrap())
    ///     .to_string(),
    ///     "Infinity-Infinity*i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.0+2.0i").unwrap()
    ///         / ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///     .to_string(),
    ///     "0.0"
    /// );
    /// ```
    #[inline]
    fn div(self, other: ComplexFloat) -> ComplexFloat {
        self.div_round_ref_val(other, Nearest, Nearest).0
    }
}

impl Div<&ComplexFloat> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Divides two [`ComplexFloat`]s, taking both by reference. The precision of both parts of the
    /// result is the maximum of the precisions of all the parts of the inputs. The parts are
    /// rounded to nearest.
    ///
    /// $$
    /// f(x,y) = x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::div_round`] instead.
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::div_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("5.0+5.0i").unwrap()
    ///         / &ComplexFloat::from_str("1.0+3.0i").unwrap())
    ///         .to_string(),
    ///     "2.0-1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("Infinity+NaN*i").unwrap()
    ///         / &ComplexFloat::from_str("1.0+2.0i").unwrap())
    ///         .to_string(),
    ///     "Infinity-Infinity*i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.0+2.0i").unwrap()
    ///         / &ComplexFloat::from_str("Infinity+NaN*i").unwrap())
    ///         .to_string(),
    ///     "0.0"
    /// );
    /// ```
    #[inline]
    fn div(self, other: &ComplexFloat) -> ComplexFloat {
        self.div_round_ref_ref(other, Nearest, Nearest).0
    }
}

impl DivAssign<Self> for ComplexFloat {
    /// Divides a [`ComplexFloat`] by a [`ComplexFloat`] in place, taking the [`ComplexFloat`] on
    /// the right-hand side by value. The precision of both parts of the result is the maximum of
    /// the precisions of all the parts of the inputs. The parts are rounded to nearest.
    ///
    /// $$
    /// x \gets x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::div_round`] instead.
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::div_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("5.0+5.0i").unwrap();
    /// x /= ComplexFloat::from_str("1.0+3.0i").unwrap();
    /// assert_eq!(x.to_string(), "2.0-1.0i");
    /// ```
    #[inline]
    fn div_assign(&mut self, other: Self) {
        self.div_round_assign(other, Nearest, Nearest);
    }
}

impl DivAssign<&Self> for ComplexFloat {
    /// Divides a [`ComplexFloat`] by a [`ComplexFloat`] in place, taking the [`ComplexFloat`] on
    /// the right-hand side by reference. The precision of both parts of the result is the maximum
    /// of the precisions of all the parts of the inputs. The parts are rounded to nearest.
    ///
    /// $$
    /// x \gets x/y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x/y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x/y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x/y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x/y)$ and $p_i$ in place of $\Re(x/y)$ and
    ///   $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of all the parts of the inputs.
    ///
    /// If the dividend is $a+bi$ and the divisor is $c+di$, the real part of the quotient is
    /// $(ac+bd)/(c^2+d^2)$ and the imaginary part is $(bc-ad)/(c^2+d^2)$. Each part is rounded only
    /// once. Infinities are handled as in Annex G of the C99 standard: a value with an infinite
    /// part is an infinity, even if its other part is NaN; an infinity divided by a finite nonzero
    /// value is an infinity; and a finite value divided by an infinity is zero. Dividing by zero
    /// multiplies the parts of the dividend by an infinity with the sign of $c$, so a zero part of
    /// the dividend gives a NaN.
    ///
    /// Overflow and underflow are handled, for each part, as in
    /// [`Float::div_prec_round`](crate::Float::div_prec_round).
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::div_round`] instead.
    /// If you want to specify the precisions of the result, consider using
    /// [`ComplexFloat::div_prec`] instead. If you want both of these things, consider using
    /// [`ComplexFloat::div_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self` and `other`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("5.0+5.0i").unwrap();
    /// x /= &ComplexFloat::from_str("1.0+3.0i").unwrap();
    /// assert_eq!(x.to_string(), "2.0-1.0i");
    /// ```
    #[inline]
    fn div_assign(&mut self, other: &Self) {
        self.div_round_assign_ref(other, Nearest, Nearest);
    }
}
