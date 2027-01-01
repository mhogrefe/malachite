// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::mul_rational::shift_finite;
use crate::big_exponent_float::arithmetic::pow::pow_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::div::unrounded_quotient;
use crate::complex_big_exponent_float::arithmetic::sparse::*;
use crate::complex_big_exponent_float::rounding::{beside, is_decisive_absolute, working_prec};
use alloc::borrow::Cow;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{MulIPow, MulIPowAssign, Parity, Sign};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, NegativeOne, One, Zero};
use malachite_base::num::comparison::traits::EqAbs;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::{BitIterable, SignificantBits};
use malachite_base::num::modular::traits::ModPowerOf2;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

// A number that rounds to `prec` bits, with any rounding mode, in the same way as x^n. x is finite
// and nonzero.
fn unrounded_real_pow(x: &BigExponentFloat, n: &Integer, prec: u64) -> BigExponentFloat {
    let (t, o) = pow_helper(Cow::Borrowed(x), n, prec + 1, Down);
    if o == Equal {
        t
    } else {
        // No number with `prec` + 1 bits is strictly between t and x^n.
        let greater = t > 0u32;
        beside(t, greater, prec)
    }
}

// z^n for n > 0, by binary exponentiation.
pub(crate) fn pow_by_squaring<T: Clone, F: Fn(&T, &T) -> T>(z: &T, n: &Natural, mul: F) -> T {
    let mut power = z.clone();
    for bit in n.bits().rev().skip(1) {
        power = mul(&power, &power);
        if bit {
            power = mul(&power, z);
        }
    }
    power
}

// The parts of z^n, not yet rounded: rounding either part of the result to the corresponding
// precision, with any rounding mode, gives the same value and `Ordering` as rounding that part of
// the exact power. If a part of the power is 0, so is that of the result. z is finite and nonzero.
//
// A part of the power is 0 only if the argument of z is a multiple of pi/4, that is, if z is on an
// axis or a diagonal. In those cases, z^n is a power of a real number times that of a unit or of 1
// + i or 1 - i.
//
// Otherwise, see `unrounded_sparse_pow`.
pub(crate) fn unrounded_pow(
    z: &ComplexBigExponentFloat,
    n: &Integer,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    let (a, b) = (&z.real, &z.imaginary);
    if *b == 0u32 {
        return ComplexBigExponentFloat::from(unrounded_real_pow(a, n, prec_re));
    } else if *a == 0u32 {
        let odd = n.odd();
        let power = ComplexBigExponentFloat::from(unrounded_real_pow(
            b,
            n,
            if odd { prec_im } else { prec_re },
        ));
        return power.mul_i_pow(u64::exact_from(&n.mod_power_of_2(2)));
    } else if a.eq_abs(b) {
        return unrounded_diagonal_pow(a, a.sign() == b.sign(), n, (prec_re, prec_im));
    } else if *n == 1u32 {
        return z.clone();
    } else if *n == -1i32 {
        return unrounded_quotient(None, &Natural::ONE, z, (prec_re, prec_im));
    }
    unrounded_sparse_pow(&SparseComplex::new(z), n, (prec_re, prec_im))
}

