// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::exponential::ln::{abs_squared_terms, unrounded_ln_abs};
use crate::complex_big_exponent_float::exponential::log_base::*;
use crate::complex_float::arithmetic::square::square_prec_of;
use crate::complex_float::exponential::ln::special_real_part;
use crate::{ComplexFloat, Float};
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::Abs;
use malachite_base::num::basic::traits::{NaN, NegativeOne, NegativeZero, One, OneHalf, Two, Zero};
use malachite_base::num::exponential::traits::{LogBase, LogBaseAssign};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// The argument of a + bi, divided by ln(b).
pub(crate) fn log_arg_prec_round(
    a: &Float,
    b: &Float,
    base_with_ln: &BaseWithLn<'_>,
    prec: u64,
    rm: RoundingMode,
) -> (Float, Ordering) {
    if a.is_nan() || b.is_nan() {
        return (Float::NAN, Equal);
    }
    let big_a = if *b == 0u32 {
        // Only the sign of a matters, even if a is zero.
        if a.is_sign_positive() {
            BigExponentFloat::ONE
        } else {
            BigExponentFloat::NEGATIVE_ONE
        }
    } else {
        BigExponentFloat::from(a)
    };
    let negative = b.is_sign_negative();
    let big_b = BigExponentFloat::from(b).abs();
    let arg = unrounded_log_arg(
        |w| big_b.atan2_prec_ref_ref(&big_a, w).0,
        base_with_ln,
        prec,
    );
    if arg == 0u32 {
        let zero = if negative == base_with_ln.base().is_less_than_1() {
            Float::ZERO
        } else {
            Float::NEGATIVE_ZERO
        };
        return (zero, Equal);
    }
    Float::from_big_exponent_float_prec_round(if negative { -arg } else { arg }, prec, rm)
}

// The real part of the base-b logarithm of a complex number, one of whose parts is infinite or NaN.
pub(crate) fn special_log_real_part(x: &ComplexFloat, base: ComplexLogBase<'_>) -> Float {
    let real = special_real_part(x);
    if base.is_less_than_1() { -real } else { real }
}

// The logarithm of 1 in a base less than 1 is a negative zero if the base is a `Float`, but not if
// it is a power of 2, as for the logarithms of `Float`s. A zero that comes from an underflow keeps
// its sign.
pub(crate) fn with_zero_sign(real: Float, o: Ordering, base: ComplexLogBase<'_>) -> Float {
    if real == 0u32
        && o == Equal
        && matches!(base, ComplexLogBase::BigExponentFloat(_))
        && base.is_less_than_1()
    {
        Float::NEGATIVE_ZERO
    } else {
        real
    }
}

// The logarithm of a complex number z in a special base, where z is a + bi, or a + bi + 1, in which
// case `real` takes this into account. If the base is 0 or infinity, the parts are those of ln(z)
// divided by an infinity, and `real` computes the real part for finite a and b.
pub(crate) fn special_float_base_log<F: FnOnce() -> Float>(
    (a, b): (&Float, &Float),
    base: &Float,
    special: SpecialLogBase,
    real: F,
) -> ComplexFloat {
    if special == SpecialLogBase::Invalid {
        return ComplexFloat::NAN;
    }
    ComplexFloat {
        real: if a.is_finite() && b.is_finite() {
            real()
        } else {
            Float::NAN
        },
        imaginary: if a.is_nan() || b.is_nan() {
            Float::NAN
        } else if b.is_sign_negative() == (*base == 0u32) {
            Float::ZERO
        } else {
            Float::NEGATIVE_ZERO
        },
    }
}

// A number whose logarithm has the same sign as x, or which is 0 if x is infinite.
pub(crate) fn with_ln_sign(x: &BigExponentFloat) -> Float {
    if x.is_infinite() {
        Float::ZERO
    } else {
        match x.partial_cmp(&0u32).unwrap() {
            Less => Float::ONE_HALF,
            Equal => Float::ONE,
            Greater => Float::TWO,
        }
    }
}

