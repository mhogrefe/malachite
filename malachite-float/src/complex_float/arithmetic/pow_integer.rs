// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::pow_integer::unrounded_pow;
use crate::complex_big_exponent_float::rounding::round_with_signed_zeros;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::{Pow, PowAssign, Sign};
use malachite_base::num::basic::traits::{
    Infinity, NaN, NegativeInfinity, NegativeOne, NegativeZero, One, Zero,
};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::modular::traits::ModPowerOf2;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;

pub(crate) const fn signed_zero(negative: bool) -> Float {
    if negative {
        Float::NEGATIVE_ZERO
    } else {
        Float::ZERO
    }
}

// The zeros with the signs of the zero parts of z^n. (The other part, if there is only one, is to
// be ignored.) z is finite and nonzero, and n is not 0.
//
// If a zero part of z is replaced by a tiny number with the same sign, the argument of z changes by
// a tiny number d, and that of z^n by nd. This determines the sign of the part that is 0. If no
// part of z is 0, the sign is positive.
pub(crate) fn zero_part_signs(z: &ComplexFloat, n: &Integer) -> ComplexFloat {
    let (a, b) = (&z.real, &z.imaginary);
    // z is i^k times a positive number, up to its zero part.
    let (k, d_is_negative) = if *b == 0u32 {
        if *a > 0u32 {
            (0, b.is_sign_negative())
        } else {
            (2, b.is_sign_positive())
        }
    } else if *a == 0u32 {
        if *b > 0u32 {
            (1, a.is_sign_positive())
        } else {
            (3, a.is_sign_negative())
        }
    } else {
        return ComplexFloat::ZERO;
    };
    let d_is_negative = d_is_negative != (*n < 0u32);
    // z^n is i^j times a positive number.
    let j = (k * u64::exact_from(&n.mod_power_of_2(2))).mod_power_of_2(2);
    // The change is i^(j + 1) d, times a positive number.
    ComplexFloat {
        real: signed_zero((j == 1) != d_is_negative),
        imaginary: signed_zero((j == 2) != d_is_negative),
    }
}

// A finite number with the argument of z, if z is infinite or zero and has no NaN part.
pub(crate) fn direction(z: &ComplexFloat) -> ComplexFloat {
    let is_zero = z.real == 0u32 && z.imaginary == 0u32;
    let part = |x: &Float, is_nonzero| match (is_nonzero, x.is_sign_negative()) {
        (false, negative) => signed_zero(negative),
        (true, false) => Float::ONE,
        (true, true) => Float::NEGATIVE_ONE,
    };
    // 0.0 and -0.0 are treated like a positive and a negative number. A finite part is negligible
    // compared with an infinite one.
    ComplexFloat {
        real: part(&z.real, is_zero || z.real.is_infinite()),
        imaginary: part(&z.imaginary, z.imaginary.is_infinite()),
    }
}

