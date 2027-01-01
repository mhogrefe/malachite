// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::pow_integer::{
    pow_integer_helper, unrounded_pow, unrounded_sparse_pow,
};
use crate::complex_big_exponent_float::arithmetic::sparse::{
    EXACT, SparseComplex, SparseReal, lowest_bit,
};
use alloc::vec;
use core::cmp::{Ordering, max, min};
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;

// Whether 1 + a has so few bits that it can be computed exactly. a is finite. If this is false, 1 +
// a has more bits than b, and is not a power of 2, or the negative of one, or 0.
fn is_1_plus_x_short(a: &BigExponentFloat, b: &BigExponentFloat, prec: u64) -> bool {
    const EXTRA_BITS: u64 = 128;
    let Some(exponent) = a.get_exponent() else {
        // a is 0.
        return true;
    };
    // The bits of 1 and a are between these positions.
    let bits = max(exponent, &Integer::ONE) - min(lowest_bit(a), Integer::ZERO);
    let prec = max(prec, max(a.get_prec(), b.get_prec()).unwrap());
    bits <= prec + EXTRA_BITS
}

// The parts of (1 + z)^n, not yet rounded: rounding either part of the result to the corresponding
// precision, with any rounding mode, gives the same value and `Ordering` as rounding that part of
// the exact power. If a part of the power is 0, so is that of the result. z is finite and not -1,
// and n is not 0.
//
// If the real part of z is tiny or huge, 1 + z is not computed, since that might need too much
// memory. It is a sum of three terms instead. It is not on the imaginary axis or a diagonal then,
// because its real part has more bits than its imaginary part.
pub(crate) fn unrounded_compound(
    z: &ComplexBigExponentFloat,
    n: i64,
    precs: (u64, u64),
) -> ComplexBigExponentFloat {
    let n = Integer::from(n);
    let one = BigExponentFloat::ONE;
    if is_1_plus_x_short(&z.real, &z.imaginary, max(precs.0, precs.1)) {
        let z_plus_1 = ComplexBigExponentFloat {
            real: &z.real + one,
            imaginary: z.imaginary.clone(),
        };
        unrounded_pow(&z_plus_1, &n, precs)
    } else {
        let z_plus_1 = SparseComplex {
            real: SparseReal::from_terms(vec![one, z.real.clone()], None, EXACT),
            imaginary: SparseReal::new(&z.imaginary),
        };
        unrounded_sparse_pow(&z_plus_1, &n, precs)
    }
}

// If z is finite and not -1, see `unrounded_compound`. Otherwise, the result is a special value of
// a power of 1 + z.
fn compound_helper(
    z: &ComplexBigExponentFloat,
    n: i64,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&z.real, &z.imaginary);
    let real_is_finite = a.is_finite();
    if n != 0 && real_is_finite && b.is_finite() && (*b != 0u32 || *a != -1i32) {
        return unrounded_compound(z, n, (prec_re, prec_im))
            .round_to_prec_round(prec_re, prec_im, rm_re, rm_im);
    }
    // If only a is finite, it doesn't matter.
    let z_plus_1 = ComplexBigExponentFloat {
        real: if real_is_finite {
            BigExponentFloat::ZERO
        } else {
            a.clone()
        },
        imaginary: b.clone(),
    };
    pow_integer_helper(
        &z_plus_1,
        &Integer::from(n),
        (prec_re, prec_im),
        (rm_re, rm_im),
    )
}