pub(crate) fn log_float_base_helper(
    x: &ComplexFloat,
    base: &Float,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    let big_base = BigExponentFloat::from(base);
    match ComplexLogBase::from_big_exponent_float(&big_base) {
        Ok(base) => log_helper(x, base, precs, rms),
        Err(special) => {
            assert_ne!(precs.0, 0);
            assert_ne!(precs.1, 0);
            let (a, b) = (&x.real, &x.imaginary);
            let z = special_float_base_log((a, b), base, special, || {
                let (terms, offsets) =
                    abs_squared_terms(&BigExponentFloat::from(a), &BigExponentFloat::from(b));
                with_ln_sign(&unrounded_ln_abs(&terms, &offsets, 1))
                    .log_base_float_base_prec(base, 1)
                    .0
            });
            (z, Equal, Equal)
        }
    }
}

pub(crate) fn log_helper(
    x: &ComplexFloat,
    base: ComplexLogBase<'_>,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    let base_with_ln = BaseWithLn::new(base);
    let (real, o_re) = if a.is_finite() && b.is_finite() {
        let (terms, offsets) =
            abs_squared_terms(&BigExponentFloat::from(a), &BigExponentFloat::from(b));
        Float::from_big_exponent_float_prec_round(
            unrounded_log_abs(&terms, &offsets, &base_with_ln, prec_re),
            prec_re,
            rm_re,
        )
    } else {
        (special_log_real_part(x, base), Equal)
    };
    let real = with_zero_sign(real, o_re, base);
    let (imaginary, o_im) = log_arg_prec_round(a, b, &base_with_ln, prec_im, rm_im);
    (ComplexFloat { real, imaginary }, o_re, o_im)
}

