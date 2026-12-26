// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::product::unrounded_product;
use crate::complex_big_exponent_float::rounding::round_with_signed_zeros;
use crate::float::arithmetic::sum::max_prec;
use crate::{ComplexFloat, Float};
use alloc::borrow::Cow;
use alloc::vec::Vec;
use core::cmp::Ordering::{self, *};
use core::iter::Product;
use malachite_base::num::basic::traits::{NegativeOne, NegativeZero, One, Zero};
use malachite_base::rounding_modes::RoundingMode::{self, *};

// The sum of two products, given their signs: 1 or -1 for a nonzero product, and 0.0 or -0.0 for a
// zero. If both are nonzero, `cmp` compares the exact sum with 0.
fn sum_sign<F: FnOnce() -> Ordering>(x: Float, y: Float, rm: RoundingMode, cmp: F) -> Float {
    let zero = |negative| {
        if negative {
            Float::NEGATIVE_ZERO
        } else {
            Float::ZERO
        }
    };
    match (x == 0u32, y == 0u32) {
        (true, true) => zero(if x.is_sign_negative() == y.is_sign_negative() {
            x.is_sign_negative()
        } else {
            rm == Floor
        }),
        (true, false) => y,
        (false, true) => x,
        (false, false) => match cmp() {
            Less => Float::NEGATIVE_ONE,
            Equal => zero(rm == Floor),
            Greater => Float::ONE,
        },
    }
}

// The signs of the parts of the product of finite numbers, when they are multiplied from left to
// right without rounding: each part is 1 or -1 if the part of the product is nonzero, and 0.0 or
// -0.0 if it is zero. The rounding modes are those of the last multiplication.
fn product_signs(xs: &[&ComplexFloat], rms: (RoundingMode, RoundingMode)) -> ComplexFloat {
    let sign = |x: &Float| {
        if *x == 0u32 {
            x.clone()
        } else if *x > 0u32 {
            Float::ONE
        } else {
            Float::NEGATIVE_ONE
        }
    };
    let signs = |x: &ComplexFloat| ComplexFloat {
        real: sign(&x.real),
        imaginary: sign(&x.imaginary),
    };
    let Some((first, xs)) = xs.split_first() else {
        return ComplexFloat::ONE;
    };
    let mut z = signs(first);
    // The product so far, but the factors that have a zero part are replaced by their signs. That
    // only multiplies the product by a positive number.
    let simplify = |x: &ComplexFloat| {
        Cow::Owned(ComplexBigExponentFloat::from(
            &if x.real == 0u32 || x.imaginary == 0u32 {
                signs(x)
            } else {
                x.clone()
            },
        ))
    };
    let mut factors = Vec::from([simplify(first)]);
    for (i, x) in xs.iter().enumerate() {
        let (rm_re, rm_im) = if i + 1 == xs.len() {
            rms
        } else {
            (Nearest, Nearest)
        };
        factors.push(simplify(x));
        let x = signs(x);
        let product = || unrounded_product(&factors, (1, 1));
        let cmp = |x: BigExponentFloat| x.partial_cmp(&0u32).unwrap();
        z = ComplexFloat {
            real: sum_sign(
                &z.real * &x.real,
                -(&z.imaginary * &x.imaginary),
                rm_re,
                || cmp(product().real),
            ),
            imaginary: sum_sign(
                &z.real * &x.imaginary,
                &z.imaginary * &x.real,
                rm_im,
                || cmp(product().imaginary),
            ),
        };
    }
    z
}