impl ComplexBigExponentFloat {
    /// Computes $(1+x)^n$, where $x$ is a [`ComplexBigExponentFloat`] and $n$ is an [`i64`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts
    /// of the rounded power are less than, equal to, or greater than those of the exact power.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r+1}$.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re((1+x)^n)$, $p_r$, and $m_r$.
    ///
    /// $1+x$ is not rounded first, so each part of the result is rounded only once, and the result
    /// is accurate even if $x$ is close to 0 or to -1.
    ///
    /// The special cases are those of [`ComplexBigExponentFloat::pow_s_prec_round`] for $1+x$. In
    /// particular, $f(x,0)=1$ for any $x$, even if a part of $x$ is NaN, and
    /// $f(-1,n)=\text{NaN}+\text{NaN}i$ if $n<0$, since the sign of the zero is unknown.
    ///
    /// The [real function](crate::BigExponentFloat::compound_prec_round) is NaN if $x<-1$, but this
    /// one is not: $f(-3,3)=-8$.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::compound_prec`] instead.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().compound_prec_round(-3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.0371-0.0072543845i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.compound_prec_round(-3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.035292685-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_prec_round(
        self,
        n: i64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        compound_helper(&self, n, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $(1+x)^n$, where $x$ is a [`ComplexBigExponentFloat`] and $n$ is an [`i64`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The [`ComplexBigExponentFloat`] is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded power are less than, equal to, or greater than those of the exact
    /// power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p_r,p_i,m_r,m_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r+1}$.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re((1+x)^n)$, $p_r$, and $m_r$.
    ///
    /// $1+x$ is not rounded first, so each part of the result is rounded only once, and the result
    /// is accurate even if $x$ is close to 0 or to -1.
    ///
    /// The special cases are those of [`ComplexBigExponentFloat::pow_s_prec_round`] for $1+x$. In
    /// particular, $f(x,0)=1$ for any $x$, even if a part of $x$ is NaN, and
    /// $f(-1,n)=\text{NaN}+\text{NaN}i$ if $n<0$, since the sign of the zero is unknown.
    ///
    /// The [real function](crate::BigExponentFloat::compound_prec_round) is NaN if $x<-1$, but this
    /// one is not: $f(-3,3)=-8$.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::compound_prec_ref`] instead.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.compound_prec_round_ref(-3, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.0371-0.0072543845i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.compound_prec_round_ref(-3, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.035292685-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_prec_round_ref(
        &self,
        n: i64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        compound_helper(self, n, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes $(1+x)^n$ in place, where $x$ is a [`ComplexBigExponentFloat`] and $n$ is an
    /// [`i64`], rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded power are less than, equal
    /// to, or greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r+1}$.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$, $p_i$, and $m_i$ in place of
    ///   $\Re((1+x)^n)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::compound_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::compound_prec_assign`] instead.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.compound_prec_round_assign(-3, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.0371-0.0072543845i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.compound_prec_round_assign(-3, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.035292685-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_prec_round_assign(
        &mut self,
        n: i64,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = compound_helper(self, n, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Computes $(1+x)^n$, where $x$ is a [`ComplexBigExponentFloat`] and $n$ is an [`i64`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded power are less than, equal to, or greater than those of the
    /// exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ and $p_i$ in place of
    ///   $\Re((1+x)^n)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::compound_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::compound_prec_round`] instead.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().compound_prec(-3, 5, 20);
    /// assert_eq!(z.to_string(), "-0.0352-0.007254392i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.compound_prec(-3, 20, 5);
    /// assert_eq!(z.to_string(), "-0.035292685-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_prec(self, n: i64, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        compound_helper(&self, n, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $(1+x)^n$, where $x$ is a [`ComplexBigExponentFloat`] and $n$ is an [`i64`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The [`ComplexBigExponentFloat`] is
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded power are less than, equal to, or greater than those of the
    /// exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p_r,p_i) = (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ and $p_i$ in place of
    ///   $\Re((1+x)^n)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::compound_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::compound_prec_round_ref`] instead.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.compound_prec_ref(-3, 5, 20);
    /// assert_eq!(z.to_string(), "-0.0352-0.007254392i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.compound_prec_ref(-3, 20, 5);
    /// assert_eq!(z.to_string(), "-0.035292685-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_prec_ref(
        &self,
        n: i64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        compound_helper(self, n, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes $(1+x)^n$ in place, where $x$ is a [`ComplexBigExponentFloat`] and $n$ is an
    /// [`i64`], rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. Two [`Ordering`]s are returned,
    /// indicating whether the real and imaginary parts of the rounded power are less than, equal
    /// to, or greater than those of the exact power. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets (1+x)^n+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re((1+x)^n)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re((1+x)^n)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re((1+x)^n)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im((1+x)^n)$ and $p_i$ in place of
    ///   $\Re((1+x)^n)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::compound_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::compound_prec_round_assign`] instead.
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
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.compound_prec_assign(-3, 5, 20);
    /// assert_eq!(x.to_string(), "-0.0352-0.007254392i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.compound_prec_assign(-3, 20, 5);
    /// assert_eq!(x.to_string(), "-0.035292685-0.00732i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn compound_prec_assign(
        &mut self,
        n: i64,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = compound_helper(self, n, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }
}