// The parts of z^n, not yet rounded, as in `unrounded_pow`. z is exact and nonzero, and n is not 0.
// z is not on the imaginary axis or a diagonal, and if it is real, it is not a power of 2 or the
// negative of one.
//
// z^n is first approximated using a working precision that is usually high enough. If it isn't,
// that may be because a part can be represented exactly or is extremely close to a number with few
// bits: for example, if b is tiny, the real part of (3 + bi)^3 is 27 - 9b^2. Or it may be because
// the parts of z^n have very different sizes. So then z^n is computed again as a sparse sum of
// terms, with errors that are known separately for each part, and with more and more terms and
// bits. If n > 0, the terms are exact in the end, so this succeeds.
//
// If n < 0, let m = -n. Then z^n is conj(z^m) / |z^m|^2, whose parts can't be represented exactly.
// To see this, write z as a power of 2 times cg, where c is an odd integer and the parts of g are
// coprime integers. Then |g|^2 is N or 2N for an odd N, and N > 1, because z isn't on an axis or a
// diagonal. The parts of g^m are nonzero and at most (2N)^(m / 2) < N^m in absolute value, so N^m
// doesn't divide them. If z is real, its power is not a power of 2 or the negative of one, so its
// reciprocal can't be represented exactly either. So the comparison in
// `SparseReal::unrounded_quotient` is never a tie, and it succeeds when there are enough terms and
// bits.
pub(crate) fn unrounded_sparse_pow(
    z: &SparseComplex,
    n: &Integer,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    let is_real = z.imaginary.is_zero();
    let n_abs = n.unsigned_abs_ref();
    let n_bits = n_abs.significant_bits();
    let mut w = working_prec(max(prec_re, prec_im) + n_bits);
    let mut power = pow_by_squaring(&z.approximation(w), n_abs, |x, y| {
        x.mul_prec_ref_ref(y, w, w).0
    });
    if *n < 0u32 {
        power = power.reciprocal_prec(w, w).0;
    }
    // Rounding z, every multiplication, and the reciprocation change the result by less than 2^-w
    // times its absolute value, which is less than 2^(e + 1/2) if its parts are less than 2^e. The
    // errors add up like the exponents, so that the total is slightly over 2|n| 2^(e + 1/2 - w) at
    // most.
    let e = max(power.real.get_exponent(), power.imaginary.get_exponent());
    let error_exponent = e.unwrap() + Integer::from(n_bits + 2) - Integer::from(w);
    if is_decisive_absolute(&power.real, prec_re, &error_exponent)
        && (is_real || is_decisive_absolute(&power.imaginary, prec_im, &error_exponent))
    {
        return power;
    }
    let mut terms = 4;
    loop {
        let limits = SparseLimits {
            terms,
            prec: Some(w),
        };
        let power = pow_by_squaring(z, n_abs, |x, y| x.mul(y, limits));
        let (real, mut imaginary) = if *n > 0u32 {
            (
                power.real.unrounded(prec_re),
                power.imaginary.unrounded(prec_im),
            )
        } else {
            let abs_squared = power.abs_squared(limits);
            let quotient = |x: &SparseReal, prec| x.unrounded_quotient(&abs_squared, prec, limits);
            (
                quotient(&power.real, prec_re),
                quotient(&power.imaginary, prec_im).map(|x| -x),
            )
        };
        if is_real {
            imaginary = Some(BigExponentFloat::ZERO);
        }
        if let Some(real) = real
            && let Some(imaginary) = imaginary
        {
            return ComplexBigExponentFloat { real, imaginary };
        }
        terms <<= 1;
        w <<= 1;
    }
}

// This is `unrounded_pow` for z = a(1 + i), or a(1 - i) if `same_sign` is false.
fn unrounded_diagonal_pow(
    a: &BigExponentFloat,
    same_sign: bool,
    n: &Integer,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    // (1 + i)^2 = 2i and (1 - i)^2 = -2i, so if n = 2h + r, where r is 0 or 1, then z^n = a^n 2^h
    // i^h (1 + i)^r or a^n 2^h i^-h (1 - i)^r.
    let h = n >> 1u32;
    let mut unit = GaussianInteger::ONE;
    if n.odd() {
        unit.imaginary = if same_sign {
            Integer::ONE
        } else {
            Integer::NEGATIVE_ONE
        };
    }
    let quarter_turns = if same_sign { h.clone() } else { -&h };
    unit.mul_i_pow_assign(u64::exact_from(&quarter_turns.mod_power_of_2(2)));
    let part = |c: &Integer, prec| {
        if *c == 0u32 {
            BigExponentFloat::ZERO
        } else {
            let x = shift_finite(unrounded_real_pow(a, n, prec), &h);
            if *c > 0u32 { x } else { -x }
        }
    };
    ComplexBigExponentFloat {
        real: part(&unit.real, prec_re),
        imaginary: part(&unit.imaginary, prec_im),
    }
}