impl ComplexFloat {
    /// Computes $\log_b x$, where $x$ is a [`ComplexFloat`] and $b$ is a [`u64`] greater than 1,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,b,p_r,p_i,m_r,m_i) = \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b x)$, $p_r$, and $m_r$.
    ///
    /// If $x=c+di$, the result is $\log_b|x|+(\arg(x)/\ln b)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $x$ divided by $\ln b$, and its branch cut
    /// is the negative real axis. The real part is accurate even if $|x|$ is close to 1. Each part
    /// is rounded only once.
    ///
    /// The real part is rational if and only if $|x|^2$ is a rational power of $b$: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// Special cases:
    /// - If $x$ is zero, the real part is $-\infty$
    /// - If a part of $x$ is infinite, the real part is $\infty$, even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - If $|x|=1$, the real part is 0.0
    /// - The imaginary part is $\arg(x)/\ln b$, where the special cases of the argument are those
    ///   of [`ComplexFloat::arg_prec_round`]. In particular, if $c<0$ and $d$ is zero, the sign of
    ///   $d$ determines whether it is $\pi/\ln b$ or $-\pi/\ln b$
    ///
    /// The result never overflows. Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::log_base_prec`] instead. If you want both parts to have the precision of the
    /// most precise part of the input, consider using [`ComplexFloat::log_base_round`] instead. If
    /// both of these things are true, consider using [`log_base`](LogBase::log_base) instead.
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
    /// Panics if `prec_re` or `prec_im` is zero, if `base` is less than 2, or if a rounding mode is
    /// `Exact` but the corresponding part of the result cannot be represented exactly with the
    /// given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().log_base_prec_round(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.906-1.3187351i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_prec_round(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.91703224-1.31i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_prec_round(
        self,
        base: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        log_helper(
            &self,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Computes $\log_b x$, where $x$ is a [`ComplexFloat`] and $b$ is a [`u64`] greater than 1,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The [`ComplexFloat`] is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded value are less than, equal to, or greater than those of the exact value. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,b,p_r,p_i,m_r,m_i) = \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b x)$, $p_r$, and $m_r$.
    ///
    /// If $x=c+di$, the result is $\log_b|x|+(\arg(x)/\ln b)i$, where the argument is in
    /// $(-\pi,\pi]$: this is the principal logarithm of $x$ divided by $\ln b$, and its branch cut
    /// is the negative real axis. The real part is accurate even if $|x|$ is close to 1. Each part
    /// is rounded only once.
    ///
    /// The real part is rational if and only if $|x|^2$ is a rational power of $b$: for example,
    /// the real part of $\log_{10}(3+i)$ is 1/2. The imaginary part is irrational unless it is
    /// zero.
    ///
    /// Special cases:
    /// - If $x$ is zero, the real part is $-\infty$
    /// - If a part of $x$ is infinite, the real part is $\infty$, even if the other part is NaN
    /// - Otherwise, if a part of $x$ is NaN, both parts are NaN
    /// - If $|x|=1$, the real part is 0.0
    /// - The imaginary part is $\arg(x)/\ln b$, where the special cases of the argument are those
    ///   of [`ComplexFloat::arg_prec_round`]. In particular, if $c<0$ and $d$ is zero, the sign of
    ///   $d$ determines whether it is $\pi/\ln b$ or $-\pi/\ln b$
    ///
    /// The result never overflows. Each part may underflow; this is handled as in
    /// [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::log_base_prec_ref`] instead. If you want both parts to have the precision of
    /// the most precise part of the input, consider using [`ComplexFloat::log_base_round_ref`]
    /// instead. If both of these things are true, consider using [`log_base`](LogBase::log_base)
    /// instead.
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
    /// Panics if `prec_re` or `prec_im` is zero, if `base` is less than 2, or if a rounding mode is
    /// `Exact` but the corresponding part of the result cannot be represented exactly with the
    /// given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.log_base_prec_round_ref(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.906-1.3187351i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_prec_round_ref(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.91703224-1.31i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_prec_round_ref(
        &self,
        base: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        log_helper(
            self,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (rm_re, rm_im),
        )
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\log_b x$, where $b$ is a [`u64`] greater than 1,
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexFloat::log_base_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::log_base_prec_assign`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using
    /// [`ComplexFloat::log_base_round_assign`] instead. If both of these things are true, consider
    /// using [`log_base_assign`](LogBaseAssign::log_base_assign) instead.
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
    /// Panics if `prec_re` or `prec_im` is zero, if `base` is less than 2, or if a rounding mode is
    /// `Exact` but the corresponding part of the result cannot be represented exactly with the
    /// given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_prec_round_assign(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.906-1.3187351i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_prec_round_assign(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.91703224-1.31i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn log_base_prec_round_assign(
        &mut self,
        base: u64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = log_helper(
            self,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }

    /// Computes $\log_b x$, where $x$ is a [`ComplexFloat`] and $b$ is a [`u64`] greater than 1,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded value are less than, equal to, or greater than those of the exact value.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,b,p_r,p_i) = \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$ and $p_i$ in place of $\Re(\log_b
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::log_base_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_prec_round`] instead. If you want both parts to have the precision
    /// of the most precise part of the input, consider using [`log_base`](LogBase::log_base)
    /// instead.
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
    /// Panics if `prec_re` or `prec_im` is zero, or if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().log_base_prec(3, 5, 20);
    /// assert_eq!(z.to_string(), "0.906-1.3187351i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_prec(3, 20, 5);
    /// assert_eq!(z.to_string(), "0.91703224-1.31i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_prec(
        self,
        base: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        log_helper(
            &self,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Computes $\log_b x$, where $x$ is a [`ComplexFloat`] and $b$ is a [`u64`] greater than 1,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`ComplexFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,b,p_r,p_i) = \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$ and $p_i$ in place of $\Re(\log_b
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::log_base_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_prec_round_ref`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`log_base`](LogBase::log_base) instead.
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
    /// Panics if `prec_re` or `prec_im` is zero, or if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.log_base_prec_ref(3, 5, 20);
    /// assert_eq!(z.to_string(), "0.906-1.3187351i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_prec_ref(3, 20, 5);
    /// assert_eq!(z.to_string(), "0.91703224-1.31i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    #[inline]
    pub fn log_base_prec_ref(
        &self,
        base: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        log_helper(
            self,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (Nearest, Nearest),
        )
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\log_b x$, where $b$ is a [`u64`] greater than 1,
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$ and $p_i$ in place of $\Re(\log_b
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexFloat::log_base_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_prec_round_assign`] instead. If you want both parts to have the
    /// precision of the most precise part of the input, consider using
    /// [`log_base_assign`](LogBaseAssign::log_base_assign) instead.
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
    /// Panics if `prec_re` or `prec_im` is zero, or if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_prec_assign(3, 5, 20);
    /// assert_eq!(x.to_string(), "0.906-1.3187351i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_prec_assign(3, 20, 5);
    /// assert_eq!(x.to_string(), "0.91703224-1.31i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    /// ```
    pub fn log_base_prec_assign(
        &mut self,
        base: u64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = log_helper(
            self,
            ComplexLogBase::from_unsigned(base),
            (prec_re, prec_im),
            (Nearest, Nearest),
        );
        (o_re, o_im)
    }

    /// Computes $\log_b x$, where $x$ is a [`ComplexFloat`] and $b$ is a [`u64`] greater than 1,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded value are less than, equal to, or greater than
    /// those of the exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,b,m_r,m_i) = \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::log_base_prec_round`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`log_base`](LogBase::log_base) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `base` is less than 2, or if a rounding mode is `Exact` but the corresponding part
    /// of the result cannot be represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().log_base_round(3, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.9170320183-1.318735480i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_round(3, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.9170320258-1.318735495i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn log_base_round(
        self,
        base: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(&self);
        log_helper(
            &self,
            ComplexLogBase::from_unsigned(base),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Computes $\log_b x$, where $x$ is a [`ComplexFloat`] and $b$ is a [`u64`] greater than 1,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the real and imaginary parts of the rounded value are less than, equal to, or
    /// greater than those of the exact value. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,b,m_r,m_i) = \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::log_base_prec_round_ref`] instead. If you know you'll be using `Nearest` for
    /// both parts, consider using [`log_base`](LogBase::log_base) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `base` is less than 2, or if a rounding mode is `Exact` but the corresponding part
    /// of the result cannot be represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.log_base_round_ref(3, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.9170320183-1.318735480i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_round_ref(3, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.9170320258-1.318735495i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn log_base_round_ref(
        &self,
        base: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let prec = square_prec_of(self);
        log_helper(
            self,
            ComplexLogBase::from_unsigned(base),
            (prec, prec),
            (rm_re, rm_im),
        )
    }

    /// Replaces a [`ComplexFloat`] $x$ with $\log_b x$, where $b$ is a [`u64`] greater than 1,
    /// rounding the real part of the result with `rm_re` and the imaginary part with `rm_im`. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// value are less than, equal to, or greater than those of the exact value. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of the parts of
    /// the input. See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r+1}$.
    /// - If $\Re(\log_b x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\log_b x)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::log_base_prec_round_assign`] instead. If you know you'll be using `Nearest`
    /// for both parts, consider using [`log_base_assign`](LogBaseAssign::log_base_assign) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `base` is less than 2, or if a rounding mode is `Exact` but the corresponding part
    /// of the result cannot be represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_round_assign(3, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.9170320183-1.318735480i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_round_assign(3, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.9170320258-1.318735495i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn log_base_round_assign(
        &mut self,
        base: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let prec = square_prec_of(self);
        let o_re;
        let o_im;
        (*self, o_re, o_im) = log_helper(
            self,
            ComplexLogBase::from_unsigned(base),
            (prec, prec),
            (rm_re, rm_im),
        );
        (o_re, o_im)
    }
}

