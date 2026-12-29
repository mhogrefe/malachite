// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;
use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::sum::sum_helper;
use crate::big_exponent_float::exponential::ln::LogBase;
use crate::big_exponent_float::exponential::log_base::dyadic_exact_log;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::exponential::ln::{
    abs_squared_terms, special_real_part, unrounded_ln_abs,
};
use crate::complex_big_exponent_float::rounding::{beside, is_decisive, refine, working_prec};
use core::cell::OnceCell;
use core::cmp::Ordering::{self, *};
use malachite_base::num::arithmetic::traits::{IsPowerOf2, PowerOf2};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{NaN, NegativeOne, One, Two, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::platform::Limb;
use malachite_q::Rational;

// The base b of a complex logarithm: 2^k for a nonzero k, an integer greater than 1 that isn't a
// power of 2, a positive number other than 1, or a rational number greater than 1.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ComplexLogBase<'a> {
    PowerOf2(i64),
    Unsigned(u64),
    BigExponentFloat(&'a BigExponentFloat),
    Rational(&'a Rational),
}

// A base whose logarithm is NaN, zero, or infinite.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum SpecialLogBase {
    // NaN, 1, or a negative number
    Invalid,
    // 0 or infinity
    Limit,
}

impl<'a> ComplexLogBase<'a> {
    pub(crate) fn from_big_exponent_float(
        base: &'a BigExponentFloat,
    ) -> Result<Self, SpecialLogBase> {
        if base.is_nan() || *base < 0u32 || *base == 1u32 {
            Err(SpecialLogBase::Invalid)
        } else if *base == 0u32 || base.is_infinite() {
            Err(SpecialLogBase::Limit)
        } else {
            Ok(Self::BigExponentFloat(base))
        }
    }

    pub(crate) fn from_rational(base: &'a Rational) -> Self {
        assert!(*base > 1u32, "Logarithm base must be greater than 1");
        Self::Rational(base)
    }
}

impl ComplexLogBase<'_> {
    pub(crate) fn from_unsigned(base: u64) -> Self {
        assert!(base > 1, "Logarithm base must be greater than 1");
        if base.is_power_of_2() {
            Self::PowerOf2(i64::from(base.trailing_zeros()))
        } else {
            Self::Unsigned(base)
        }
    }

    pub(crate) fn from_power_of_2(pow: i64) -> Self {
        assert_ne!(pow, 0, "Logarithm base must not be 2^0");
        Self::PowerOf2(pow)
    }

    // Whether ln(b) < 0.
    pub(crate) fn is_less_than_1(self) -> bool {
        match self {
            Self::PowerOf2(k) => k < 0,
            Self::Unsigned(_) | Self::Rational(_) => false,
            Self::BigExponentFloat(b) => *b < 1u32,
        }
    }

    // ln(b), rounded to the nearest number with `prec` bits
    fn ln(self, prec: u64) -> BigExponentFloat {
        match self {
            Self::PowerOf2(k) => BigExponentFloat::power_of_2(k).ln_prec(prec).0,
            Self::Unsigned(10) => BigExponentFloat::from(Float::ln_10_prec(prec).0),
            Self::Unsigned(b) => BigExponentFloat::from(b).ln_prec(prec).0,
            Self::BigExponentFloat(b) => b.ln_prec_ref(prec).0,
            Self::Rational(b) => BigExponentFloat::ln_rational_prec_ref(b, prec).0,
        }
    }

    // A number e such that |ln(b)| > 2^e
    fn min_ln_exponent(self) -> Integer {
        match self {
            // ln(2) > 1 / 2
            Self::PowerOf2(_) | Self::Unsigned(_) => Integer::NEGATIVE_ONE,
            _ => self.ln(2).get_exponent().unwrap() - Integer::TWO,
        }
    }

    fn log_prec_round(
        self,
        x: &BigExponentFloat,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        match self {
            Self::PowerOf2(k) => x.log_base_power_of_2_prec_round_ref(k, prec, rm),
            Self::Unsigned(b) => x.log_base_prec_round_ref(b, prec, rm),
            Self::BigExponentFloat(b) => {
                x.log_base_big_exponent_float_base_prec_round_ref(b, prec, rm)
            }
            Self::Rational(b) => x.log_base_rational_base_prec_round_ref(b, prec, rm),
        }
    }

    pub(crate) fn log_rational_prec_round(
        self,
        x: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        match self {
            Self::PowerOf2(k) => {
                BigExponentFloat::log_base_power_of_2_rational_prec_round(x, k, prec, rm)
            }
            Self::Unsigned(b) => BigExponentFloat::log_base_rational_prec_round(x, b, prec, rm),
            Self::BigExponentFloat(b) => {
                BigExponentFloat::log_base_rational_big_exponent_float_base_prec_round_ref(
                    &x, b, prec, rm,
                )
            }
            Self::Rational(b) => {
                BigExponentFloat::log_base_rational_rational_base_prec_round_ref(&x, b, prec, rm)
            }
        }
    }

    // log_b(x), if it is rational. x is finite, positive, and not 1.
    fn exact_log(self, x: &BigExponentFloat) -> Option<Rational> {
        match self {
            Self::PowerOf2(k) => x.is_power_of_2().then(|| {
                Rational::from(x.get_exponent().unwrap() - Integer::ONE) / Rational::from(k)
            }),
            Self::Unsigned(b) => dyadic_exact_log(x, &BigExponentFloat::from(b)),
            Self::BigExponentFloat(b) => dyadic_exact_log(x, b),
            // x is dyadic, so the logarithm is only rational if b is, too.
            Self::Rational(b) => dyadic_exact_log(x, &BigExponentFloat::try_from(b).ok()?),
        }
    }
}