// The number with the argument of z, if z isn't finite and has no NaN part: a finite part is
// negligible compared with an infinite one.
pub(crate) fn direction_of_infinite(z: &ComplexBigExponentFloat) -> ComplexBigExponentFloat {
    let part = |x: &BigExponentFloat| {
        if x.is_finite() {
            BigExponentFloat::ZERO
        } else if *x > 0u32 {
            BigExponentFloat::ONE
        } else {
            BigExponentFloat::NEGATIVE_ONE
        }
    };
    ComplexBigExponentFloat {
        real: part(&z.real),
        imaginary: part(&z.imaginary),
    }
}

// The special values follow from z^n = |z|^n (cos(nt) + i sin(nt)), where t is the argument of z.
pub(crate) fn pow_integer_helper(
    z: &ComplexBigExponentFloat,
    n: &Integer,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    if *n == 0u32 {
        return (ComplexBigExponentFloat::ONE, Equal, Equal);
    }
    let (a, b) = (&z.real, &z.imaginary);
    let nan = BigExponentFloat::NAN;
    let (real, imaginary) = if a.is_infinite() || b.is_infinite() {
        if *n < 0u32 {
            (BigExponentFloat::ZERO, BigExponentFloat::ZERO)
        } else if a.is_nan() || b.is_nan() {
            (BigExponentFloat::INFINITY, nan)
        } else {
            let signs = unrounded_pow(&direction_of_infinite(z), n, (1, 1));
            let part = |x: BigExponentFloat| match x.sign() {
                Less => BigExponentFloat::NEGATIVE_INFINITY,
                Equal => BigExponentFloat::ZERO,
                Greater => BigExponentFloat::INFINITY,
            };
            (part(signs.real), part(signs.imaginary))
        }
    } else if a.is_nan() || b.is_nan() {
        (nan.clone(), nan)
    } else if *a == 0u32 && *b == 0u32 {
        if *n > 0u32 {
            (BigExponentFloat::ZERO, BigExponentFloat::ZERO)
        } else {
            (nan.clone(), nan)
        }
    } else {
        return unrounded_pow(z, n, (prec_re, prec_im))
            .round_to_prec_round(prec_re, prec_im, rm_re, rm_im);
    };
    (ComplexBigExponentFloat { real, imaginary }, Equal, Equal)
}

impl ComplexBigExponentFloat {
    /// Raises a [`ComplexBigExponentFloat`] to the power of an [`Integer`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Both are taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded power are less than, equal
    /// to, or greater than those of the exact power. Whenever a part of the result is NaN, its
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
    /// - $f(x,0)=1$ for any $x$, even if a part of $x$ is NaN
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$,
    ///   and 0 if $n<0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$ if $n$ is not 0
    /// - If $x$ is infinite, let $t$ be its argument, with the special cases of
    ///   [`ComplexBigExponentFloat::arg_prec_round`]. If $n>0$, the parts of $f(x,n)$ are
    ///   infinities with the signs of $\cos(nt)$ and $\sin(nt)$, but a part is zero if its cosine
    ///   or sine is. If $n<0$, $f(x,n)=0$
    /// - $f(0,n)=0$ if $n>0$, and $\text{NaN}+\text{NaN}i$ if $n<0$, since the sign of the zero is
    ///   unknown
    ///
    /// The powers of an infinite $x$ depend only on its argument, so $(\infty+i)^2=\infty$, while
    /// [`ComplexBigExponentFloat::square_prec_round`] multiplies the parts and gives $\infty+\infty
    /// i$.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_integer_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.clone()
    ///         .pow_integer_prec_round(Integer::from(-3), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec_round(Integer::from(-3), 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.01742584-0.0449i");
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

