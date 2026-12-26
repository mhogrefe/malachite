// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::rounding::{beside, is_decisive, working_prec};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{Abs, NegAssign, Sign, Square};
use malachite_base::num::basic::traits::{Infinity, NaN, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// The absolute values of the parts of the square root of x = a + bi, not yet rounded: rounding
// either part of the result to the corresponding precision, with any rounding mode, gives the same
// value and `Ordering` as rounding that part of the exact square root. a and b are not both zero.
//
// Let u = sqrt((|x| + |a|) / 2), and v = |b| / (2u). If a >= 0, the parts of the square root are u
// and v, in absolute value; otherwise they are v and u. Computing u and v with a working precision
// of w bits, with each operation rounded to nearest, gives a relative error of less than 2^(3 - w),
// since there are no cancellations.
//
// As in the division of `ComplexBigExponentFloat`s, if no value with one more bit than the
// precision is within the error, then the approximation and the exact part round alike. Otherwise
// there is just one such value, t, and comparing it with the exact part decides how the part
// rounds. The comparison is exact: since u^2 - v^2 = |a| and uv = |b| / 2,
// - 4t^4 - 4|a|t^2 - b^2 = 4(t^2 - u^2)(t^2 + v^2), which has the sign of t - u, and
// - 4t^4 + 4|a|t^2 - b^2 = 4(t^2 - v^2)(t^2 + u^2), which has the sign of t - v.
//
// So, unlike in `mpc_sqrt` from `sqrt.c`, MPC 1.4.1, there is no loop, and results that are exact
// or halfway between two values need no special treatment.
pub(crate) fn unrounded_sqrt(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    let w = working_prec(max(prec_re, prec_im));
    let abs = a.hypot_prec_ref_ref(b, w).0;
    sqrt_from_approximations(&abs, a, b, (prec_re, prec_im), false, |t, part| {
        // 4t^4 - 4|a|t^2 - b^2 or 4t^4 + 4|a|t^2 - b^2
        let two_t_squared = t.square() << 1u32;
        let mut two_a = a.abs() << 1u32;
        if part == SqrtPart::Larger {
            two_a.neg_assign();
        }
        BigExponentFloat::dot_prec(
            &[two_t_squared.clone(), two_t_squared.clone(), b.clone()],
            &[two_t_squared, two_a, -b],
            1,
        )
        .0
        .sign()
    })
}

// Which of the parts of a square root, or of its reciprocal, is meant: the one with the larger
// absolute value (u in `unrounded_sqrt`), or the other one (v).
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum SqrtPart {
    Larger,
    Smaller,
}

// This is `unrounded_sqrt`, given |x|, a, and b rounded to nearest with the working precision, and
// a function that compares t with one of the parts. If `reciprocal` is true, this is
// `unrounded_reciprocal_sqrt` instead: u and v are divided by |x|.
pub(crate) fn sqrt_from_approximations<F: Fn(&BigExponentFloat, SqrtPart) -> Ordering>(
    abs: &BigExponentFloat,
    a: &BigExponentFloat,
    b: &BigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    reciprocal: bool,
    cmp: F,
) -> ComplexBigExponentFloat {
    let real_is_larger = *a >= 0u32;
    let (prec_u, prec_v) = if real_is_larger {
        (prec_re, prec_im)
    } else {
        (prec_im, prec_re)
    };
    let w = working_prec(max(prec_u, prec_v));
    let sum = abs.add_prec_ref_val(a.abs(), w).0;
    let u = (sum >> 1u32).sqrt_prec(w).0;
    let v = b.abs().div_prec_val_ref(&u, w).0 >> 1u32;
    let part = |mut r: BigExponentFloat, prec: u64, part: SqrtPart| {
        if reciprocal {
            r.div_prec_assign_ref(abs, w);
        }
        if r == 0u32 || is_decisive(&r, prec, w - 3) {
            return r;
        }
        let t = r.round_to_prec(prec + 1).0;
        let o = cmp(&t, part);
        if o == Equal {
            return t;
        }
        beside(t, o == Less, prec)
    };
    let u = part(u, prec_u, SqrtPart::Larger);
    let v = part(v, prec_v, SqrtPart::Smaller);
    let (real, imaginary) = if real_is_larger { (u, v) } else { (v, u) };
    ComplexBigExponentFloat { real, imaginary }
}

fn sqrt_helper(
    x: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&x.real, &x.imaginary);
    let (real, imaginary) = if b.is_infinite() {
        (BigExponentFloat::INFINITY, b.clone())
    } else if a.is_infinite() {
        if *a > 0u32 {
            (
                a.clone(),
                if b.is_nan() {
                    b.clone()
                } else {
                    BigExponentFloat::ZERO
                },
            )
        } else if b.is_nan() {
            (b.clone(), BigExponentFloat::INFINITY)
        } else {
            (
                BigExponentFloat::ZERO,
                if *b < 0u32 {
                    a.clone()
                } else {
                    BigExponentFloat::INFINITY
                },
            )
        }
    } else if a.is_nan() || b.is_nan() {
        (BigExponentFloat::NAN, BigExponentFloat::NAN)
    } else if *a == 0u32 && *b == 0u32 {
        (BigExponentFloat::ZERO, BigExponentFloat::ZERO)
    } else {
        let mut z = unrounded_sqrt(a, b, (prec_re, prec_im));
        if *b < 0u32 {
            z.imaginary.neg_assign();
        }
        return z.round_to_prec_round(prec_re, prec_im, rm_re, rm_im);
    };
    (ComplexBigExponentFloat { real, imaginary }, Equal, Equal)
}