impl LogBase<u64> for ComplexFloat {
    type Output = Self;

    /// Computes $\log_b x$, where $x$ is a [`ComplexFloat`] taken by value, and $b$ is a [`u64`]
    /// greater than 1. Both parts of the result have the precision of the most precise part of the
    /// input, and are rounded to the nearest values of that precision.
    ///
    /// $$
    /// f(x,b) = \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$ and $p_i$ in place of $\Re(\log_b
    ///   x)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_round`] instead. If you want to specify the output precisions,
    /// consider using [`ComplexFloat::log_base_prec`]. If you want both of these things, consider
    /// using [`ComplexFloat::log_base_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::LogBase;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .log_base(3)
    ///         .to_string(),
    ///     "0.9170320258-1.318735495i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("9.000")
    ///         .unwrap()
    ///         .log_base(3)
    ///         .to_string(),
    ///     "2.00"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.000i")
    ///         .unwrap()
    ///         .log_base(3)
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-Infinity+2.0i")
    ///         .unwrap()
    ///         .log_base(3)
    ///         .to_string(),
    ///     "Infinity+2.0i"
    /// );
    /// ```
    #[inline]
    fn log_base(self, base: u64) -> Self {
        self.log_base_round(base, Nearest, Nearest).0
    }
}

impl LogBase<u64> for &ComplexFloat {
    type Output = ComplexFloat;

