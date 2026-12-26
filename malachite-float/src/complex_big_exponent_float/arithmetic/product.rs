// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::sum::sum_helper as part_sum_helper;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::rounding::{beside, is_decisive_absolute, working_prec};
use alloc::borrow::Cow;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::{self, *};
use core::cmp::{Reverse, max};
use core::iter::Product;
use core::slice;
use malachite_base::num::basic::traits::{NegativeOne, One, Two, Zero};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::exponential::traits::CeilingLogBase2;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

// Multiplies the values in a balanced tree, so that the operands of each multiplication have
// similar sizes. There is at least one value.
fn product_tree<T, F: Fn(&T, &T) -> T>(mut xs: Vec<T>, mul: F) -> T {
    while xs.len() > 1 {
        let mut next = Vec::with_capacity(xs.len().div_ceil(2));
        let mut it = xs.into_iter();
        while let Some(x) = it.next() {
            next.push(match it.next() {
                Some(y) => mul(&x, &y),
                None => x,
            });
        }
        xs = next;
    }
    xs.pop().unwrap()
}

// Terms whose bits are separated by more than this number of zeros are kept apart in a
// `SparseComplex`. The sum of any number of terms that are smaller by this many bits is still
// smaller.
const MIN_GAP: u64 = 128;

// A complex number whose parts are given as sums of terms, in order of decreasing absolute value,
// with gaps of more than `MIN_GAP` zeros between their bits. Adding up the terms may need too much
// memory. If `error_exponent` is e, each part has an error of less than 2^e; if it is `None`, the
// parts are exact.
struct SparseComplex {
    real: Vec<BigExponentFloat>,
    imaginary: Vec<BigExponentFloat>,
    error_exponent: Option<Integer>,
}

// An e such that x, which is finite and nonzero, is a multiple of 2^e.
fn lowest_bit(x: &BigExponentFloat) -> Integer {
    x.get_exponent().unwrap() - Integer::from(x.get_prec().unwrap())
}

// The terms of a part of a `SparseComplex` with a given sum. If there are more than `max_terms`,
// the smallest ones are dropped, and an e such that their sum is less than 2^e is also returned.
fn collect_terms(
    mut terms: Vec<BigExponentFloat>,
    max_terms: usize,
) -> (Vec<BigExponentFloat>, Option<Integer>) {
    terms.retain(|x| *x != 0u32);
    terms.sort_by_cached_key(|x| Reverse(x.get_exponent().unwrap().clone()));
    let mut out = Vec::new();
    let mut i = 0;
    while i < terms.len() {
        // The bits of the terms from i to j - 1 are at the position `low` or higher, and overlap or
        // almost do. So the sum of these terms doesn't have many more bits than they do.
        let mut low = lowest_bit(&terms[i]);
        let mut j = i + 1;
        while j < terms.len() && *terms[j].get_exponent().unwrap() >= &low - Integer::from(MIN_GAP)
        {
            low = low.min(lowest_bit(&terms[j]));
            j += 1;
        }
        let sum: BigExponentFloat = terms[i..j].iter().sum();
        if sum != 0u32 {
            if out.len() == max_terms {
                return (out, Some(sum.get_exponent().unwrap() + Integer::ONE));
            }
            out.push(sum);
        }
        i = j;
    }
    (out, None)
}

impl SparseComplex {
    // An e such that both parts are less than 2^e in absolute value, including their errors, or
    // `None` if this is 0.
    fn exponent(&self) -> Option<Integer> {
        let first = |xs: &[BigExponentFloat]| xs.first().map(|x| x.get_exponent().unwrap().clone());
        let e = max(first(&self.real), first(&self.imaginary));
        max(e, self.error_exponent.clone()).map(|e| e + Integer::ONE)
    }