impl ComplexBigExponentFloat {
    /// Takes the square root of a [`ComplexBigExponentFloat`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded square root are
    /// less than, equal to, or greater than those of the exact square root. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// This is the principal square root: its real part is nonnegative, and if that is zero, its
    /// imaginary part is nonnegative. If $x=a+bi$, let $u=\sqrt{(|x|+|a|)/2}$ and $v=|b|/(2u)$. If
    /// $a\geq 0$, the square root is $u\pm vi$, and if $a<0$, it is $v\pm ui$, where the sign is
    /// that of $b$, or positive if $b=0$. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a\pm\infty i)=\infty\pm\infty i$, even if $a$ is NaN
    /// - $f(\infty+bi)=\infty$ if $b$ is finite
    /// - $f(-\infty+bi)=\infty i$ if $b$ is finite and $b\geq 0$, and $-\infty i$ if $b$ is finite
    ///   and $b<0$
    /// - $f(\infty+\text{NaN}i)=\infty+\text{NaN}i$ and $f(-\infty+\text{NaN}i)=\text{NaN}+\infty
    ///   i$
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    /// - $f(0)=0$
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sqrt_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the square root cannot be represented exactly with the given
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // (1 + 2i)^2 = -3 + 4i
    /// let x = ComplexBigExponentFloat::from_str("-3.0+4.0i").unwrap();
    /// let (z, o_re, o_im) = x.sqrt_prec_round(1, 2, Exact, Exact);
    /// assert_eq!(z.to_string(), "1.0+2.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().sqrt_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.19-1.0966549i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.sqrt_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.23935-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sqrt_prec_round(
        self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sqrt_helper(&self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Takes the square root of a [`ComplexBigExponentFloat`], rounding each part of the result:
    /// the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the real and imaginary parts of the rounded square root are
    /// less than, equal to, or greater than those of the exact square root. Whenever a part of the
    /// result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_i,m_r,m_i) = \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// This is the principal square root: its real part is nonnegative, and if that is zero, its
    /// imaginary part is nonnegative. If $x=a+bi$, let $u=\sqrt{(|x|+|a|)/2}$ and $v=|b|/(2u)$. If
    /// $a\geq 0$, the square root is $u\pm vi$, and if $a<0$, it is $v\pm ui$, where the sign is
    /// that of $b$, or positive if $b=0$. Each part is rounded only once.
    ///
    /// Special cases:
    /// - $f(a\pm\infty i)=\infty\pm\infty i$, even if $a$ is NaN
    /// - $f(\infty+bi)=\infty$ if $b$ is finite
    /// - $f(-\infty+bi)=\infty i$ if $b$ is finite and $b\geq 0$, and $-\infty i$ if $b$ is finite
    ///   and $b<0$
    /// - $f(\infty+\text{NaN}i)=\infty+\text{NaN}i$ and $f(-\infty+\text{NaN}i)=\text{NaN}+\infty
    ///   i$
    /// - $f(a+bi)=\text{NaN}+\text{NaN}i$ in all other cases where $a$ or $b$ is NaN
    /// - $f(0)=0$
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sqrt_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the square root cannot be represented exactly with the given
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // (1 + 2i)^2 = -3 + 4i
    /// let x = ComplexBigExponentFloat::from_str("-3.0+4.0i").unwrap();
    /// let (z, o_re, o_im) = x.sqrt_prec_round_ref(1, 2, Exact, Exact);
    /// assert_eq!(z.to_string(), "1.0+2.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.sqrt_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "1.19-1.0966549i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.sqrt_prec_round_ref(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "1.23935-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sqrt_prec_round_ref(
        &self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        sqrt_helper(self, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its square root, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. Two [`Ordering`]s are returned, indicating whether the real and imaginary
    /// parts of the rounded square root are less than, equal to, or greater than those of the exact
    /// square root. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r|
    ///   < 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r+1}$.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r|
    ///   \leq 2^{\lfloor\log_2 |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$, $p_i$, and $m_i$ in place of
    ///   $\Re(\sqrt x)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::sqrt_prec_round`] for the branch cut and the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::sqrt_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of `prec_re`, `prec_im`,
    /// and the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the square root cannot be represented exactly with the given
    /// precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // (1 + 2i)^2 = -3 + 4i
    /// let mut x = ComplexBigExponentFloat::from_str("-3.0+4.0i").unwrap();
    /// let (o_re, o_im) = x.sqrt_prec_round_assign(1, 2, Exact, Exact);
    /// assert_eq!(x.to_string(), "1.0+2.0i");
    /// assert_eq!(o_re, Equal);
    /// assert_eq!(o_im, Equal);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sqrt_prec_round_assign(5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "1.19-1.0966549i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sqrt_prec_round_assign(20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "1.23935-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn sqrt_prec_round_assign(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sqrt_helper(self, (prec_re, prec_im), (rm_re, rm_im));
        (o_re, o_im)
    }

    /// Takes the square root of a [`ComplexBigExponentFloat`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded square root
    /// are less than, equal to, or greater than those of the exact square root. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$ and $p_i$ in place of $\Re(\sqrt
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::sqrt_prec_round`] for the branch cut and the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sqrt_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let (z, o_re, o_im) = x.clone().sqrt_prec(5, 20);
    /// assert_eq!(z.to_string(), "1.2-1.096657i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.sqrt_prec(20, 5);
    /// assert_eq!(z.to_string(), "1.23935-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sqrt_prec(self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        sqrt_helper(&self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Takes the square root of a [`ComplexBigExponentFloat`], rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. The [`ComplexBigExponentFloat`] is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the real and imaginary parts of the rounded square root
    /// are less than, equal to, or greater than those of the exact square root. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_i) = \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$ and $p_i$ in place of $\Re(\sqrt
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::sqrt_prec_round`] for the branch cut and the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sqrt_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let (z, o_re, o_im) = x.sqrt_prec_ref(5, 20);
    /// assert_eq!(z.to_string(), "1.2-1.096657i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let (z, o_re, o_im) = x.sqrt_prec_ref(20, 5);
    /// assert_eq!(z.to_string(), "1.23935-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn sqrt_prec_ref(&self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        sqrt_helper(self, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Replaces a [`ComplexBigExponentFloat`] with its square root, rounding the real part of the
    /// result to the nearest value with `prec_re` bits, and the imaginary part to the nearest value
    /// with `prec_im` bits. Two [`Ordering`]s are returned, indicating whether the real and
    /// imaginary parts of the rounded square root are less than, equal to, or greater than those of
    /// the exact square root. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// x \gets \sqrt x+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\sqrt x)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to
    ///   be 0.
    /// - If $\Re(\sqrt x)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(\sqrt x)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\sqrt x)$ and $p_i$ in place of $\Re(\sqrt
    ///   x)$ and $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::sqrt_prec_round`] for the branch cut and the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::sqrt_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n \log n \log\log n)$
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
    /// let (o_re, o_im) = x.sqrt_prec_assign(5, 20);
    /// assert_eq!(x.to_string(), "1.2-1.096657i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.sqrt_prec_assign(20, 5);
    /// assert_eq!(x.to_string(), "1.23935-1.12i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn sqrt_prec_assign(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        let o_re;
        let o_im;
        (*self, o_re, o_im) = sqrt_helper(self, (prec_re, prec_im), (Nearest, Nearest));
        (o_re, o_im)
    }
}