    /// Computes $\log_b x$, where $x$ is a [`ComplexFloat`] taken by reference, and $b$ is a
    /// [`u64`] greater than 1. Both parts of the result have the precision of the most precise part
    /// of the input, and are rounded to the nearest values of that precision.
    ///
    /// $$
    /// f(x,b) = \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$ and $p_i$ in place of $\Re(\log_b
    ///   x)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_round`] instead. If you want to specify the output precisions,
    /// consider using [`ComplexFloat::log_base_prec`]. If you want both of these things, consider
    /// using [`ComplexFloat::log_base_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::LogBase;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .log_base(3)
    ///         .to_string(),
    ///     "0.9170320258-1.318735495i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("9.000").unwrap())
    ///         .log_base(3)
    ///         .to_string(),
    ///     "2.00"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.000i").unwrap())
    ///         .log_base(3)
    ///         .to_string(),
    ///     "1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-Infinity+2.0i").unwrap())
    ///         .log_base(3)
    ///         .to_string(),
    ///     "Infinity+2.0i"
    /// );
    /// ```
    #[inline]
    fn log_base(self, base: u64) -> ComplexFloat {
        self.log_base_round_ref(base, Nearest, Nearest).0
    }
}

impl LogBaseAssign<u64> for ComplexFloat {
    /// Replaces a [`ComplexFloat`] $x$ with $\log_b x$, where $b$ is a [`u64`] greater than 1. Both
    /// parts of the result have the precision of the most precise part of the input, and are
    /// rounded to the nearest values of that precision.
    ///
    /// $$
    /// x \gets \log_b x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\log_b x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\log_b x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\log_b x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\log_b x)$ and $p_i$ in place of $\Re(\log_b
    ///   x)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are both the maximum of the precisions of the parts of the input.
    ///
    /// See [`ComplexFloat::log_base_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::log_base_round_assign`] instead. If you want to specify the output
    /// precisions, consider using [`ComplexFloat::log_base_prec_assign`]. If you want both of these
    /// things, consider using [`ComplexFloat::log_base_prec_round_assign`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `base` is less than 2.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::exponential::traits::LogBaseAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// x.log_base_assign(3);
    /// assert_eq!(x.to_string(), "0.9170320258-1.318735495i");
    /// ```
    #[inline]
    fn log_base_assign(&mut self, base: u64) {
        self.log_base_round_assign(base, Nearest, Nearest);
    }
}