    fn mul(&self, other: &Self, max_terms: usize) -> Self {
        let mut real = Vec::new();
        let mut imaginary = Vec::new();
        for c in &other.real {
            real.extend(self.real.iter().map(|a| a * c));
            imaginary.extend(self.imaginary.iter().map(|b| b * c));
        }
        for d in &other.imaginary {
            real.extend(self.imaginary.iter().map(|b| -(b * d)));
            imaginary.extend(self.real.iter().map(|a| a * d));
        }
        let (real, e_re) = collect_terms(real, max_terms);
        let (imaginary, e_im) = collect_terms(imaginary, max_terms);
        // If the parts of the factors are less than 2^x and 2^y, and their errors are less than 2^d
        // and 2^e, each part of the product has an error of less than 2(2^(x + e) + 2^(y + d) +
        // 2^(d + e)) < 2^(max(x + e, y + d) + 3), and also those of the dropped terms.
        let cross = |x: &Self, y: &Self| Some(x.exponent()? + y.error_exponent.as_ref()?);
        let e = max(cross(self, other), cross(other, self))
            .map(|e| e + const { Integer::const_from_unsigned(3) });
        Self {
            real,
            imaginary,
            error_exponent: max(e, max(e_re, e_im)).map(|e| e + Integer::TWO),
        }
    }
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as every number
// whose distance from the sum of the terms is less than 2^`error_exponent`, or `None` if they don't
// all round in the same way. If `error_exponent` is `None`, only the sum itself is meant.
fn unrounded_sum(
    terms: &[BigExponentFloat],
    error_exponent: Option<&Integer>,
    prec: u64,
) -> Option<BigExponentFloat> {
    let floor = |error: Option<BigExponentFloat>| {
        part_sum_helper(terms.iter().chain(error.iter()), prec + 1, Floor)
    };
    let (t, o) = if let Some(e) = error_exponent {
        let bound = |sign| BigExponentFloat::from_parts(sign, e.clone(), Natural::ONE);
        let (low, o_low) = floor(Some(bound(false)));
        let (high, o_high) = floor(Some(bound(true)));
        if low != high || o_low == Equal || o_high == Equal {
            return None;
        }
        (low, Less)
    } else {
        floor(None)
    };
    // No number with `prec` + 1 bits is strictly between t and the numbers in question.
    Some(if o == Equal { t } else { beside(t, true, prec) })
}

// The number of bits between the highest and the lowest bit of the parts of x, which is finite and
// nonzero. The parts of a product have about as many bits as the sum of these numbers, at most.
fn exact_bits(x: &ComplexBigExponentFloat) -> Integer {
    let parts = [&x.real, &x.imaginary].into_iter().filter(|x| **x != 0u32);
    let high = parts.clone().map(|x| x.get_exponent().unwrap()).max();
    high.unwrap() - parts.map(lowest_bit).min().unwrap()
}

// If at most n terms are kept, multiplying two `SparseComplex`es takes about as long as multiplying
// numbers with 2^`LOG_BITS_PER_TERM_PAIR` * n^2 bits. This is a rough estimate.
const LOG_BITS_PER_TERM_PAIR: u64 = 10;

// The parts of the product of finite numbers, not yet rounded: rounding either part of the result
// to the corresponding precision, with any rounding mode, gives the same value and `Ordering` as
// rounding that part of the exact product. If a part of the product is 0, so is that of the result.
//
// First, the product is computed with a working precision that is usually high enough. If it isn't,
// that may be because of a cancellation, because a part of the product is 0 or can be represented
// exactly, or because it is extremely close to a number with few bits: for example, if x is tiny,
// the real part of (1 + xi)^3 is 1 - 3x^2. So the product is then computed exactly, but as a sum of
// terms, since the exponents of the terms may be very different. Usually, there are only a few
// terms. But there may be up to 2^(n - 1) of them if there are n factors, so only the largest ones
// are kept, and more of them if that turns out not to be enough. When that would take longer than
// an ordinary exact multiplication, the latter is used.
pub(crate) fn unrounded_product(
    xs: &[Cow<'_, ComplexBigExponentFloat>],
    (prec_re, prec_im): (u64, u64),
) -> ComplexBigExponentFloat {
    if xs.is_empty() {
        return ComplexBigExponentFloat::ONE;
    }
    if xs.iter().any(|x| x.real == 0u32 && x.imaginary == 0u32) {
        return ComplexBigExponentFloat::ZERO;
    }
    let log_n = xs.len().ceiling_log_base_2();
    let w = working_prec(max(prec_re, prec_im) + log_n);
    let z = product_tree(xs.to_vec(), |x, y| {
        Cow::Owned(x.mul_prec_ref_ref(y, w, w).0)
    });
    // Every multiplication changes the product by less than 2^-w times its absolute value, which is
    // less than 2^(e + 1/2) if its parts are less than 2^e. So the error is less than 2^(e + 1 - w)
    // times the number of factors.
    let e = max(z.real.get_exponent(), z.imaginary.get_exponent());
    let error_exponent = e.map(|e| e + Integer::from(log_n + 1) - Integer::from(w));
    let decisive = |x: &BigExponentFloat, prec| {
        error_exponent
            .as_ref()
            .is_some_and(|e| is_decisive_absolute(x, prec, e))
    };
    if decisive(&z.real, prec_re) && decisive(&z.imaginary, prec_im) {
        return z.into_owned();
    }
    let bits: Integer = xs.iter().map(|x| exact_bits(x)).sum();
    let mut max_terms = 4;
    loop {
        if bits <= u64::exact_from(max_terms * max_terms) << LOG_BITS_PER_TERM_PAIR {
            let z = product_tree(xs.to_vec(), |x, y| Cow::Owned(&**x * &**y));
            let part = |x: &BigExponentFloat, prec| unrounded_sum(slice::from_ref(x), None, prec);
            return ComplexBigExponentFloat {
                real: part(&z.real, prec_re).unwrap(),
                imaginary: part(&z.imaginary, prec_im).unwrap(),
            };
        }
        let factors = xs
            .iter()
            .map(|x| {
                let terms = |x: &BigExponentFloat| {
                    if *x == 0u32 { vec![] } else { vec![x.clone()] }
                };
                SparseComplex {
                    real: terms(&x.real),
                    imaginary: terms(&x.imaginary),
                    error_exponent: None,
                }
            })
            .collect();
        let z = product_tree(factors, |x, y| x.mul(y, max_terms));
        let e = z.error_exponent.as_ref();
        if let Some(real) = unrounded_sum(&z.real, e, prec_re)
            && let Some(imaginary) = unrounded_sum(&z.imaginary, e, prec_im)
        {
            return ComplexBigExponentFloat { real, imaginary };
        }
        max_terms <<= 1;
    }
}

// The product of at least two numbers that aren't all finite. This is defined by multiplying them
// from left to right.
fn special_product(xs: &[ComplexBigExponentFloat]) -> ComplexBigExponentFloat {
    let is_finite = |x: &ComplexBigExponentFloat| x.real.is_finite() && x.imaginary.is_finite();
    let i = xs.iter().position(|x| !is_finite(x)).unwrap();
    if i == 0 {
        // No part of the product of the first two factors is both finite and nonzero.
        return xs[1..]
            .iter()
            .fold(xs[0].clone(), |z, x| z.mul_prec_val_ref(x, 1, 1).0);
    }
    let (finite, others) = xs.split_at(i);
    // Only the signs of the parts of the product of the first factors matter.
    let finite: Vec<_> = finite.iter().map(Cow::Borrowed).collect();
    let z = unrounded_product(&finite, (1, 1));
    let sign = |x: &BigExponentFloat| match x.partial_cmp(&0u32).unwrap() {
        Less => BigExponentFloat::NEGATIVE_ONE,
        Equal => BigExponentFloat::ZERO,
        Greater => BigExponentFloat::ONE,
    };
    let signs = ComplexBigExponentFloat {
        real: sign(&z.real),
        imaginary: sign(&z.imaginary),
    };
    // From here on, no part of the product is both finite and nonzero.
    others
        .iter()
        .fold(signs, |z, x| z.mul_prec_val_ref(x, 1, 1).0)
}

fn product_helper(
    xs: &[ComplexBigExponentFloat],
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    if let [x] = xs {
        x.round_to_prec_round_ref(prec_re, prec_im, rm_re, rm_im)
    } else if xs
        .iter()
        .all(|x| x.real.is_finite() && x.imaginary.is_finite())
    {
        let xs: Vec<_> = xs.iter().map(Cow::Borrowed).collect();
        unrounded_product(&xs, (prec_re, prec_im))
            .round_to_prec_round(prec_re, prec_im, rm_re, rm_im)
    } else {
        (special_product(xs), Equal, Equal)
    }
}

impl ComplexBigExponentFloat {
    /// Computes the product of a slice of [`ComplexBigExponentFloat`]s, rounding each part of the
    /// result: the real part to `prec_re` bits with `rm_re`, and the imaginary part to `prec_im`
    /// bits with `rm_im`. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded product are less than, equal to, or greater than those of the
    /// exact product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// inputs from left to right gives; see [`ComplexBigExponentFloat::mul_prec_round`].
    ///
    /// The result never overflows or underflows. The exponents of the inputs may be very different,
    /// even if the exact product would then have too many bits to fit in memory.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::product_prec`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexBigExponentFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///         .collect();
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::product_prec_round(&xs, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-13.5+9.0312653i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexBigExponentFloat::product_prec_round(&xs, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-13.181808+9.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn product_prec_round(
        xs: &[Self],
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        product_helper(xs, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Computes the product of a slice of [`ComplexBigExponentFloat`]s, rounding the real part of
    /// the result to the nearest value with `prec_re` bits, and the imaginary part to the nearest
    /// value with `prec_im` bits. Two [`Ordering`]s are also returned, indicating whether the real
    /// and imaginary parts of the rounded product are less than, equal to, or greater than those of
    /// the exact product. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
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
    /// inputs from left to right gives; see [`ComplexBigExponentFloat::mul_prec_round`].
    ///
    /// The result never overflows or underflows. The exponents of the inputs may be very different,
    /// even if the exact product would then have too many bits to fit in memory.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::product_prec_round`] instead.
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
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let xs: Vec<ComplexBigExponentFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///         .collect();
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::product_prec(&xs, 5, 20);
    /// assert_eq!(z.to_string(), "-13.0+9.0312653i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexBigExponentFloat::product_prec(&xs, 20, 5);
    /// assert_eq!(z.to_string(), "-13.181808+9.00i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn product_prec(xs: &[Self], prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        product_helper(xs, (prec_re, prec_im), (Nearest, Nearest))
    }
}

impl Product<Self> for ComplexBigExponentFloat {
    /// Multiplies together all the [`ComplexBigExponentFloat`]s in an iterator. The result is
    /// exact.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1}) = \prod_{k=0}^{n-1} x_k.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::product_prec_round`] for the special cases.
    ///
    /// Warning: the exact product may need a number of bits proportional to the differences between
    /// the exponents of the real and imaginary parts of the inputs.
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
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let xs: Vec<ComplexBigExponentFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///         .collect();
    /// assert_eq!(
    ///     xs.into_iter()
    ///         .product::<ComplexBigExponentFloat>()
    ///         .to_string(),
    ///     "-13.18181228814493756352350+9.031264793080538276028820i"
    /// );
    /// ```
    #[inline]
    fn product<I: Iterator<Item = Self>>(xs: I) -> Self {
        xs.reduce(|product, x| product * x).unwrap_or(Self::ONE)
    }
}

impl<'a> Product<&'a Self> for ComplexBigExponentFloat {
    /// Multiplies together all the [`ComplexBigExponentFloat`]s in an iterator of references. The
    /// result is exact.
    ///
    /// $$
    /// f((x_k)_{k=0}^{n-1}) = \prod_{k=0}^{n-1} x_k.
    /// $$
    ///
    /// See [`ComplexBigExponentFloat::product_prec_round`] for the special cases.
    ///
    /// Warning: the exact product may need a number of bits proportional to the differences between
    /// the exponents of the real and imaginary parts of the inputs.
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
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let xs: Vec<ComplexBigExponentFloat> =
    ///     ["0.33333333-2.7182818i", "1.4142136+3.1415927i", "-1.6180340+0.5i"]
    ///         .iter()
    ///         .map(|s| ComplexBigExponentFloat::from_str(s).unwrap())
    ///         .collect();
    /// assert_eq!(
    ///     xs.iter().product::<ComplexBigExponentFloat>().to_string(),
    ///     "-13.18181228814493756352350+9.031264793080538276028820i"
    /// );
    /// ```
    #[inline]
    fn product<I: Iterator<Item = &'a Self>>(mut xs: I) -> Self {
        xs.next()
            .map_or(Self::ONE, |x| xs.fold(x.clone(), |product, x| product * x))
    }
}