fn product_helper(
    xs: &[&ComplexFloat],
    precs: (u64, u64),
    rms: (RoundingMode, RoundingMode),
) -> (ComplexFloat, Ordering, Ordering) {
    assert_ne!(precs.0, 0);
    assert_ne!(precs.1, 0);
    if let [x] = xs {
        return ComplexFloat::from_complex_float_prec_round_ref(x, precs.0, precs.1, rms.0, rms.1);
    }
    let is_finite = |x: &&ComplexFloat| x.real.is_finite() && x.imaginary.is_finite();
    if let Some(i) = xs.iter().position(|x| !is_finite(x)) {
        // The product is defined by multiplying the numbers from left to right. Only the signs of
        // the parts of the product of the first, finite, factors matter. After that, no part of the
        // product is both finite and nonzero.
        let (first, others) = if i == 0 {
            (xs[0].clone(), &xs[1..])
        } else {
            let (finite, others) = xs.split_at(i);
            (product_signs(finite, (Nearest, Nearest)), others)
        };
        let z = others
            .iter()
            .fold(first, |z, x| z.mul_prec_val_ref(x, 1, 1).0);
        return (z, Equal, Equal);
    }
    let factors: Vec<_> = xs
        .iter()
        .map(|&x| Cow::Owned(ComplexBigExponentFloat::from(x)))
        .collect();
    let z = unrounded_product(&factors, precs);
    let zeros = if z.real == 0u32 || z.imaginary == 0u32 {
        product_signs(xs, rms)
    } else {
        ComplexFloat::ZERO
    };
    round_with_signed_zeros(z, zeros, precs, rms)
}

// The precision of both parts of a product, when it isn't given.
fn max_part_prec(xs: &[&ComplexFloat]) -> u64 {
    max_prec(xs.iter().flat_map(|x| [&x.real, &x.imaginary]))
}