// The special values follow from z^n = |z|^n (cos(nt) + i sin(nt)), where t is the argument of z.
pub(crate) fn pow_integer_helper(
    z: &ComplexFloat,
    n: &Integer,
    (prec_re, prec_im): (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    if *n == 0u32 {
        return (
            ComplexFloat {
                real: Float::one_prec(prec_re),
                imaginary: Float::ZERO,
            },
            Equal,
            Equal,
        );
    }
    let (a, b) = (&z.real, &z.imaginary);
    let is_infinite = a.is_infinite() || b.is_infinite();
    if a.is_nan() || b.is_nan() {
        let (real, imaginary) = match (is_infinite, n.sign()) {
            (false, _) => (Float::NAN, Float::NAN),
            (true, Less) => (Float::ZERO, Float::ZERO),
            (true, _) => (Float::INFINITY, Float::NAN),
        };
        return (ComplexFloat { real, imaginary }, Equal, Equal);
    }
    if !is_infinite && (*a != 0u32 || *b != 0u32) {
        return round_with_signed_zeros(
            unrounded_pow(&ComplexBigExponentFloat::from(z), n, (prec_re, prec_im)),
            zero_part_signs(z, n),
            (prec_re, prec_im),
            rms,
        );
    }
    let z = direction(z);
    let signs = unrounded_pow(&ComplexBigExponentFloat::from(&z), n, (1, 1));
    let zeros = zero_part_signs(&z, n);
    let part = |x: BigExponentFloat, zero| match x.sign() {
        Equal => zero,
        o if is_infinite == (*n > 0u32) => {
            if o == Greater {
                Float::INFINITY
            } else {
                Float::NEGATIVE_INFINITY
            }
        }
        o => signed_zero(o == Less),
    };
    (
        ComplexFloat {
            real: part(signs.real, zeros.real),
            imaginary: part(signs.imaginary, zeros.imaginary),
        },
        Equal,
        Equal,
    )
}

impl ComplexFloat {
    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Both are taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded power are less than, equal to, or greater than
    /// those of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^n)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, even if the parts of $x$ have very different sizes.
    ///
    /// Special cases:
    /// - $f(x,0)=1.0+0.0i$ for any $x$, even if a part of $x$ is NaN
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$,
    ///   and $0.0+0.0i$ if $n<0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$ if $n$ is not 0
    /// - If $x$ is infinite or zero, let $t$ be its argument, with the special cases of
    ///   [`ComplexFloat::arg_prec_round`]. If $n>0$ and $x$ is infinite, or if $n<0$ and $x$ is
    ///   zero, the parts of $f(x,n)$ are infinities with the signs of $\cos(nt)$ and $\sin(nt)$,
    ///   but a part is zero if its cosine or sine is. In the other cases, they are zeros with those
    ///   signs
    ///
    /// If the real or the imaginary part of the power is zero because $\cos(nt)$ or $\sin(nt)$ is,
    /// its sign doesn't depend on the rounding mode. It is the sign that the part would have if a
    /// zero part of $x$, or a finite part of an infinite $x$, were replaced by a tiny number with
    /// the same sign. If there is no such part, as for $(1+i)^2$, the zero is positive.
    ///
    /// The powers of an infinite $x$ depend only on its argument, so $(\infty+i)^2=\infty+0.0i$,
    /// while [`ComplexFloat::square_prec_round`] multiplies the parts and gives $\infty+\infty i$.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_integer_prec`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::pow_integer_round`]
    /// instead. If both of these things are true, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.clone()
    ///         .pow_integer_prec_round(Integer::from(-3), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec_round(Integer::from(-3), 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.017425835-0.0449i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_integer_prec_round(
        self,
        n: Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_integer_helper(&self, &n, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by value and the [`Integer`] by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^n)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, even if the parts of $x$ have very different sizes.
    ///
    /// Special cases:
    /// - $f(x,0)=1.0+0.0i$ for any $x$, even if a part of $x$ is NaN
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$,
    ///   and $0.0+0.0i$ if $n<0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$ if $n$ is not 0
    /// - If $x$ is infinite or zero, let $t$ be its argument, with the special cases of
    ///   [`ComplexFloat::arg_prec_round`]. If $n>0$ and $x$ is infinite, or if $n<0$ and $x$ is
    ///   zero, the parts of $f(x,n)$ are infinities with the signs of $\cos(nt)$ and $\sin(nt)$,
    ///   but a part is zero if its cosine or sine is. In the other cases, they are zeros with those
    ///   signs
    ///
    /// If the real or the imaginary part of the power is zero because $\cos(nt)$ or $\sin(nt)$ is,
    /// its sign doesn't depend on the rounding mode. It is the sign that the part would have if a
    /// zero part of $x$, or a finite part of an infinite $x$, were replaced by a tiny number with
    /// the same sign. If there is no such part, as for $(1+i)^2$, the zero is positive.
    ///
    /// The powers of an infinite $x$ depend only on its argument, so $(\infty+i)^2=\infty+0.0i$,
    /// while [`ComplexFloat::square_prec_round`] multiplies the parts and gives $\infty+\infty i$.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_integer_prec_val_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::pow_integer_round_val_ref`] instead. If both of these things are true,
    /// consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.clone()
    ///         .pow_integer_prec_round_val_ref(&Integer::from(-3), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_integer_prec_round_val_ref(&Integer::from(-3), 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.017425835-0.0449i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_integer_prec_round_val_ref(
        self,
        n: &Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_integer_helper(&self, n, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexFloat`] is taken by reference and the [`Integer`] by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^n)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, even if the parts of $x$ have very different sizes.
    ///
    /// Special cases:
    /// - $f(x,0)=1.0+0.0i$ for any $x$, even if a part of $x$ is NaN
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$,
    ///   and $0.0+0.0i$ if $n<0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$ if $n$ is not 0
    /// - If $x$ is infinite or zero, let $t$ be its argument, with the special cases of
    ///   [`ComplexFloat::arg_prec_round`]. If $n>0$ and $x$ is infinite, or if $n<0$ and $x$ is
    ///   zero, the parts of $f(x,n)$ are infinities with the signs of $\cos(nt)$ and $\sin(nt)$,
    ///   but a part is zero if its cosine or sine is. In the other cases, they are zeros with those
    ///   signs
    ///
    /// If the real or the imaginary part of the power is zero because $\cos(nt)$ or $\sin(nt)$ is,
    /// its sign doesn't depend on the rounding mode. It is the sign that the part would have if a
    /// zero part of $x$, or a finite part of an infinite $x$, were replaced by a tiny number with
    /// the same sign. If there is no such part, as for $(1+i)^2$, the zero is positive.
    ///
    /// The powers of an infinite $x$ depend only on its argument, so $(\infty+i)^2=\infty+0.0i$,
    /// while [`ComplexFloat::square_prec_round`] multiplies the parts and gives $\infty+\infty i$.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_integer_prec_ref_val`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::pow_integer_round_ref_val`] instead. If both of these things are true,
    /// consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_integer_prec_round_ref_val(Integer::from(-3), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_integer_prec_round_ref_val(Integer::from(-3), 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.017425835-0.0449i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_integer_prec_round_ref_val(
        &self,
        n: Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_integer_helper(self, &n, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Both are taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded power are less than, equal to, or
    /// greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^n)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, even if the parts of $x$ have very different sizes.
    ///
    /// Special cases:
    /// - $f(x,0)=1.0+0.0i$ for any $x$, even if a part of $x$ is NaN
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$,
    ///   and $0.0+0.0i$ if $n<0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$ if $n$ is not 0
    /// - If $x$ is infinite or zero, let $t$ be its argument, with the special cases of
    ///   [`ComplexFloat::arg_prec_round`]. If $n>0$ and $x$ is infinite, or if $n<0$ and $x$ is
    ///   zero, the parts of $f(x,n)$ are infinities with the signs of $\cos(nt)$ and $\sin(nt)$,
    ///   but a part is zero if its cosine or sine is. In the other cases, they are zeros with those
    ///   signs
    ///
    /// If the real or the imaginary part of the power is zero because $\cos(nt)$ or $\sin(nt)$ is,
    /// its sign doesn't depend on the rounding mode. It is the sign that the part would have if a
    /// zero part of $x$, or a finite part of an infinite $x$, were replaced by a tiny number with
    /// the same sign. If there is no such part, as for $(1+i)^2$, the zero is positive.
    ///
    /// The powers of an infinite $x$ depend only on its argument, so $(\infty+i)^2=\infty+0.0i$,
    /// while [`ComplexFloat::square_prec_round`] multiplies the parts and gives $\infty+\infty i$.
    ///
    /// Each part may overflow or underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_integer_prec_ref_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::pow_integer_round_ref_ref`] instead. If both of these things are true,
    /// consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_integer_prec_round_ref_ref(&Integer::from(-3), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_integer_prec_round_ref_ref(&Integer::from(-3), 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.017425835-0.0449i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_integer_prec_round_ref_ref(
        &self,
        n: &Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_integer_helper(self, n, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`] in place, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`Integer`] is taken by value. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded power are less than, equal
    /// to, or greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^n)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_integer_prec_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::pow_integer_round_assign`] instead. If both of these things are true,
    /// consider using [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.pow_integer_prec_round_assign(Integer::from(-3), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.pow_integer_prec_round_assign(Integer::from(-3), 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.017425835-0.0449i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_integer_prec_round_assign(
        &mut self,
        n: Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_integer_helper(self, &n, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`] in place, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. The [`Integer`] is taken by reference. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded power are less than, equal
    /// to, or greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^n)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::pow_integer_prec_assign_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`ComplexFloat::pow_integer_round_assign_ref`] instead. If both of these things are true,
    /// consider using [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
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
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.pow_integer_prec_round_assign_ref(&Integer::from(-3), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.pow_integer_prec_round_assign_ref(&Integer::from(-3), 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.017425835-0.0449i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_integer_prec_round_assign_ref(
        &mut self,
        n: &Integer,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_integer_helper(self, n, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. Both are taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded power are less than, equal
    /// to, or greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $p_i$ in place of $\Re(x^n)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_integer_prec_round`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_integer_prec(Integer::from(-3), 5, 20);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec(Integer::from(-3), 20, 5);
    /// assert_eq!(z.to_string(), "-0.017425835-0.0449i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_integer_prec(
        self,
        n: Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_integer_helper(&self, &n, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexFloat`] is taken by value and the [`Integer`] by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded power are less than, equal to, or greater than those of the exact
    /// power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $p_i$ in place of $\Re(x^n)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_integer_prec_round_val_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .pow_integer_prec_val_ref(&Integer::from(-3), 5, 20);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec_val_ref(&Integer::from(-3), 20, 5);
    /// assert_eq!(z.to_string(), "-0.017425835-0.0449i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_integer_prec_val_ref(
        self,
        n: &Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_integer_helper(&self, n, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. The [`ComplexFloat`] is taken by reference and the [`Integer`] by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded power are less than, equal to, or greater than those of the exact power.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $p_i$ in place of $\Re(x^n)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_integer_prec_round_ref_val`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec_ref_val(Integer::from(-3), 5, 20);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec_ref_val(Integer::from(-3), 20, 5);
    /// assert_eq!(z.to_string(), "-0.017425835-0.0449i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_integer_prec_ref_val(
        &self,
        n: Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_integer_helper(self, &n, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. Both are taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded power are less than, equal
    /// to, or greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $p_i$ in place of $\Re(x^n)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_integer_prec_round_ref_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec_ref_ref(&Integer::from(-3), 5, 20);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec_ref_ref(&Integer::from(-3), 20, 5);
    /// assert_eq!(z.to_string(), "-0.017425835-0.0449i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_integer_prec_ref_ref(
        &self,
        n: &Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_integer_helper(self, n, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`] in place, rounding the real part of
    /// the result to the nearest value with `prec_re` bits, and the imaginary part to the nearest
    /// value with `prec_im` bits. The [`Integer`] is taken by value. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $p_i$ in place of $\Re(x^n)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_integer_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_integer_prec_assign(Integer::from(-3), 5, 20);
    /// assert_eq!(x.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_integer_prec_assign(Integer::from(-3), 20, 5);
    /// assert_eq!(x.to_string(), "-0.017425835-0.0449i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_integer_prec_assign(
        &mut self,
        n: Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_integer_helper(self, &n, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`] in place, rounding the real part of
    /// the result to the nearest value with `prec_re` bits, and the imaginary part to the nearest
    /// value with `prec_im` bits. The [`Integer`] is taken by reference. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $p_i$ in place of $\Re(x^n)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::pow_integer_prec_round_assign_ref`] instead. If you want both parts to have
    /// the precision of the most precise part of the input, consider using
    /// [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self`, and $m$ is the number of significant
    /// bits of the exponent.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_integer_prec_assign_ref(&Integer::from(-3), 5, 20);
    /// assert_eq!(x.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_integer_prec_assign_ref(&Integer::from(-3), 20, 5);
    /// assert_eq!(x.to_string(), "-0.017425835-0.0449i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn pow_integer_prec_assign_ref(
        &mut self,
        n: &Integer,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_integer_helper(self, n, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. Both are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m_r,m_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $m_i$ in place of $\Re(x^n)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_integer_prec_round`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $m$ is the number of significant bits of the exponent.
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
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .pow_integer_round(Integer::from(-3), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.01742584305-0.04545934359i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_round(Integer::from(-3), Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.01742584305-0.04545934405i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_integer_round(
        self,
        n: Integer,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        pow_integer_helper(&self, &n, (prec, prec), (rm_re, rm_im))
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// value and the [`Integer`] by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded power are less than, equal to, or
    /// greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m_r,m_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $m_i$ in place of $\Re(x^n)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_integer_prec_round_val_ref`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $m$ is the number of significant bits of the exponent.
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
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.clone()
    ///         .pow_integer_round_val_ref(&Integer::from(-3), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.01742584305-0.04545934359i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_round_val_ref(&Integer::from(-3), Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.01742584305-0.04545934405i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_integer_round_val_ref(
        self,
        n: &Integer,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        pow_integer_helper(&self, n, (prec, prec), (rm_re, rm_im))
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. The [`ComplexFloat`] is taken by
    /// reference and the [`Integer`] by value. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded power are less than, equal to, or
    /// greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m_r,m_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $m_i$ in place of $\Re(x^n)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_integer_prec_round_ref_val`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $m$ is the number of significant bits of the exponent.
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
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_integer_round_ref_val(Integer::from(-3), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.01742584305-0.04545934359i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_round_ref_val(Integer::from(-3), Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.01742584305-0.04545934405i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_integer_round_ref_val(
        &self,
        n: Integer,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        pow_integer_helper(self, &n, (prec, prec), (rm_re, rm_im))
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding the real part of the
    /// result with `rm_re` and the imaginary part with `rm_im`. Both are taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,m_r,m_i) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $m_i$ in place of $\Re(x^n)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_integer_prec_round_ref_ref`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`pow`](Pow::pow) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $m$ is the number of significant bits of the exponent.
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
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_integer_round_ref_ref(&Integer::from(-3), Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.01742584305-0.04545934359i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_round_ref_ref(&Integer::from(-3), Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.01742584305-0.04545934405i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_integer_round_ref_ref(
        &self,
        n: &Integer,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        pow_integer_helper(self, n, (prec, prec), (rm_re, rm_im))
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`] in place, rounding the real part of
    /// the result with `rm_re` and the imaginary part with `rm_im`. The [`Integer`] is taken by
    /// value. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded power are less than, equal to, or greater than those of the exact power.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $m_i$ in place of $\Re(x^n)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_integer_prec_round_assign`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $m$ is the number of significant bits of the exponent.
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
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_integer_round_assign(Integer::from(-3), Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.01742584305-0.04545934359i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_integer_round_assign(Integer::from(-3), Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.01742584305-0.04545934405i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_integer_round_assign(
        &mut self,
        n: Integer,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = pow_integer_helper(self, &n, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`] in place, rounding the real part of
    /// the result with `rm_re` and the imaginary part with `rm_im`. The [`Integer`] is taken by
    /// reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts
    /// of the rounded power are less than, equal to, or greater than those of the exact power.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p+1}$.
    /// - If $\Re(x^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ and $m_i$ in place of $\Re(x^n)$ and
    ///   $m_r$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_integer_prec_round_assign_ref`] instead. If you know you'll be using
    /// `Nearest` for both parts, consider using [`pow_assign`](PowAssign::pow_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $m$ is the number of significant bits of the exponent.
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
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_integer_round_assign_ref(&Integer::from(-3), Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.01742584305-0.04545934359i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_integer_round_assign_ref(&Integer::from(-3), Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.01742584305-0.04545934405i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_integer_round_assign_ref(
        &mut self,
        n: &Integer,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let (z, o_re, o_im) = pow_integer_helper(self, n, (prec, prec), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }
}

impl Pow<Integer> for ComplexFloat {
    type Output = Self;

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding both parts of the result
    /// to the nearest value. Both are taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ in place of $\Re(x^n)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::pow_integer_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_integer_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::pow_integer_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $m$ is the number of significant bits of the exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .pow(Integer::from(-3))
    ///         .to_string(),
    ///     "-0.01742584305-0.04545934405i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.000")
    ///         .unwrap()
    ///         .pow(Integer::from(-3))
    ///         .to_string(),
    ///     "0.031-0.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i")
    ///         .unwrap()
    ///         .pow(Integer::from(-3))
    ///         .to_string(),
    ///     "-0.0+1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .pow(Integer::from(-3))
    ///         .to_string(),
    ///     "-0.0-0.0i"
    /// );
    /// ```
    #[inline]
    fn pow(self, n: Integer) -> Self {
        self.pow_integer_round(n, Nearest, Nearest).0
    }
}

impl Pow<&Integer> for ComplexFloat {
    type Output = Self;

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding both parts of the result
    /// to the nearest value. The [`ComplexFloat`] is taken by value and the [`Integer`] by
    /// reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ in place of $\Re(x^n)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::pow_integer_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_integer_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::pow_integer_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $m$ is the number of significant bits of the exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .pow(&Integer::from(-3))
    ///         .to_string(),
    ///     "-0.01742584305-0.04545934405i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("3.000")
    ///         .unwrap()
    ///         .pow(&Integer::from(-3))
    ///         .to_string(),
    ///     "0.031-0.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i")
    ///         .unwrap()
    ///         .pow(&Integer::from(-3))
    ///         .to_string(),
    ///     "-0.0+1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .pow(&Integer::from(-3))
    ///         .to_string(),
    ///     "-0.0-0.0i"
    /// );
    /// ```
    #[inline]
    fn pow(self, n: &Integer) -> Self {
        self.pow_integer_round_val_ref(n, Nearest, Nearest).0
    }
}

impl Pow<Integer> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding both parts of the result
    /// to the nearest value. The [`ComplexFloat`] is taken by reference and the [`Integer`] by
    /// value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ in place of $\Re(x^n)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::pow_integer_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_integer_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::pow_integer_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $m$ is the number of significant bits of the exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .pow(Integer::from(-3))
    ///         .to_string(),
    ///     "-0.01742584305-0.04545934405i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.000").unwrap())
    ///         .pow(Integer::from(-3))
    ///         .to_string(),
    ///     "0.031-0.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .pow(Integer::from(-3))
    ///         .to_string(),
    ///     "-0.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .pow(Integer::from(-3))
    ///         .to_string(),
    ///     "-0.0-0.0i"
    /// );
    /// ```
    #[inline]
    fn pow(self, n: Integer) -> ComplexFloat {
        self.pow_integer_round_ref_val(n, Nearest, Nearest).0
    }
}

impl Pow<&Integer> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Raises a [`ComplexFloat`] to the power of an [`Integer`], rounding both parts of the result
    /// to the nearest value. Both are taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n) = x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ in place of $\Re(x^n)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using [`ComplexFloat::pow_integer_round`]
    /// instead. If you want to specify the output precisions, consider using
    /// [`ComplexFloat::pow_integer_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::pow_integer_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $m$ is the number of significant bits of the exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::Pow;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .pow(&Integer::from(-3))
    ///         .to_string(),
    ///     "-0.01742584305-0.04545934405i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("3.000").unwrap())
    ///         .pow(&Integer::from(-3))
    ///         .to_string(),
    ///     "0.031-0.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .pow(&Integer::from(-3))
    ///         .to_string(),
    ///     "-0.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .pow(&Integer::from(-3))
    ///         .to_string(),
    ///     "-0.0-0.0i"
    /// );
    /// ```
    #[inline]
    fn pow(self, n: &Integer) -> ComplexFloat {
        self.pow_integer_round_ref_ref(n, Nearest, Nearest).0
    }
}

impl PowAssign<Integer> for ComplexFloat {
    /// Raises a [`ComplexFloat`] to the power of an [`Integer`] in place, rounding both parts of
    /// the result to the nearest value. The [`Integer`] is taken by value.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ in place of $\Re(x^n)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::pow_integer_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::pow_integer_prec_assign`]. If you want both of
    /// these things, consider using [`ComplexFloat::pow_integer_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $m$ is the number of significant bits of the exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::PowAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.pow_assign(Integer::from(-3));
    /// assert_eq!(x.to_string(), "-0.01742584305-0.04545934405i");
    /// ```
    #[inline]
    fn pow_assign(&mut self, n: Integer) {
        self.pow_integer_round_assign(n, Nearest, Nearest);
    }
}

impl PowAssign<&Integer> for ComplexFloat {
    /// Raises a [`ComplexFloat`] to the power of an [`Integer`] in place, rounding both parts of
    /// the result to the nearest value. The [`Integer`] is taken by reference.
    ///
    /// Both parts of the output have the same precision: the maximum of the precisions of the parts
    /// of the input. If a part of the power is equidistant from two [`Float`](crate::Float)s with
    /// that precision, the one with fewer 1s in its binary expansion is chosen. See
    /// [`RoundingMode`] for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^n)|\rfloor-p}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^n)$ in place of $\Re(x^n)$.
    ///
    /// Here $p$ is the precision of the output.
    ///
    /// See [`ComplexFloat::pow_integer_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use other rounding modes, consider using
    /// [`ComplexFloat::pow_integer_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::pow_integer_prec_assign`]. If you want both of
    /// these things, consider using [`ComplexFloat::pow_integer_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(m(n + m) \log (n + m) \log\log (n + m))$
    ///
    /// $M(n, m) = O((n + m) \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum number of significant bits
    /// of the parts of `self`, and $m$ is the number of significant bits of the exponent.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::PowAssign;
    /// use malachite_float::ComplexFloat;
    /// use malachite_nz::integer::Integer;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.pow_assign(&Integer::from(-3));
    /// assert_eq!(x.to_string(), "-0.01742584305-0.04545934405i");
    /// ```
    #[inline]
    fn pow_assign(&mut self, n: &Integer) {
        self.pow_integer_round_assign_ref(n, Nearest, Nearest);
    }
}
