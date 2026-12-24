// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::mul_add_mul::mul_add_mul_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::mul::{
    complex_big_exponent_float_mantissa, round_scaled_gaussian_integer,
};
use crate::complex_float::arithmetic::div::working_prec;
use crate::complex_float::arithmetic::mul::recover_infinite_product;
use crate::complex_float::comparison::cmp_abs::abs_is_infinite;
use alloc::borrow::Cow;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{Conjugate, NegAssign, Sign};
use malachite_base::num::basic::traits::{NaN, One, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

// The sign of (pc + qd) / (n(c^2 + d^2)) - t, where n is positive and c and d are not both zero.
//
// This is the sign of a sum of four products, which `dot_prec` gives without forming the products'
// sum, whose significand could span a huge gap between exponents.
pub(crate) fn cmp_quotient(
    p: BigExponentFloat,
    q: BigExponentFloat,
    n: &Natural,
    c: &BigExponentFloat,
    d: &BigExponentFloat,
    t: BigExponentFloat,
) -> Ordering {
    let minus_nt = -(t * BigExponentFloat::from(n));
    BigExponentFloat::dot_prec(
        &[p, q, &minus_nt * c, &minus_nt * d],
        &[c.clone(), d.clone(), c.clone(), d.clone()],
        1,
    )
    .0
    .sign()
}

// x * conjugate(y), with each part rounded once. A missing x stands for a 1 with an exact zero as
// its imaginary part. The parts of x and y are finite.
fn numerator(
    x: Option<&ComplexBigExponentFloat>,
    y: &ComplexBigExponentFloat,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    let Some(x) = x else {
        return (y.conjugate(), Equal, Equal);
    };
    let roundings = (Some((precs.0, rms.0)), Some((precs.1, rms.1)));
    if let Some((x, x_e)) = complex_big_exponent_float_mantissa(x, 0)
        && let Some((mut y, y_e)) = complex_big_exponent_float_mantissa(y, 0)
    {
        y.imaginary.neg_assign();
        return round_scaled_gaussian_integer(x * y, &(x_e + y_e), roundings);
    }
    let [a, b, c, d] = [&x.real, &x.imaginary, &y.real, &y.imaginary].map(Cow::Borrowed);
    let (real, o_re) = mul_add_mul_helper(
        a.clone(),
        c.clone(),
        b.clone(),
        d.clone(),
        false,
        roundings.0,
    );
    let (imaginary, o_im) = mul_add_mul_helper(b, c, a, d, true, roundings.1);
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

// The parts of x / (ny), not yet rounded: rounding either part of the result to the corresponding
// precision, with the corresponding rounding mode, gives the same value and `Ordering` as rounding
// that part of the exact quotient. A missing x stands for 1. The parts of x and y are finite, y is
// nonzero, and n is positive.
//
// The quotient is approximated with a few more bits than the precision, with a relative error of
// less than 2^(3 - w), where w is the working precision. If no value with one more bit than the
// precision is within the error, then the approximation and the exact quotient round alike.
// Otherwise there is just one such value, and comparing it with the exact quotient, exactly,
// decides how the quotient rounds. So, unlike in `mpc_div` from `div.c`, MPC 1.4.1, there is no
// loop, and quotients that are exact or halfway between two values need no special treatment.
pub(crate) fn unrounded_quotient(
    x: Option<&ComplexBigExponentFloat>,
    n: &Natural,
    y: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    let (w_re, w_im) = (working_prec(prec_re), working_prec(prec_im));
    let w = max(w_re, w_im);
    let (z, o_re, o_im) = numerator(x, y, (w_re, w_im), (Nearest, Nearest));
    let (mut denominator, mut o) = y.abs_squared_prec_ref(w);
    if *n != 1u32 {
        let o_2;
        (denominator, o_2) = denominator.mul_prec(BigExponentFloat::from(n), w);
        o = if o == Equal { o_2 } else { o };
    }
    let part = |z: BigExponentFloat, z_o: Ordering, prec: u64, w: u64, is_real: bool| {
        if z == 0u32 {
            return z;
        }
        let (q, q_o) = z.div_prec_val_ref(&denominator, w);
        if z_o == Equal && o == Equal && q_o == Equal {
            return q;
        }
        let t = q.round_to_prec_ref(prec + 1).0;
        // |q| < 2^e, so the error is less than 2^(e + 3 - w).
        let e = q.get_exponent().unwrap() - Integer::from(w - 3);
        if (&q - &t).get_exponent().is_some_and(|f| *f > e) {
            return q;
        }
        let (a, b) = x.map_or((BigExponentFloat::ONE, BigExponentFloat::ZERO), |x| {
            (x.real.clone(), x.imaginary.clone())
        });
        let (c, d) = (&y.real, &y.imaginary);
        let o = if is_real {
            cmp_quotient(a, b, n, c, d, t.clone())
        } else {
            cmp_quotient(b, -a, n, c, d, t.clone())
        };
        if o == Equal {
            return t;
        }
        // Less than the distance from t to any other value with `prec + 1` bits
        let offset = BigExponentFloat::from_parts(
            o == Greater,
            t.get_exponent().unwrap() - Integer::from(prec + 2),
            Natural::ONE,
        );
        t + offset
    };
    ComplexBigExponentFloat {
        real: part(z.real, o_re, prec_re, w_re, true),
        imaginary: part(z.imaginary, o_im, prec_im, w_im, false),
    }
}

// x / (ny), with each part rounded once. A missing x stands for 1, and n is positive.
//
// Since there is no negative zero, division by zero gives NaN, as it does for `BigExponentFloat`s.
pub(crate) fn div_helper(
    x: Option<&ComplexBigExponentFloat>,
    n: &Natural,
    y: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (c, d) = (&y.real, &y.imaginary);
    let x_is_finite = x.is_none_or(|x| x.real.is_finite() && x.imaginary.is_finite());
    let y_is_finite = c.is_finite() && d.is_finite();
    if x_is_finite && y_is_finite && (*c != 0u32 || *d != 0u32) {
        let q = unrounded_quotient(x, n, y, (prec_re, prec_im));
        let (real, o_re) = q.real.round_to_prec_round(prec_re, rm_re);
        let (imaginary, o_im) = q.imaginary.round_to_prec_round(prec_im, rm_im);
        return (ComplexBigExponentFloat { real, imaginary }, o_re, o_im);
    }
    let z = if x_is_finite && abs_is_infinite(c, d) {
        ComplexBigExponentFloat::ZERO
    } else if let Some(x) = x
        && y_is_finite
        && (*c != 0u32 || *d != 0u32)
        && abs_is_infinite(&x.real, &x.imaginary)
    {
        let z = numerator(Some(x), y, (1, 1), (Nearest, Nearest)).0;
        if z.real.is_nan() && z.imaginary.is_nan() {
            let (real, imaginary) = recover_infinite_product((&x.real, &x.imaginary), (c, &-d));
            ComplexBigExponentFloat { real, imaginary }
        } else {
            z
        }
    } else {
        ComplexBigExponentFloat {
            real: BigExponentFloat::NAN,
            imaginary: BigExponentFloat::NAN,
        }
    };
    (z, Equal, Equal)
}

impl ComplexBigExponentFloat {
    /// Divides two [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Both are
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded quotient are less than, equal to, or greater than those of
    /// the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity; and a finite value divided by an infinity is zero. Since there is no
    /// negative zero, dividing by zero makes both parts NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::div_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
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

    /// Divides two [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// first is taken by value and the second by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded quotient are less than, equal
    /// to, or greater than those of the exact quotient. Whenever a part of the result is NaN, its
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
    /// value is an infinity; and a finite value divided by an infinity is zero. Since there is no
    /// negative zero, dividing by zero makes both parts NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::div_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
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

    /// Divides two [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. The
    /// first is taken by reference and the second by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded quotient are less than, equal
    /// to, or greater than those of the exact quotient. Whenever a part of the result is NaN, its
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
    /// value is an infinity; and a finite value divided by an infinity is zero. Since there is no
    /// negative zero, dividing by zero makes both parts NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::div_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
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

    /// Divides two [`ComplexBigExponentFloat`]s, rounding each part of the result: the real part to
    /// `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with `rm_im`. Both are
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded quotient are less than, equal to, or greater than those of
    /// the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity; and a finite value divided by an infinity is zero. Since there is no
    /// negative zero, dividing by zero makes both parts NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::div_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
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

    /// Divides a [`ComplexBigExponentFloat`] by a [`ComplexBigExponentFloat`] in place, rounding
    /// each part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] on the right-hand side
    /// is taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded quotient are less than, equal to, or greater than those of
    /// the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity; and a finite value divided by an infinity is zero. Since there is no
    /// negative zero, dividing by zero makes both parts NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::div_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_prec_round_assign(y.clone(), 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.688-0.41162i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Divides a [`ComplexBigExponentFloat`] by a [`ComplexBigExponentFloat`] in place, rounding
    /// each part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary
    /// part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] on the right-hand side
    /// is taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded quotient are less than, equal to, or greater than those of
    /// the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity; and a finite value divided by an infinity is zero. Since there is no
    /// negative zero, dividing by zero makes both parts NaN.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::div_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(
    ///     x.div_prec_round_assign_ref(&y, 5, 10, Floor, Ceiling),
    ///     (Less, Greater)
    /// );
    /// assert_eq!(x.to_string(), "-0.688-0.41162i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Divides two [`ComplexBigExponentFloat`]s, rounding each part of the result to the nearest
    /// value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. Both are taken by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded quotient are less than, equal to, or
    /// greater than those of the exact quotient. Whenever a part of the result is NaN, its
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
    /// value is an infinity; and a finite value divided by an infinity is zero. Since there is no
    /// negative zero, dividing by zero makes both parts NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::div_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().div_prec(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "-0.688-0.4121i");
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

    /// Divides two [`ComplexBigExponentFloat`]s, rounding each part of the result to the nearest
    /// value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. The first is taken by value and the second by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded quotient
    /// are less than, equal to, or greater than those of the exact quotient. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity; and a finite value divided by an infinity is zero. Since there is no
    /// negative zero, dividing by zero makes both parts NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::div_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().div_prec_val_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "-0.688-0.4121i");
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

    /// Divides two [`ComplexBigExponentFloat`]s, rounding each part of the result to the nearest
    /// value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. The first is taken by reference and the second by value. Two [`Ordering`]s
    /// are also returned, indicating whether the real and imaginary parts of the rounded quotient
    /// are less than, equal to, or greater than those of the exact quotient. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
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
    /// value is an infinity; and a finite value divided by an infinity is zero. Since there is no
    /// negative zero, dividing by zero makes both parts NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::div_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_prec_ref_val(y.clone(), 5, 10);
    /// assert_eq!(z.to_string(), "-0.688-0.4121i");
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

    /// Divides two [`ComplexBigExponentFloat`]s, rounding each part of the result to the nearest
    /// value of the specified precision: `prec_re` for the real part and `prec_im` for the
    /// imaginary part. Both are taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded quotient are less than, equal to, or
    /// greater than those of the exact quotient. Whenever a part of the result is NaN, its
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
    /// value is an infinity; and a finite value divided by an infinity is zero. Since there is no
    /// negative zero, dividing by zero makes both parts NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::div_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.div_prec_ref_ref(&y, 5, 10);
    /// assert_eq!(z.to_string(), "-0.688-0.4121i");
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

    /// Divides a [`ComplexBigExponentFloat`] by a [`ComplexBigExponentFloat`] in place, rounding
    /// each part of the result to the nearest value of the specified precision: `prec_re` for the
    /// real part and `prec_im` for the imaginary part. The [`ComplexBigExponentFloat`] on the
    /// right-hand side is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded quotient are less than, equal to, or greater
    /// than those of the exact quotient. Whenever a part of the result is NaN, its [`Ordering`] is
    /// `Equal`.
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
    /// value is an infinity; and a finite value divided by an infinity is zero. Since there is no
    /// negative zero, dividing by zero makes both parts NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::div_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.div_prec_assign(y.clone(), 5, 10), (Less, Less));
    /// assert_eq!(x.to_string(), "-0.688-0.4121i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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

    /// Divides a [`ComplexBigExponentFloat`] by a [`ComplexBigExponentFloat`] in place, rounding
    /// each part of the result to the nearest value of the specified precision: `prec_re` for the
    /// real part and `prec_im` for the imaginary part. The [`ComplexBigExponentFloat`] on the
    /// right-hand side is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded quotient are less than, equal to, or
    /// greater than those of the exact quotient. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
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
    /// value is an infinity; and a finite value divided by an infinity is zero. Since there is no
    /// negative zero, dividing by zero makes both parts NaN.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexBigExponentFloat::div_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let y = ComplexBigExponentFloat::from_str("1.4142136+3.1415927i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// assert_eq!(x.div_prec_assign_ref(&y, 5, 10), (Less, Less));
    /// assert_eq!(x.to_string(), "-0.688-0.4121i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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
}