    /// Raises a [`ComplexBigExponentFloat`] to the power of an [`Integer`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by value and the
    /// [`Integer`] by reference. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded power are less than, equal to, or greater than those of
    /// the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// - $f(x,0)=1$ for any $x$, even if a part of $x$ is NaN
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$,
    ///   and 0 if $n<0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$ if $n$ is not 0
    /// - If $x$ is infinite, let $t$ be its argument, with the special cases of
    ///   [`ComplexBigExponentFloat::arg_prec_round`]. If $n>0$, the parts of $f(x,n)$ are
    ///   infinities with the signs of $\cos(nt)$ and $\sin(nt)$, but a part is zero if its cosine
    ///   or sine is. If $n<0$, $f(x,n)=0$
    /// - $f(0,n)=0$ if $n>0$, and $\text{NaN}+\text{NaN}i$ if $n<0$, since the sign of the zero is
    ///   unknown
    ///
    /// The powers of an infinite $x$ depend only on its argument, so $(\infty+i)^2=\infty$, while
    /// [`ComplexBigExponentFloat::square_prec_round`] multiplies the parts and gives $\infty+\infty
    /// i$.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_integer_prec_val_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    /// assert_eq!(z.to_string(), "-0.01742584-0.0449i");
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

    /// Raises a [`ComplexBigExponentFloat`] to the power of an [`Integer`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference and the
    /// [`Integer`] by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded power are less than, equal to, or greater than those of the
    /// exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// - $f(x,0)=1$ for any $x$, even if a part of $x$ is NaN
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$,
    ///   and 0 if $n<0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$ if $n$ is not 0
    /// - If $x$ is infinite, let $t$ be its argument, with the special cases of
    ///   [`ComplexBigExponentFloat::arg_prec_round`]. If $n>0$, the parts of $f(x,n)$ are
    ///   infinities with the signs of $\cos(nt)$ and $\sin(nt)$, but a part is zero if its cosine
    ///   or sine is. If $n<0$, $f(x,n)=0$
    /// - $f(0,n)=0$ if $n>0$, and $\text{NaN}+\text{NaN}i$ if $n<0$, since the sign of the zero is
    ///   unknown
    ///
    /// The powers of an infinite $x$ depend only on its argument, so $(\infty+i)^2=\infty$, while
    /// [`ComplexBigExponentFloat::square_prec_round`] multiplies the parts and gives $\infty+\infty
    /// i$.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_integer_prec_ref_val`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_integer_prec_round_ref_val(Integer::from(-3), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_integer_prec_round_ref_val(Integer::from(-3), 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.01742584-0.0449i");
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

    /// Raises a [`ComplexBigExponentFloat`] to the power of an [`Integer`], rounding each part of
    /// the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. Both are taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// - $f(x,0)=1$ for any $x$, even if a part of $x$ is NaN
    /// - If a part of $x$ is infinite and the other is NaN, $f(x,n)=\infty+\text{NaN}i$ if $n>0$,
    ///   and 0 if $n<0$
    /// - Otherwise, if a part of $x$ is NaN, $f(x,n)=\text{NaN}+\text{NaN}i$ if $n$ is not 0
    /// - If $x$ is infinite, let $t$ be its argument, with the special cases of
    ///   [`ComplexBigExponentFloat::arg_prec_round`]. If $n>0$, the parts of $f(x,n)$ are
    ///   infinities with the signs of $\cos(nt)$ and $\sin(nt)$, but a part is zero if its cosine
    ///   or sine is. If $n<0$, $f(x,n)=0$
    /// - $f(0,n)=0$ if $n>0$, and $\text{NaN}+\text{NaN}i$ if $n<0$, since the sign of the zero is
    ///   unknown
    ///
    /// The powers of an infinite $x$ depend only on its argument, so $(\infty+i)^2=\infty$, while
    /// [`ComplexBigExponentFloat::square_prec_round`] multiplies the parts and gives $\infty+\infty
    /// i$.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_integer_prec_ref_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_integer_prec_round_ref_ref(&Integer::from(-3), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     x.pow_integer_prec_round_ref_ref(&Integer::from(-3), 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.01742584-0.0449i");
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