impl ComplexFloat {
    /// Computes the product of a slice of [`ComplexFloat`]s, rounding each part of the result: the
    /// real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im` bits with
    /// `rm_im`. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded product are less than, equal to, or greater than those of the exact
    /// product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1},p_r,p_i,m_r,m_i) = \prod_{k=0}^{n-1} x_k+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\prod_{k=0}^{n-1} x_k)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\prod_{k=0}^{n-1} x_k)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\prod_{k=0}^{n-1} x_k)|\rfloor-p_r+1}$.
    /// - If $\Re(\prod_{k=0}^{n-1} x_k)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\prod_{k=0}^{n-1} x_k)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\prod_{k=0}^{n-1} x_k)$, $p_i$, and $m_i$ in
    ///   place of $\Re(\prod_{k=0}^{n-1} x_k)$, $p_r$, and $m_r$.
    ///
    /// Each part is rounded only once, no matter how many inputs there are. The product of no
    /// values is 1.
    ///
    /// Special cases: if an input has an infinite or NaN part, the result is what multiplying the
    /// inputs from left to right gives; see [`ComplexFloat::mul_prec_round`]. The same is true of
    /// the sign of a zero part of the result, if the intermediate products are exact.
    ///
    /// Each part may overflow or underflow, but only the final result does, never an intermediate
    /// product; this is handled as in [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::product_prec`] instead. If you want the precision of both parts to be the
    /// maximum of the precisions of all the parts of the inputs, consider using
    /// [`ComplexFloat::product_round`] instead. If both of these things are true, consider taking
    /// the product of an iterator with [`Product`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^2 \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the total number of significant bits of
    /// the parts of the inputs, and $m$ is the number of inputs plus `max(prec_re, prec_im)`. This
    /// assumes that the exponents of the parts of each input are not extremely different. If they
    /// are, the time may be greater by a factor that depends on how many of the terms of the
    /// expanded product are needed to round it.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part of the product cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::product_prec_round(&xs, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-13.5+9.0312653i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::product_prec_round(&xs, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-13.181808+9.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn product_prec_round(
        xs: &[Self],
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let xs: Vec<&Self> = xs.iter().collect();
        product_helper(&xs, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the product of a slice of [`ComplexFloat`]s, rounding the real part of the result
    /// to the nearest value with `prec_re` bits, and the imaginary part to the nearest value with
    /// `prec_im` bits. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded product are less than, equal to, or greater than those of the
    /// exact product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1},p_r,p_i) = \prod_{k=0}^{n-1} x_k+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\prod_{k=0}^{n-1} x_k)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\prod_{k=0}^{n-1} x_k)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\prod_{k=0}^{n-1} x_k)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\prod_{k=0}^{n-1} x_k)$ and $p_i$ in place
    ///   of $\Re(\prod_{k=0}^{n-1} x_k)$ and $p_r$.
    ///
    /// Each part is rounded only once, no matter how many inputs there are. The product of no
    /// values is 1.
    ///
    /// Special cases: if an input has an infinite or NaN part, the result is what multiplying the
    /// inputs from left to right gives; see [`ComplexFloat::mul_prec_round`]. The same is true of
    /// the sign of a zero part of the result, if the intermediate products are exact.
    ///
    /// Each part may overflow or underflow, but only the final result does, never an intermediate
    /// product; this is handled as in [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::product_prec_round`] instead. If you want the precision of both parts to be
    /// the maximum of the precisions of all the parts of the inputs, consider taking the product of
    /// an iterator with [`Product`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^2 \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the total number of significant bits of
    /// the parts of the inputs, and $m$ is the number of inputs plus `max(prec_re, prec_im)`. This
    /// assumes that the exponents of the parts of each input are not extremely different. If they
    /// are, the time may be greater by a factor that depends on how many of the terms of the
    /// expanded product are needed to round it.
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
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::product_prec(&xs, 5, 20);
    /// assert_eq!(z.to_string(), "-13.0+9.0312653i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::product_prec(&xs, 20, 5);
    /// assert_eq!(z.to_string(), "-13.181808+9.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn product_prec(xs: &[Self], prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        let xs: Vec<&Self> = xs.iter().collect();
        product_helper(&xs, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Computes the product of a slice of [`ComplexFloat`]s, rounding the real part of the result
    /// with `rm_re` and the imaginary part with `rm_im`. Two [`Ordering`]s are also returned,
    /// indicating whether the real and imaginary parts of the rounded product are less than, equal
    /// to, or greater than those of the exact product. Whenever a part of the result is NaN, its
    /// [`Ordering`] is `Equal`.
    ///
    /// The precision of both parts of the result is the maximum of the precisions of all the parts
    /// of the inputs, or 1 if there are no inputs. See [`RoundingMode`] for a description of the
    /// possible rounding modes.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1},m_r,m_i) = \prod_{k=0}^{n-1} x_k+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\prod_{k=0}^{n-1} x_k)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\prod_{k=0}^{n-1} x_k)$ is finite and nonzero, and $m_r$ is not `Nearest`, then
    ///   $|\varepsilon_r| < 2^{\lfloor\log_2 |\Re(\prod_{k=0}^{n-1} x_k)|\rfloor-p_r+1}$.
    /// - If $\Re(\prod_{k=0}^{n-1} x_k)$ is finite and nonzero, and $m_r$ is `Nearest`, then
    ///   $|\varepsilon_r| \leq 2^{\lfloor\log_2 |\Re(\prod_{k=0}^{n-1} x_k)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\prod_{k=0}^{n-1} x_k)$, $p_i$, and $m_i$ in
    ///   place of $\Re(\prod_{k=0}^{n-1} x_k)$, $p_r$, and $m_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// Each part is rounded only once, no matter how many inputs there are. The product of no
    /// values is 1.
    ///
    /// Special cases: if an input has an infinite or NaN part, the result is what multiplying the
    /// inputs from left to right gives; see [`ComplexFloat::mul_prec_round`]. The same is true of
    /// the sign of a zero part of the result, if the intermediate products are exact.
    ///
    /// Each part may overflow or underflow, but only the final result does, never an intermediate
    /// product; this is handled as in [`Float::mul_prec_round`](crate::Float::mul_prec_round).
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::product_prec_round`] instead. If you know you'll be using `Nearest` for both
    /// parts, consider taking the product of an iterator with [`Product`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^2 \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the total number of significant bits of
    /// the parts of the inputs, and $m$ is the number of inputs. This assumes that the exponents of
    /// the parts of each input are not extremely different. If they are, the time may be greater by
    /// a factor that depends on how many of the terms of the expanded product are needed to round
    /// it.
    ///
    /// # Panics
    /// Panics if a rounding mode is `Exact` but the corresponding part of the product cannot be
    /// represented exactly with the precision of the result.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::product_round(&xs, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-13.18181241+9.031264901i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::product_round(&xs, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-13.18181229+9.031264782i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn product_round(
        xs: &[Self],
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let xs: Vec<&Self> = xs.iter().collect();
        let prec = max_part_prec(&xs);
        product_helper(&xs, (prec, prec), (rm_re, rm_im))
    }
}

impl Product<Self> for ComplexFloat {
    /// Multiplies together all the [`ComplexFloat`]s in an iterator. The precision of both parts of
    /// the result is the maximum of the precisions of all the parts of the inputs, or 1 if there
    /// are no inputs, and each part is rounded only once, to the nearest value of that precision.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1}) = \prod_{k=0}^{n-1} x_k+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\prod_{k=0}^{n-1} x_k)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\prod_{k=0}^{n-1} x_k)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\prod_{k=0}^{n-1} x_k)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\prod_{k=0}^{n-1} x_k)$ and $p_i$ in place
    ///   of $\Re(\prod_{k=0}^{n-1} x_k)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::product_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^2 \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the total number of significant bits of
    /// the parts of the inputs, and $m$ is the number of inputs. This assumes that the exponents of
    /// the parts of each input are not extremely different. If they are, the time may be greater by
    /// a factor that depends on how many of the terms of the expanded product are needed to round
    /// it.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    /// assert_eq!(
    ///     xs.into_iter().product::<ComplexFloat>().to_string(),
    ///     "-13.18181229+9.031264782i"
    /// );
    /// ```
    fn product<I: Iterator<Item = Self>>(xs: I) -> Self {
        let xs: Vec<Self> = xs.collect();
        let xs: Vec<&Self> = xs.iter().collect();
        let prec = max_part_prec(&xs);
        product_helper(&xs, (prec, prec), (Nearest, Nearest)).0
    }
}

impl<'a> Product<&'a Self> for ComplexFloat {
    /// Multiplies together all the [`ComplexFloat`]s in an iterator of references. The precision of
    /// both parts of the result is the maximum of the precisions of all the parts of the inputs, or
    /// 1 if there are no inputs, and each part is rounded only once, to the nearest value of that
    /// precision.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1}) = \prod_{k=0}^{n-1} x_k+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(\prod_{k=0}^{n-1} x_k)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored
    ///   or assumed to be 0.
    /// - If $\Re(\prod_{k=0}^{n-1} x_k)$ is finite and nonzero, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(\prod_{k=0}^{n-1} x_k)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(\prod_{k=0}^{n-1} x_k)$ and $p_i$ in place
    ///   of $\Re(\prod_{k=0}^{n-1} x_k)$ and $p_r$.
    ///
    /// Here $p_r$ and $p_i$ are the precisions of the parts of the result.
    ///
    /// See [`ComplexFloat::product_prec_round`] for the special cases, overflow, and underflow.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^2 \log\log n + m)$
    ///
    /// $M(n, m) = O(n \log n + m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the total number of significant bits of
    /// the parts of the inputs, and $m$ is the number of inputs. This assumes that the exponents of
    /// the parts of each input are not extremely different. If they are, the time may be greater by
    /// a factor that depends on how many of the terms of the expanded product are needed to round
    /// it.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    ///
    /// let xs: Vec<ComplexFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexFloat::from_str(s).unwrap())
    ///         .collect();
    /// assert_eq!(
    ///     xs.iter().product::<ComplexFloat>().to_string(),
    ///     "-13.18181229+9.031264782i"
    /// );
    /// ```
    fn product<I: Iterator<Item = &'a Self>>(xs: I) -> Self {
        let xs: Vec<&Self> = xs.collect();
        let prec = max_part_prec(&xs);
        product_helper(&xs, (prec, prec), (Nearest, Nearest)).0
    }
}