// The base b of a complex logarithm, along with ln(b) if it has been computed. Both parts of the
// logarithm are quotients by ln(b), so they share it.
pub(crate) struct BaseWithLn<'a> {
    base: ComplexLogBase<'a>,
    // A precision, and ln(b) rounded to the nearest number with that precision
    ln: OnceCell<(u64, BigExponentFloat)>,
}

impl<'a> BaseWithLn<'a> {
    pub(crate) const fn new(base: ComplexLogBase<'a>) -> Self {
        Self {
            base,
            ln: OnceCell::new(),
        }
    }

    pub(crate) const fn base(&self) -> ComplexLogBase<'a> {
        self.base
    }

    // x / ln(b), with a relative error of less than 2^(2 - w). x is finite and nonzero.
    fn divide_by_ln(&self, x: BigExponentFloat, w: u64) -> BigExponentFloat {
        if let ComplexLogBase::PowerOf2(k) = self.base {
            return LogBase::PowerOf2(k).divide_by_ln_b(x, w);
        }
        let (ln_prec, ln) = self.ln.get_or_init(|| (w, self.base.ln(w)));
        if *ln_prec >= w {
            x.div_prec_val_ref(ln, w).0
        } else {
            x.div_prec(self.base.ln(w), w).0
        }
    }
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as log_b(s) / 2. s
// is finite and nonnegative.
fn unrounded_half_log(
    s: &BigExponentFloat,
    base: ComplexLogBase<'_>,
    prec: u64,
) -> BigExponentFloat {
    // If the logarithm is inexact, no number with `prec` + 1 bits is strictly between it and `log`.
    let (log, o) = base.log_prec_round(s, prec + 1, Floor);
    let half = log >> 1u32;
    if o == Equal {
        half
    } else {
        beside(half, true, prec)
    }
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as log_b|w|, for a
// complex number w: log_b|w| itself if it is 0 or infinite. The other arguments are those of
// `unrounded_ln_abs`. In particular, |w|^2 is the sum of `terms`.
//
// log_b|w| is log_b(|w|^2) / 2. If |w|^2 is a rational power of b, the logarithm is rational. Then
// it can't be determined by approximating it, but |w|^2 is found exactly as soon as the working
// precision is high enough. Otherwise the logarithm is irrational, and the loop ends.
//
// But |w|^2 may be extremely close to a rational power s of b, such that t = log_b(s) / 2 has few
// bits: for example, log_2|8 + yi| is about 3 + y^2 / (128 ln(2)) if y is tiny. In that case s is
// what |w|^2 is rounded to, and it is only determined whether |w|^2 is greater than s. If s is 1,
// then t is 0, and this isn't necessary, since `unrounded_ln_abs` is accurate for tiny logarithms.
pub(crate) fn unrounded_log_abs(
    terms: &[BigExponentFloat],
    offsets: &[(BigExponentFloat, BigExponentFloat)],
    base_with_ln: &BaseWithLn,
    prec: u64,
) -> BigExponentFloat {
    let base = base_with_ln.base;
    let mut w = working_prec(prec);
    let mut increment = Limb::WIDTH;
    loop {
        let (s, o) = sum_helper(terms.iter(), w, Nearest);
        if o == Equal {
            return unrounded_half_log(&s, base, prec);
        }
        if s != 1u32
            && let Some(twice_t) = base.exact_log(&s)
        {
            let (twice_t, t_o) = BigExponentFloat::from_rational_prec(twice_t, prec + 1);
            let t = twice_t >> 1u32;
            // The relative error of s is at most 2^-w, and |ln(b)| > 2^f for some f, so the
            // difference between log_b|w| and t is less than 2^(-w - f). If 2^(e - 1) <= |t| < 2^e,
            // the distance from t to any other number with `prec` + 1 bits is at least 2^(e -
            // `prec` - 2).
            if t_o == Equal
                && *t.get_exponent().unwrap()
                    >= Integer::from(prec + 2) - Integer::from(w) - base.min_ln_exponent()
            {
                return beside(t, (o == Less) != base.is_less_than_1(), prec);
            }
        }
        // The relative errors are less than 2^(-w - 1) for the logarithm and 2^(1 - w) for the
        // division.
        let ln = unrounded_ln_abs(terms, offsets, w + 1)
            .round_to_prec(w + 1)
            .0;
        let q = base_with_ln.divide_by_ln(ln, w + 1);
        if is_decisive(&q, prec, w - 2) {
            return q;
        }
        w += increment;
        increment = w >> 1;
    }
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as x / ln(b), where
// x is the argument of a complex number whose parts are rational, or infinite. `arg` computes x,
// rounded to the nearest number with a given precision. If x is 0 or NaN, it is returned.
//
// Unless x is 0, x / ln(b) is irrational: if it were a rational number q, then e^(ix) = b^(iq)
// would be transcendental, by the Gelfond-Schneider theorem, but e^(ix) is algebraic. So the loop
// ends.
pub(crate) fn unrounded_log_arg<F: Fn(u64) -> BigExponentFloat>(
    arg: F,
    base: &BaseWithLn,
    prec: u64,
) -> BigExponentFloat {
    let w = working_prec(prec);
    let x = arg(w + 1);
    if x.is_nan() || x == 0u32 {
        return x;
    }
    refine(base.divide_by_ln(x, w + 1), prec, w, |w| {
        base.divide_by_ln(arg(w + 1), w + 1)
    })
}

pub(crate) fn log_helper(
    x: &ComplexBigExponentFloat,
    base: ComplexLogBase<'_>,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    let base_with_ln = BaseWithLn::new(base);
    let (real, o_re) = if a.is_finite() && b.is_finite() {
        let (terms, offsets) = abs_squared_terms(a, b);
        unrounded_log_abs(&terms, &offsets, &base_with_ln, prec_re)
            .round_to_prec_round(prec_re, rm_re)
    } else {
        (special_log_real_part(x, base), Equal)
    };
    let (imaginary, o_im) = unrounded_log_arg(|w| x.arg_prec_ref(w).0, &base_with_ln, prec_im)
        .round_to_prec_round(prec_im, rm_im);
    (ComplexBigExponentFloat { real, imaginary }, o_re, o_im)
}

// The real part of the base-b logarithm of a complex number, one of whose parts is infinite or NaN.
pub(crate) fn special_log_real_part(
    x: &ComplexBigExponentFloat,
    base: ComplexLogBase<'_>,
) -> BigExponentFloat {
    let real = special_real_part(x);
    if base.is_less_than_1() { -real } else { real }
}

// The base-b logarithm of a complex number whose parts are a and b, if the base is special. If the
// base is 0 or infinity, the logarithm of a number is 0, unless the number is 0 or infinite, in
// which case the real part is NaN. `is_zero` tells whether the number is 0: it may be 1 + x.
pub(crate) fn special_base_log(
    (a, b): (&BigExponentFloat, &BigExponentFloat),
    is_zero: bool,
    base: SpecialLogBase,
) -> ComplexBigExponentFloat {
    let part = |is_nan| {
        if base == SpecialLogBase::Invalid || is_nan {
            BigExponentFloat::NAN
        } else {
            BigExponentFloat::ZERO
        }
    };
    ComplexBigExponentFloat {
        real: part(!a.is_finite() || !b.is_finite() || is_zero),
        imaginary: part(a.is_nan() || b.is_nan()),
    }
}

pub(crate) fn log_float_base_helper(
    x: &ComplexBigExponentFloat,
    base: &BigExponentFloat,
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    match ComplexLogBase::from_big_exponent_float(base) {
        Ok(base) => log_helper(x, base, precs, rms),
        Err(special) => {
            assert_ne!(precs.0, 0);
            assert_ne!(precs.1, 0);
            let is_zero = x.real == 0u32 && x.imaginary == 0u32;
            let z = special_base_log((&x.real, &x.imaginary), is_zero, special);
            (z, Equal, Equal)
        }
    }
}

impl ComplexBigExponentFloat {
    /// Computes $\log_b x$, where $x$ is a [`ComplexBigExponentFloat`] and $b$ is a [`u64`] greater
    /// than 1, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken
    /// by value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// - The imaginary part is $\arg(x)/\ln b$, where the special cases of the argument are those
    ///   of [`ComplexBigExponentFloat::arg_prec_round`]. In particular, it is $\pi/\ln b$ if $x$ is
    ///   real and negative
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::log_base_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().log_base_prec_round(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.906-1.3187351i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_prec_round(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.9170322-1.31i");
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

    /// Computes $\log_b x$, where $x$ is a [`ComplexBigExponentFloat`] and $b$ is a [`u64`] greater
    /// than 1, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken
    /// by reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded value are less than, equal to, or greater than those of the exact
    /// value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// - The imaginary part is $\arg(x)/\ln b$, where the special cases of the argument are those
    ///   of [`ComplexBigExponentFloat::arg_prec_round`]. In particular, it is $\pi/\ln b$ if $x$ is
    ///   real and negative
    ///
    /// The result never overflows or underflows.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::log_base_prec_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.log_base_prec_round_ref(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.906-1.3187351i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_prec_round_ref(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.9170322-1.31i");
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

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\log_b x$, where $b$ is a [`u64`] greater
    /// than 1, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded value are less than, equal
    /// to, or greater than those of the exact value. Whenever a part of the result is NaN, its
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
    /// See [`ComplexBigExponentFloat::log_base_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::log_base_prec_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_prec_round_assign(3, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "0.906-1.3187351i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_prec_round_assign(3, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "0.9170322-1.31i");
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

    /// Computes $\log_b x$, where $x$ is a [`ComplexBigExponentFloat`] and $b$ is a [`u64`] greater
    /// than 1, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`]
    /// is taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::log_base_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::log_base_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().log_base_prec(3, 5, 20);
    /// assert_eq!(z.to_string(), "0.906-1.3187351i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_prec(3, 20, 5);
    /// assert_eq!(z.to_string(), "0.9170322-1.31i");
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

    /// Computes $\log_b x$, where $x$ is a [`ComplexBigExponentFloat`] and $b$ is a [`u64`] greater
    /// than 1, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`]
    /// is taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded value are less than, equal to, or greater than those of the
    /// exact value. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::log_base_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::log_base_prec_round_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.log_base_prec_ref(3, 5, 20);
    /// assert_eq!(z.to_string(), "0.906-1.3187351i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.log_base_prec_ref(3, 20, 5);
    /// assert_eq!(z.to_string(), "0.9170322-1.31i");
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

    /// Replaces a [`ComplexBigExponentFloat`] $x$ with $\log_b x$, where $b$ is a [`u64`] greater
    /// than 1, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are returned,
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
    /// See [`ComplexBigExponentFloat::log_base_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::log_base_prec_round_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_prec_assign(3, 5, 20);
    /// assert_eq!(x.to_string(), "0.906-1.3187351i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.log_base_prec_assign(3, 20, 5);
    /// assert_eq!(x.to_string(), "0.9170322-1.31i");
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
}