    /// Raises a [`ComplexBigExponentFloat`] to the power of an [`Integer`] in place, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`Integer`] is taken by value. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_integer_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_integer_prec_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.pow_integer_prec_round_assign(Integer::from(-3), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.pow_integer_prec_round_assign(Integer::from(-3), 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.01742584-0.0449i");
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

    /// Raises a [`ComplexBigExponentFloat`] to the power of an [`Integer`] in place, rounding each
    /// part of the result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to
    /// `prec_im` bits with `rm_im`. The [`Integer`] is taken by reference. Two [`Ordering`]s are
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_integer_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_integer_prec_assign_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.pow_integer_prec_round_assign_ref(&Integer::from(-3), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) =
    ///     x.pow_integer_prec_round_assign_ref(&Integer::from(-3), 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.01742584-0.0449i");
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

    /// Raises a [`ComplexBigExponentFloat`] to the power of an [`Integer`], rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Both are taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_integer_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_integer_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_integer_prec(Integer::from(-3), 5, 20);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec(Integer::from(-3), 20, 5);
    /// assert_eq!(z.to_string(), "-0.01742584-0.0449i");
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

    /// Raises a [`ComplexBigExponentFloat`] to the power of an [`Integer`], rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value and the
    /// [`Integer`] by reference. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded power are less than, equal to, or greater than those of
    /// the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_integer_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_integer_prec_round_val_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x
    ///     .clone()
    ///     .pow_integer_prec_val_ref(&Integer::from(-3), 5, 20);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec_val_ref(&Integer::from(-3), 20, 5);
    /// assert_eq!(z.to_string(), "-0.01742584-0.0449i");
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

    /// Raises a [`ComplexBigExponentFloat`] to the power of an [`Integer`], rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference and
    /// the [`Integer`] by value. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded power are less than, equal to, or greater than those of
    /// the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_integer_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_integer_prec_round_ref_val`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec_ref_val(Integer::from(-3), 5, 20);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec_ref_val(Integer::from(-3), 20, 5);
    /// assert_eq!(z.to_string(), "-0.01742584-0.0449i");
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

    /// Raises a [`ComplexBigExponentFloat`] to the power of an [`Integer`], rounding the real part
    /// of the result to the nearest value with `prec_re` bits, and the imaginary part to the
    /// nearest value with `prec_im` bits. Both are taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded power are less
    /// than, equal to, or greater than those of the exact power. Whenever a part of the result is
    /// NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_integer_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_integer_prec_round_ref_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec_ref_ref(&Integer::from(-3), 5, 20);
    /// assert_eq!(z.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_integer_prec_ref_ref(&Integer::from(-3), 20, 5);
    /// assert_eq!(z.to_string(), "-0.01742584-0.0449i");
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

    /// Raises a [`ComplexBigExponentFloat`] to the power of an [`Integer`] in place, rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The [`Integer`] is taken by value. Two [`Ordering`]s
    /// are returned, indicating whether the real and imaginary parts of the rounded power are less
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
    /// See [`ComplexBigExponentFloat::pow_integer_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_integer_prec_round_assign`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_integer_prec_assign(Integer::from(-3), 5, 20);
    /// assert_eq!(x.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_integer_prec_assign(Integer::from(-3), 20, 5);
    /// assert_eq!(x.to_string(), "-0.01742584-0.0449i");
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

    /// Raises a [`ComplexBigExponentFloat`] to the power of an [`Integer`] in place, rounding the
    /// real part of the result to the nearest value with `prec_re` bits, and the imaginary part to
    /// the nearest value with `prec_im` bits. The [`Integer`] is taken by reference. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// power are less than, equal to, or greater than those of the exact power. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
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
    /// See [`ComplexBigExponentFloat::pow_integer_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_integer_prec_round_assign_ref`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_nz::integer::Integer;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_integer_prec_assign_ref(&Integer::from(-3), 5, 20);
    /// assert_eq!(x.to_string(), "-0.0176-0.045459330i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_integer_prec_assign_ref(&Integer::from(-3), 20, 5);
    /// assert_eq!(x.to_string(), "-0.01742584-0.0449i");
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
}
