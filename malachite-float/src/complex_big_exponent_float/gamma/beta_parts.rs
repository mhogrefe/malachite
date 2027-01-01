// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::sum::sum_helper;
use crate::big_exponent_float::bracket::{
    BOUND_PREC, Bracket, atan_encl, cos_sin_encl, encl_add, encl_div, encl_div_signed, encl_exact,
    encl_mul, encl_mul_signed, encl_neg, encl_square_signed, encl_sub, encl_widen, exp_encl,
    floor_bracket, lesser, one_minus_exp_neg_encl, pi_encl,
};
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::beta::BetaArguments;
use crate::big_exponent_float::gamma::gamma::{
    LnGammaState, ln_gamma_shift_threshold, ln_gamma_terms, ln_of_encl,
};
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sparse::{
    EXACT, SparseComplex, SparseLimits, SparseReal, lowest_bit,
};
use crate::complex_big_exponent_float::bracket::{
    ComplexBracket, complex_encl_abs_squared, complex_encl_conjugate, complex_encl_div,
    complex_encl_mul, unrounded_from_bracket,
};
use crate::complex_big_exponent_float::gamma::digamma_parts::digamma_right_encl;
use crate::complex_big_exponent_float::gamma::gamma_parts::{
    huge_logarithm, rising_product, stirling_encl, stirling_mu_encl,
};
use crate::complex_big_exponent_float::rounding::beside;
use alloc::vec;
use alloc::vec::Vec;
use core::cmp::Ordering::*;
use core::cmp::max;
use core::mem::swap;
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::{
    AddMul, DivExact, IsPowerOf2, NegAssign, Parity, Pow, PowerOf2, UnsignedAbs,
};
use malachite_base::num::basic::traits::{NaN, One, OneHalf, Two, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, IsInteger, RoundingFrom, SaturatingFrom};
use malachite_base::num::exponential::traits::CeilingLogBase2;
use malachite_base::num::logic::traits::{NotAssign, SignificantBits};
use malachite_base::num::modular::traits::{Mod, ModPow};
use malachite_base::num::number_theory::traits::Lcm;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::gaussian_rational::GaussianRational;

// The beta function of complex numbers a and b that aren't both real is computed with enclosures of
// the real and imaginary parts, in a Ziv loop. The special values are those of Azurite's
// `AzComplexBigExpFloat/Beta.lean`. The rest is different. Let s = a + b and c = 1 - s. Then
//
// B(a, b) = Gamma(a)Gamma(b) / Gamma(s) = Gamma(a)Gamma(b)Gamma(c)sin(pi c) / pi,
//
// so B(a, b) = B(a, c)sin(pi c) / sin(pi b), and the same is true if a and b are exchanged.
//
// - If no part of a or b is large, the three gamma functions are enclosed separately, but their
//   exponential factors are combined.
// - Otherwise, at least two of a, b, and c are large. The quotient of their gamma functions is
//   computed with a combined Stirling's formula, so that the working precision depends on the size
//   of the least of the three, and not on that of the greatest.
// - The sums of a, b, and 1 are never computed exactly, since they may have too many bits. All the
//   errors are small relative to the parts themselves, so a part may be extremely small.
//
// If a, b, or s is an integer or extremely close to one, a part of B(a, b) may be 0, another number
// with few bits, or extremely close to such a number. In these cases B(a, b) is the product of a
// rational function of a and b, a factor that is close to 1, and, if only s is close to an integer,
// pi / sin(pi b). The rational function is computed exactly, and the other factor is given by the
// first terms of its power series.
//
// So these parts, among others, are found exactly:
//
// - If a or b is a positive integer, B(a, b) is a rational function of the other number.
// - If s is an integer, B(a, b) is the product of a rational function of a and pi / sin(pi a). If a
//   isn't real and its real part is x, the quotient of the parts of sin(pi a) is 0, infinite, or
//   transcendental, and the first two cases only occur if 2x is an integer. Then a part of B(a, b)
//   is 0 if and only if a part of the rational function is 0. This happens if b = conj(a), but not
//   only then: B(i, 4 - i) = -5 pi / (3 sinh(pi)) is real. By Nesterenko's theorem, pi and e^(pi y)
//   are algebraically independent if y is rational and not 0, so all the other parts are
//   transcendental.
// - If a - conj(b) is an integer, B(a, b) is the product of a real number and a rational function
//   of a. So one of its parts may be 0 even if neither a nor b is close to an integer: B((17 - 3i)
//   / 8, (1 + 3i) / 8) is imaginary.
//
// It isn't known whether there are any other cases where a part of B(a, b) has few bits. If there
// were such a case, the loop would not terminate.

// If a part of a or b has a larger exponent than this, the logarithms of the gamma functions are
// combined.
pub(crate) const LARGE_EXPONENT: u64 = 64;

// The distance to an integer is less than 2^`NEAR_EXPONENT` if the special cases are used.
pub(crate) const NEAR_EXPONENT: i32 = -16;

// At first, only integers up to this are considered in the special cases, because the products of
// many factors take time.
const MIN_INTEGER_LIMIT: u64 = 64;

// The number of terms of the products at first, and the least number later. If a number is an
// integer plus t, the product of n factors is a polynomial in t with n + 1 terms, and all of them
// may be greater than a term that is due to another small number. But this seldom matters.
const FIRST_TERMS: usize = 16;
const LATER_TERMS: usize = 128;

// Limits for the special cases, which depend on the working precision
#[derive(Clone, Copy)]
pub(crate) struct Limits {
    // The greatest number of factors
    factors: u64,
    // The limits for the products
    pub(crate) products: SparseLimits,
}

// A complex number, whose parts are the sums of these terms divided by a common denominator
#[derive(Clone)]
pub(crate) struct Point {
    pub(crate) re: Vec<BigExponentFloat>,
    pub(crate) im: Vec<BigExponentFloat>,
}

// The sum of an integer k and a number `zeta` whose parts are less than 2^`NEAR_EXPONENT` in
// absolute value. `zeta` is multiplied by the common denominator.
pub(crate) struct NearInteger {
    // `None` if k is too large
    k: Option<i64>,
    k_is_odd: bool,
    is_negative: bool,
    zeta: SparseComplex,
}

// The number 1 + t_1 * c_1 + t_2 * c_2 + ..., multiplied by d^`d_exponent`, where d is the common
// denominator. The pairs (t_k, c_k) are given. The t_k are exact, and the c_k have errors.
struct Correction {
    terms: Vec<[SparseComplex; 2]>,
    d_exponent: u64,
}

// A product and quotient of numbers. The factors in `numerator` and `denominator` are multiplied by
// the common denominator d.
pub(crate) struct Quotient {
    limits: SparseLimits,
    is_negative: bool,
    numerator: Vec<SparseComplex>,
    denominator: Vec<SparseComplex>,
    corrections: Vec<Correction>,
}

// A way to compute B(a, b) if some of the numbers a, b, and a + b are close to integers. See
// `ComplexBetaArguments::parts_near_integers`.
#[derive(Clone, Copy)]
pub(crate) enum Method {
    Both,
    One,
    Sum,
}

// A complex number e^`scale` * `factor`
struct Scaled {
    scale: Bracket,
    factor: ComplexBracket,
}

impl Scaled {
    fn mul(self, prec: u64, other: &Self) -> Self {
        Self {
            scale: encl_add(prec, &self.scale, &other.scale),
            factor: complex_encl_mul(prec, &self.factor, &other.factor),
        }
    }

    fn div(self, prec: u64, other: Self) -> Option<Self> {
        Some(Self {
            scale: encl_sub(prec, &self.scale, &other.scale),
            factor: complex_encl_div(prec, &self.factor, other.factor)?,
        })
    }
}

// This is like `unrounded_from_bracket`, but an exact 0 is allowed.
pub(crate) fn unrounded_part(x: &Bracket, prec: u64) -> Option<BigExponentFloat> {
    if x.0 == 0u32 && x.1 == 0u32 {
        Some(BigExponentFloat::ZERO)
    } else {
        unrounded_from_bracket(x, prec)
    }
}

// Adds the parts that have not been found yet.
pub(crate) fn fill_parts(
    found: &mut [Option<BigExponentFloat>; 2],
    parts: [Option<BigExponentFloat>; 2],
) {
    for (found, part) in found.iter_mut().zip(parts) {
        if found.is_none() {
            *found = part;
        }
    }
}

pub(crate) fn conjugate_if(x: ComplexBracket, b: bool) -> ComplexBracket {
    if b { complex_encl_conjugate(x) } else { x }
}

fn scale_encl(prec: u64, x: &ComplexBracket, y: &Bracket) -> ComplexBracket {
    x.each_ref().map(|x| encl_mul_signed(prec, x, y))
}

pub(crate) fn abs_encl(x: &Bracket) -> Bracket {
    if x.1 <= 0u32 { encl_neg(x) } else { x.clone() }
}

// The arctangent. The error is relative if the sign of x is known.
fn atan_signed_encl(prec: u64, x: &Bracket) -> Bracket {
    if x.0 >= 0u32 {
        atan_encl(prec, x)
    } else if x.1 <= 0u32 {
        encl_neg(&atan_encl(prec, &encl_neg(x)))
    } else {
        (
            x.0.atan_prec_round_ref(prec, Floor).0,
            x.1.atan_prec_round_ref(prec, Ceiling).0,
        )
    }
}

// The argument of a number that isn't a negative number or close to one, or `None` if the enclosure
// is too wide.
pub(crate) fn arg_encl(prec: u64, [x, y]: &ComplexBracket) -> Option<Bracket> {
    let abs_y = abs_encl(y);
    if x.0 > 0u32 && x.0 >= abs_y.1 {
        return Some(atan_signed_encl(prec, &encl_div_signed(prec, y, x)));
    }
    if abs_y.0 <= 0u32 {
        // The errors of the parts are relative, or small compared to the absolute value.
        fail_on_untested_path("arg_encl, sign unknown");
        return None;
    }
    let (lo, hi) = pi_encl(prec);
    let arg = encl_sub(
        prec,
        &(lo >> 1u32, hi >> 1u32),
        &atan_signed_encl(prec, &encl_div_signed(prec, x, &abs_y)),
    );
    Some(if y.1 <= 0u32 { encl_neg(&arg) } else { arg })
}

// e^(ix). The errors are relative if |x| <= 1.
fn cis_encl(prec: u64, x: &Bracket) -> Option<ComplexBracket> {
    if x.0 < 0u32 && x.1 <= 0u32 {
        Some(complex_encl_conjugate(cos_sin_encl(prec, &encl_neg(x))?))
    } else {
        cos_sin_encl(prec, x)
    }
}

// zeta(2) = pi^2 / 6
fn zeta_2_encl(prec: u64) -> Bracket {
    let pi = pi_encl(prec);
    encl_div(
        prec,
        &encl_mul(prec, &pi, &pi),
        &encl_exact(const { BigExponentFloat::const_from_unsigned(6) }),
    )
}

// zeta(3) = 5/2 * (1 / (1^3 C(2, 1)) - 1 / (2^3 C(4, 2)) + 1 / (3^3 C(6, 3)) - ...). See
// https://dlmf.nist.gov/25.6.E10.
fn zeta_3_encl(prec: u64) -> Bracket {
    let scale = prec + 32;
    let mut sum = Integer::ZERO;
    // 2^`scale` / C(2n, n), with an error of less than 2
    let mut t = Natural::power_of_2(scale - 1);
    let mut n = 1u64;
    while t != 0u32 {
        let term = Integer::from(&t / Natural::from(n).pow(3));
        if n.odd() {
            sum += term;
        } else {
            sum -= term;
        }
        t = t * Natural::from(n + 1) / Natural::from((n << 2) + 2);
        n += 1;
    }
    // The error of every term is less than 3, and the sum of the omitted terms is less than 3.
    let error = Integer::from(3 * (n + 1));
    let five = const { Integer::const_from_unsigned(5) };
    let end = |x: Integer| BigExponentFloat::from(x * &five) >> (scale + 1);
    (end(&sum - &error), end(sum + error))
}

// The real and imaginary parts of the trigamma function of x + iy, where x is at least about 1/2.
// About 40 bits are correct.
//
// With z = x + iy + n, psi'(z) = 1 / z + 1 / (2z^2) + 1 / (6z^3) - 1 / (30z^5) + 1 / (42z^7) + r.
// As shown in `digamma_nu_encl`, |r| is at most sec(arg(z) / 2)^10 / (30|z|^9), and since |arg z| <
// pi / 2, that is less than 2 / |z|^9. In the same way, |r'| <= 9 * sec(arg(z) / 2)^11 / (30|z|^10)
// < 16 / |z|^10, so |Im(r)| < 16|y| / Re(z)^10.
fn trigamma_right_encl(prec: u64, x: &ComplexBracket) -> Option<ComplexBracket> {
    const SHIFT: u64 = 64;
    let mut sum = [const { (BigExponentFloat::ZERO, BigExponentFloat::ZERO) }; 2];
    let add = |sum: &mut ComplexBracket, x: &ComplexBracket| {
        for (s, x) in sum.iter_mut().zip(x) {
            *s = encl_add(prec, s, x);
        }
    };
    let one = [encl_exact(BigExponentFloat::ONE), encl_exact(BigExponentFloat::ZERO)];
    let inverse = |j: u64| {
        let z = [encl_add(prec, &x[0], &encl_exact(BigExponentFloat::from(j))), x[1].clone()];
        complex_encl_div(prec, &one, z)
    };
    for j in 0..SHIFT {
        let u = inverse(j)?;
        add(&mut sum, &complex_encl_mul(prec, &u, &u));
    }
    let u = inverse(SHIFT)?;
    let u_squared = complex_encl_mul(prec, &u, &u);
    add(&mut sum, &u);
    add(
        &mut sum,
        &u_squared
            .each_ref()
            .map(|(lo, hi)| (lo >> 1u32, hi >> 1u32)),
    );
    let mut power = u;
    for c in [6i32, -30, 42] {
        power = complex_encl_mul(prec, &power, &u_squared);
        let divisor = encl_exact(BigExponentFloat::from(c.unsigned_abs()));
        let term = power.each_ref().map(|x| encl_div_signed(prec, x, &divisor));
        add(
            &mut sum,
            &if c < 0 {
                term.map(|x| encl_neg(&x))
            } else {
                term
            },
        );
    }
    let inverse = encl_add(prec, &x[0], &encl_exact(BigExponentFloat::from(SHIFT)))
        .0
        .reciprocal_prec_round(BOUND_PREC, Ceiling)
        .0;
    let error = inverse.pow_u_prec_round_ref(9, BOUND_PREC, Ceiling).0 << 1u32;
    let imaginary_error = [&error, &abs_encl(&x[1]).1]
        .into_iter()
        .fold(inverse, |x, y| {
            x.mul_prec_round_val_ref(y, BOUND_PREC, Ceiling).0
        })
        << 3u32;
    let imaginary_error = lesser(imaginary_error, error.clone());
    let [re, im] = &sum;
    Some([encl_widen(prec, re, &error), encl_widen(prec, im, &imaginary_error)])
}

// A number in the enclosure, with the width of the enclosure as the error
pub(crate) fn sparse_from_encl(x: &Bracket) -> SparseReal {
    let mut out = SparseReal::new(&x.0);
    let width = x.1.sub_prec_round_ref_ref(&x.0, BOUND_PREC, Ceiling).0;
    if let Some(e) = width.get_exponent() {
        out.add_error(e + Integer::ONE);
    }
    out
}

fn sparse_real_from_encl(x: &Bracket) -> SparseComplex {
    SparseComplex {
        real: sparse_from_encl(x),
        imaginary: SparseReal::new(&BigExponentFloat::ZERO),
    }
}

fn sparse_complex_from_encl(x: &ComplexBracket) -> SparseComplex {
    SparseComplex {
        real: sparse_from_encl(&x[0]),
        imaginary: sparse_from_encl(&x[1]),
    }
}

fn sparse_scale(x: &SparseComplex, y: &SparseReal) -> SparseComplex {
    SparseComplex {
        real: x.real.mul(y, EXACT),
        imaginary: x.imaginary.mul(y, EXACT),
    }
}

// The product, computed in a balanced way
fn sparse_product(factors: &[SparseComplex], limits: SparseLimits) -> SparseComplex {
    match factors {
        [] => SparseComplex {
            real: SparseReal::new(&BigExponentFloat::ONE),
            imaginary: SparseReal::new(&BigExponentFloat::ZERO),
        },
        [x] => x.clone(),
        _ => {
            let (xs, ys) = factors.split_at(factors.len() >> 1);
            sparse_product(xs, limits).mul(&sparse_product(ys, limits), limits)
        }
    }
}

// An enclosure of a `SparseReal`
pub(crate) fn encl_from_sparse(x: &SparseReal, prec: u64) -> Bracket {
    let (x, e) = x.rounded(prec);
    let x = encl_exact(x);
    if let Some(e) = e {
        encl_widen(prec, &x, &power_of_2_integer(e))
    } else {
        x
    }
}

impl Quotient {
    const fn new(limits: SparseLimits) -> Self {
        Self {
            limits,
            is_negative: false,
            numerator: Vec::new(),
            denominator: Vec::new(),
            corrections: Vec::new(),
        }
    }

    // Multiplies this by Gamma(k + t) / Gamma(1 + t), or by its reciprocal if `reciprocal` is true.
    // `shifted(j)` is t + j. The quotient is (t + 1)(t + 2)...(t + k - 1) if k is positive, and the
    // reciprocal of (t + k)(t + k + 1)...t otherwise.
    fn mul_gamma_quotient<F: Fn(i64) -> SparseComplex>(
        &mut self,
        k: i64,
        reciprocal: bool,
        shifted: F,
    ) {
        let factors = if k > 0 { 1..k } else { k..1 };
        if (k > 0) ^ reciprocal {
            self.numerator.extend(factors.map(shifted));
        } else {
            self.denominator.extend(factors.map(shifted));
        }
    }

    // The parts of the numerator, and the denominator, which is positive
    //
    // The exact numbers are multiplied first. Otherwise, the errors of the parts of a product like
    // (1 / t)(1 + tc) would be greater than necessary: its imaginary part would depend on the error
    // of the real part of c.
    pub(crate) fn evaluate(&self, d: Option<&BigExponentFloat>) -> (SparseComplex, SparseReal) {
        let denominator = sparse_product(&self.denominator, self.limits);
        let mut numerator = sparse_product(&self.numerator, self.limits)
            .mul(&denominator.clone().conjugate(), self.limits);
        let mut d_exponent =
            i64::exact_from(self.denominator.len()) - i64::exact_from(self.numerator.len());
        for c in &self.corrections {
            let mut sum = SparseComplex::zero();
            for [t, c] in &c.terms {
                sum = sum.add(
                    &numerator.mul(t, self.limits).mul(c, self.limits),
                    self.limits,
                );
            }
            if let Some(d) = d {
                let power = SparseReal::new(&d.pow(c.d_exponent));
                numerator = sparse_scale(&numerator, &power);
                d_exponent -= i64::exact_from(c.d_exponent);
            }
            numerator = numerator.add(&sum, self.limits);
        }
        if self.is_negative {
            numerator = numerator.neg();
        }
        let mut denominator = denominator.abs_squared(self.limits);
        if let Some(d) = d {
            let power = SparseReal::new(&d.pow(d_exponent.unsigned_abs()));
            if d_exponent >= 0 {
                numerator = sparse_scale(&numerator, &power);
            } else {
                denominator = denominator.mul(&power, EXACT);
            }
        }
        (numerator, denominator)
    }
}

// The arguments (a[0] + a[1] * i) / d and (b[0] + b[1] * i) / d. d is positive. The arguments are
// finite and not both real, and neither of them is a nonpositive integer. `d` is `None` if it is 1.
pub(crate) struct ComplexBetaArguments {
    pub(crate) a: [BigExponentFloat; 2],
    pub(crate) b: [BigExponentFloat; 2],
    pub(crate) d: Option<BigExponentFloat>,
}

impl ComplexBetaArguments {
    pub(crate) fn from_floats(a: ComplexBigExponentFloat, b: ComplexBigExponentFloat) -> Self {
        Self {
            a: [a.real, a.imaginary],
            b: [b.real, b.imaginary],
            d: None,
        }
    }

    pub(crate) fn from_float_and_rational(
        a: ComplexBigExponentFloat,
        b: &GaussianRational,
    ) -> Self {
        let numerator = b.numerator_ref();
        let d = b.denominator_ref();
        let b = [&numerator.real, &numerator.imaginary].map(BigExponentFloat::from);
        let a = [a.real, a.imaginary];
        let d = BigExponentFloat::from(d);
        if d.is_power_of_2() {
            Self {
                a,
                // The quotients are exact.
                b: b.map(|x| x.div_prec_ref_ref(&d, x.get_prec().unwrap_or(1)).0),
                d: None,
            }
        } else {
            Self {
                a: a.map(|x| x * &d),
                b,
                d: Some(d),
            }
        }
    }

    pub(crate) fn from_rationals(a: &GaussianRational, b: &GaussianRational) -> Self {
        let d = a.denominator_ref().lcm(b.denominator_ref());
        let [a, b] = [a, b].map(|z| {
            let factor = Integer::from((&d).div_exact(z.denominator_ref()));
            let numerator = z.numerator_ref();
            [&numerator.real, &numerator.imaginary].map(|x| BigExponentFloat::from(x * &factor))
        });
        Self {
            a,
            b,
            d: (d != 1u32).then(|| BigExponentFloat::from(d)),
        }
    }

    pub(crate) fn d(&self) -> BigExponentFloat {
        self.d.clone().unwrap_or(BigExponentFloat::ONE)
    }

    pub(crate) fn a_point(&self) -> Point {
        let [x, y] = self.a.clone();
        Point {
            re: vec![x],
            im: vec![y],
        }
    }

    pub(crate) fn b_point(&self) -> Point {
        let [x, y] = self.b.clone();
        Point {
            re: vec![x],
            im: vec![y],
        }
    }

    // a + b
    pub(crate) fn sum_point(&self) -> Point {
        let mut sum = self.a_point();
        let [x, y] = self.b.clone();
        sum.re.push(x);
        sum.im.push(y);
        sum
    }

    // 1 - z
    pub(crate) fn complement(&self, z: &Point) -> Point {
        let mut z = z.clone();
        z.re.iter_mut().for_each(NegAssign::neg_assign);
        z.im.iter_mut().for_each(NegAssign::neg_assign);
        z.re.push(self.d());
        z
    }

    // The sum of the terms divided by d. The error is relative.
    //
    // This is like `BetaArguments::quotient`.
    pub(crate) fn quotient(&self, terms: &[BigExponentFloat], prec: u64) -> Bracket {
        let mut lo = sum_helper(terms.iter(), prec, Floor).0;
        let mut hi = sum_helper(terms.iter(), prec, Ceiling).0;
        if let Some(d) = &self.d {
            lo.div_prec_round_assign_ref(d, prec, Floor);
            hi.div_prec_round_assign_ref(d, prec, Ceiling);
        }
        (lo, hi)
    }

    pub(crate) fn enclose(&self, z: &Point, prec: u64) -> ComplexBracket {
        [self.quotient(&z.re, prec), self.quotient(&z.im, prec)]
    }

    // An e such that the absolute value of the sum of the terms, divided by d, is less than 2^e, or
    // `None` if the sum is 0. The absolute value is at least 2^(e - 2).
    pub(crate) fn exponent(&self, terms: &[BigExponentFloat]) -> Option<Integer> {
        let x = self.quotient(terms, BOUND_PREC);
        abs_encl(&x).1.get_exponent().cloned()
    }

    // An e >= 0 such that the absolute value of the sum of the terms, divided by d, is less than
    // 2^e
    fn real_size(&self, terms: &[BigExponentFloat]) -> u64 {
        self.exponent(terms).map_or(0, |e| u64::saturating_from(&e))
    }

    // An e >= 0 such that both parts of z are less than 2^e in absolute value
    pub(crate) fn size(&self, z: &Point) -> u64 {
        max(self.real_size(&z.re), self.real_size(&z.im))
    }

    // Integers k and numbers r such that the sum of the terms, divided by d, is k + r / d, where |r
    // / d| is at most a little more than 1/2. The results are terms whose sum is kd, whether k is
    // odd, and terms whose sum is r.
    pub(crate) fn reduce(
        &self,
        terms: &[BigExponentFloat],
    ) -> (Vec<BigExponentFloat>, bool, Vec<BigExponentFloat>) {
        let mut kd = Vec::new();
        let mut r = Vec::new();
        let mut is_odd = false;
        for x in terms {
            let Some(prec) = x.get_prec() else {
                continue;
            };
            let (q, o) = if let Some(d) = &self.d {
                x.div_prec_ref_ref(d, prec)
            } else {
                (x.clone(), Equal)
            };
            if o == Equal && q.is_integer() {
                is_odd ^= !(q >> 1u32).is_integer();
                kd.push(x.clone());
            } else if let Some(d) = &self.d
                && x.is_integer()
            {
                // The exponent of x may be so large that the quotient has too many bits to fit in
                // memory, so only the remainder is computed: x = kd + t, where t is x mod 2d or
                // that minus d.
                let d = Natural::exact_from(&Integer::rounding_from(d, Exact).0);
                let modulus = &d << 1u32;
                let e = lowest_bit(x);
                let odd = Integer::rounding_from(&(x * power_of_2_integer(-&e)), Exact).0;
                let mut t = odd.mod_op(&Integer::from(&modulus)).unsigned_abs()
                    * Natural::TWO.mod_pow(Natural::exact_from(&e), &modulus)
                    % modulus;
                if t >= d {
                    t -= d;
                    is_odd.not_assign();
                }
                let t = BigExponentFloat::from(t);
                kd.push(x.clone());
                kd.push(-&t);
                r.push(t);
            } else {
                // The number of bits of x is at least about its exponent.
                let one = [x.clone()];
                let prec = u64::saturating_from(&self.exponent(&one).unwrap()) + BOUND_PREC;
                let k = Integer::rounding_from(&self.quotient(&one, prec).0, Nearest).0;
                is_odd ^= k.odd();
                let k = BigExponentFloat::from(k) * self.d();
                r.push(x - &k);
                kd.push(k);
            }
        }
        loop {
            let x = self.quotient(&r, BOUND_PREC).0;
            let correction = if x > 0.5f64 {
                self.d()
            } else if x < -0.5f64 {
                -self.d()
            } else {
                return (kd, is_odd, r);
            };
            is_odd.not_assign();
            r.push(-&correction);
            kd.push(correction);
        }
    }

    // Whether z is an integer, and if so, whether it is positive
    pub(crate) fn integer_sign(&self, z: &Point) -> Option<bool> {
        if self.exponent(&z.im).is_some() {
            return None;
        }
        let r = self.reduce(&z.re).2;
        self.exponent(&r)
            .is_none()
            .then(|| self.quotient(&z.re, BOUND_PREC).0 > 0u32)
    }

    // The limits for the products in `parts_near_integers` and `conjugate_product`. The number of
    // factors is limited so that the products don't have too many bits, but both limits grow with
    // the working precision `p`. So if the exact value is a rational function of the arguments, it
    // is found eventually. `level` is the number of times that the working precision was doubled.
    pub(crate) fn limits(&self, p: u64, level: u64) -> Limits {
        let bits = [&self.a[0], &self.a[1], &self.b[0], &self.b[1], &self.d()]
            .into_iter()
            .map(|x| x.get_prec().unwrap_or(1))
            .max()
            .unwrap();
        let (factors, terms) = if level == 0 {
            (MIN_INTEGER_LIMIT, FIRST_TERMS)
        } else {
            (
                max(MIN_INTEGER_LIMIT, p),
                // The time that the products take depends on the square of this.
                max(LATER_TERMS, usize::saturating_from(p >> 5u32)),
            )
        };
        Limits {
            factors: factors.min(((p << 6) + (1 << 14)) / bits + 1),
            products: SparseLimits { terms, prec: None },
        }
    }

    // z + jd
    fn shifted(&self, z: &SparseComplex, j: i64) -> SparseComplex {
        SparseComplex {
            real: z.real.add(
                &SparseReal::new(&(self.d() * BigExponentFloat::from(j))),
                EXACT,
            ),
            imaginary: z.imaginary.clone(),
        }
    }

    // z as a `NearInteger`, or `None` if it isn't close to an integer. Integers that are greater
    // than `limit` in absolute value aren't given.
    fn near_integer(&self, z: &Point, limit: u64) -> Option<NearInteger> {
        let is_near = |e: Option<Integer>| e.is_none_or(|e| e <= NEAR_EXPONENT);
        if !is_near(self.exponent(&z.im)) {
            return None;
        }
        let (kd, k_is_odd, r) = self.reduce(&z.re);
        if !is_near(self.exponent(&r)) {
            return None;
        }
        let k = self.quotient(&kd, BOUND_PREC).0;
        Some(NearInteger {
            k: k.get_exponent()
                .is_none_or(|e| *e <= 62u32)
                .then(|| i64::exact_from(&Integer::rounding_from(&k, Nearest).0))
                .filter(|k| k.unsigned_abs() <= limit),
            k_is_odd,
            is_negative: k < 0u32,
            zeta: SparseComplex {
                real: SparseReal::from_terms(r, None, EXACT),
                imaginary: SparseReal::from_terms(z.im.clone(), None, EXACT),
            },
        })
    }

    // cos(pi x) and sin(pi x), where x is the sum of the terms divided by d. The errors are
    // relative, and if one of the numbers is 0, it is exact.
    fn cos_sin_pi(&self, terms: &[BigExponentFloat], prec: u64) -> Option<[Bracket; 2]> {
        let (_, k_is_odd, mut r) = self.reduce(terms);
        let pi = pi_encl(prec);
        let mut r_encl = self.quotient(&r, prec);
        let is_negative = r_encl.1 < 0u32;
        if is_negative {
            r_encl = encl_neg(&r_encl);
        }
        let [mut c, mut s] = if r_encl.1 <= 0.25f64 {
            cos_sin_encl(prec, &encl_mul(prec, &r_encl, &pi))?
        } else {
            // 1/2 - |r|
            if !is_negative {
                r.iter_mut().for_each(NegAssign::neg_assign);
            }
            r.push(self.d() >> 1u32);
            let [s, c] = cis_encl(prec, &encl_mul_signed(prec, &self.quotient(&r, prec), &pi))?;
            [c, s]
        };
        if k_is_odd {
            c = encl_neg(&c);
        }
        if k_is_odd != is_negative {
            s = encl_neg(&s);
        }
        Some([c, s])
    }

    // sin(pi z) and cos(pi z), divided by e^(pi |y|), where z = x + iy, and pi |y|:
    //
    // sin(pi z) = sin(pi x)cosh(pi y) + i * cos(pi x)sinh(pi y), and
    //
    // cos(pi z) = cos(pi x)cosh(pi y) - i * sin(pi x)sinh(pi y).
    pub(crate) fn sin_cos_pi(
        &self,
        z: &Point,
        prec: u64,
    ) -> Option<([ComplexBracket; 2], Bracket)> {
        let [c, s] = self.cos_sin_pi(&z.re, prec)?;
        let y = self.quotient(&z.im, prec);
        let is_negative = y.1 < 0u32;
        let pi_y = encl_mul(prec, &abs_encl(&y), &pi_encl(prec));
        // (1 - q) / 2 and (1 + q) / 2, where q = e^(-2 pi |y|)
        let (lo, hi) = one_minus_exp_neg_encl(prec, &(&pi_y.0 << 1u32, &pi_y.1 << 1u32));
        let mut sinh = (lo >> 1u32, hi >> 1u32);
        let cosh = encl_sub(prec, &encl_exact(BigExponentFloat::ONE), &sinh);
        if is_negative {
            sinh = encl_neg(&sinh);
        }
        Some((
            [
                [encl_mul_signed(prec, &s, &cosh), encl_mul_signed(prec, &c, &sinh)],
                [encl_mul_signed(prec, &c, &cosh), encl_neg(&encl_mul_signed(prec, &s, &sinh))],
            ],
            pi_y,
        ))
    }

    // sin(pi z)
    fn sin_pi(&self, z: &Point, prec: u64) -> Option<Scaled> {
        let ([factor, _], scale) = self.sin_cos_pi(z, prec)?;
        Some(Scaled { scale, factor })
    }

    // Whether the real part of z is less than 1/2. This need not be exact.
    pub(crate) fn is_left(&self, z: &Point) -> bool {
        self.quotient(&z.re, BOUND_PREC).0 < 0.5f64
    }

    // Gamma(z), or 1 / Gamma(z) if `reciprocal` is true. The error of the logarithm is about 2^-w
    // if the parts of z are at most about 2^`extra` in absolute value.
    //
    // This is like `GammaArgument::scaled_enclosure`, but z may be real.
    fn gamma(
        &self,
        z: &Point,
        w: u64,
        extra: u64,
        reciprocal: bool,
        state: &LnGammaState,
    ) -> Option<Scaled> {
        let threshold = ln_gamma_shift_threshold(w, w);
        let prec =
            w + extra + (threshold.ceiling_log_base_2() << 2) + (u64::from(w.ilog2()) << 1) + 16;
        let is_left = self.is_left(z);
        let right = if is_left {
            self.complement(z)
        } else {
            z.clone()
        };
        let mut x = self.enclose(&right, prec);
        let is_negative = x[1].1 < 0u32;
        x = conjugate_if(x, is_negative);
        let ([s_re, s_im], shift) = stirling_encl(prec, w, threshold, &x, state)?;
        let sqrt_tau = encl_div(
            prec,
            &encl_exact(BigExponentFloat::ONE),
            &floor_bracket(
                BigExponentFloat::one_over_sqrt_tau_prec_round(prec, Floor).0,
                prec,
            ),
        );
        let mut factor = scale_encl(prec, &cos_sin_encl(prec, &s_im)?, &sqrt_tau);
        if shift != 0 {
            factor = complex_encl_div(prec, &factor, rising_product(prec, &x, 0, shift))?;
        }
        let gamma = Scaled {
            scale: s_re,
            factor: conjugate_if(factor, is_negative),
        };
        let one = Scaled {
            scale: encl_exact(BigExponentFloat::ZERO),
            factor: [encl_exact(BigExponentFloat::ONE), encl_exact(BigExponentFloat::ZERO)],
        };
        if is_left {
            // Gamma(z) = pi / (sin(pi z)Gamma(1 - z))
            let mut inverse = gamma.mul(prec, &self.sin_pi(z, prec)?);
            let pi = pi_encl(prec);
            inverse.factor = inverse.factor.map(|x| encl_div_signed(prec, &x, &pi));
            if reciprocal {
                Some(inverse)
            } else {
                one.div(prec, inverse)
            }
        } else if reciprocal {
            one.div(prec, gamma)
        } else {
            Some(gamma)
        }
    }

    // ln(Gamma(x) / Gamma(t)), where t = x + y, x and t are large, y isn't larger than either of
    // them, and the absolute values of the arguments of x and t are at most about 3 pi / 4. By
    // Stirling's formula, this is
    //
    // -y ln t - (x - 1/2) ln(1 + y / x) + y + mu(x) - mu(t).
    //
    // The angle between x and t is at most pi / 3, so the principal values of the logarithms are
    // the right ones.
    pub(crate) fn ln_gamma_quotient(
        &self,
        [x, y, t]: [&Point; 3],
        w: u64,
        prec: u64,
        state: &LnGammaState,
    ) -> Option<ComplexBracket> {
        let [x, y, t] = [x, y, t].map(|z| self.enclose(z, prec));
        let mu = |z: &ComplexBracket| {
            let is_negative = z[1].1 < 0u32;
            let z = conjugate_if(z.clone(), is_negative);
            let norm = complex_encl_abs_squared(prec, &z);
            let e = u64::saturating_from(&(norm.0.get_exponent().unwrap() >> 1u32));
            conjugate_if(
                stirling_mu_encl(prec, w, ln_gamma_terms(w, e), &z, &norm, state),
                is_negative,
            )
        };
        let half = |(lo, hi): Bracket| (lo >> 1u32, hi >> 1u32);
        let ln_t =
            [half(ln_of_encl(&complex_encl_abs_squared(prec, &t), prec)), arg_encl(prec, &t)?];
        // |1 + u|^2 = 1 + v
        let x_norm = complex_encl_abs_squared(prec, &x);
        let [u_re, u_im] = complex_encl_mul(prec, &y, &complex_encl_conjugate(x.clone()))
            .map(|z| encl_div_signed(prec, &z, &x_norm));
        let v = encl_add(
            prec,
            &(&u_re.0 << 1u32, &u_re.1 << 1u32),
            &encl_add(
                prec,
                &encl_square_signed(prec, &u_re),
                &encl_square_signed(prec, &u_im),
            ),
        );
        if v.0 <= -0.875f64 {
            // Since |t| >= |y|, |t| >= |x| / 2, so v >= -3/4.
            fail_on_untested_path("ln_gamma_quotient, t much smaller than x");
            return None;
        }
        let ln_1_plus_u = [
            half((
                v.0.ln_1_plus_x_prec_round(prec, Floor).0,
                v.1.ln_1_plus_x_prec_round(prec, Ceiling).0,
            )),
            arg_encl(
                prec,
                &[encl_add(prec, &encl_exact(BigExponentFloat::ONE), &u_re), u_im],
            )?,
        ];
        let x_minus_half =
            [encl_sub(prec, &x[0], &encl_exact(BigExponentFloat::ONE_HALF)), x[1].clone()];
        let sum = complex_encl_mul(prec, &y, &ln_t);
        let product = complex_encl_mul(prec, &x_minus_half, &ln_1_plus_u);
        let (mu_x, mu_t) = (mu(&x), mu(&t));
        let mut out = y;
        for (i, out) in out.iter_mut().enumerate() {
            *out = encl_sub(
                prec,
                &encl_add(prec, out, &mu_x[i]),
                &encl_add(prec, &encl_add(prec, &sum[i], &product[i]), &mu_t[i]),
            );
        }
        Some(out)
    }

    // B(a, b), if a part of a or b is large. Let y be the least of a, b, and c.
    //
    // - If y is a or b, and x is the other one, B(a, b) = Gamma(y) * Gamma(x) / Gamma(x + y).
    // - If y = c, B(a, b) = pi / (sin(pi b)Gamma(s)) * Gamma(a) / Gamma(a + y).
    //
    // If x or x + y is close to the negative real axis, or closer to it than to the imaginary axis,
    // the angle between x and x + y, which is at most pi / 3, ensures that the real parts of both
    // are negative. Then
    //
    // Gamma(x) / Gamma(x + y) = sin(pi(x + y)) / sin(pi x) * Gamma(1 - x - y) / Gamma(1 - x).
    //
    // The working precision depends on the size of y, and on that of the logarithm of sin(pi b) if
    // it occurs. But if `is_estimate` is true, it doesn't, and the error of the logarithm may be
    // great.
    fn large_enclosure(&self, w: u64, is_estimate: bool, state: &LnGammaState) -> Option<Scaled> {
        let (mut a, mut b, s) = (self.a_point(), self.b_point(), self.sum_point());
        let c = self.complement(&s);
        let [a_norm, b_norm, c_norm] = [&a, &b, &c]
            .map(|z| complex_encl_abs_squared(BOUND_PREC, &self.enclose(z, BOUND_PREC)).1);
        let c_is_least = c_norm <= a_norm && c_norm <= b_norm;
        if c_is_least {
            if self.integer_sign(&b).is_some() {
                swap(&mut a, &mut b);
            }
        } else if a_norm <= b_norm {
            // Now b is the least number.
            swap(&mut a, &mut b);
        }
        // The size of the logarithm of the gamma function of a number that is less than 2^e is at
        // most about 2^e * e.
        let e = max(self.size(&a), self.size(&b));
        let extra = (u64::from(e.saturating_add(4).ilog2()) << 1)
            + if is_estimate {
                LARGE_EXPONENT
            } else if c_is_least {
                max(self.size(&s), self.real_size(&b.im))
            } else {
                self.size(&b)
            };
        let prec = w + extra + 32;
        let mut x = a;
        let (mut out, y, mut t) = if c_is_least {
            let mut sin = self.sin_pi(&b, prec)?;
            let pi = pi_encl(prec);
            sin.factor = sin.factor.map(|x| encl_div_signed(prec, &x, &pi));
            (
                self.gamma(&s, w, extra, true, state)?.div(prec, sin)?,
                c,
                self.complement(&b),
            )
        } else {
            (self.gamma(&b, w, extra, false, state)?, b, s)
        };
        let is_far_left = |z: &Point| {
            let [x, y] = self.enclose(z, BOUND_PREC);
            x.1 < 0u32 && -&x.1 > abs_encl(&y).1
        };
        if is_far_left(&x) || is_far_left(&t) {
            let mut sin_t = self.sin_pi(&t, prec)?;
            let mut sin_x = self.sin_pi(&x, prec)?;
            // The logarithms of the scales may be much greater than their difference, which is pi *
            // (|Im(t)| - |Im(x)|).
            let mut difference = Vec::new();
            for (z, is_t) in [(&t, true), (&x, false)] {
                let is_negative = self.quotient(&z.im, BOUND_PREC).1 < 0u32;
                difference.extend(
                    z.im.iter()
                        .map(|x| if is_negative == is_t { -x } else { x.clone() }),
                );
            }
            sin_t.scale = encl_mul_signed(prec, &self.quotient(&difference, prec), &pi_encl(prec));
            sin_x.scale = encl_exact(BigExponentFloat::ZERO);
            out = out.mul(prec, &sin_t).div(prec, sin_x)?;
            (x, t) = (self.complement(&t), self.complement(&x));
        }
        let [scale, im] = self.ln_gamma_quotient([&x, &y, &t], w, prec, state)?;
        Some(out.mul(
            prec,
            &Scaled {
                scale,
                factor: cis_encl(prec, &im)?,
            },
        ))
    }

    // If a - conj(b) is an integer n, the product of (z)(z + 1)...(z + |n| - 1), where z is conj(b)
    // if n is positive, and conj(a) otherwise. B(a, b) is the product of this and of a real number:
    //
    // If n is positive, Gamma(a) = Gamma(conj(b))conj(b)(conj(b) + 1)...(conj(b) + n - 1), and
    // Gamma(b)Gamma(conj(b)) / Gamma(a + b) is real. The other case is symmetric.
    //
    // The result is multiplied by a power of d, and it is `None` if |n| is greater than the limit.
    pub(crate) fn conjugate_product(&self, limits: Limits) -> Option<SparseComplex> {
        if self.exponent(&self.sum_point().im).is_some() {
            return None;
        }
        let difference = Point {
            re: vec![self.a[0].clone(), -&self.b[0]],
            im: vec![],
        };
        let is_positive = self.integer_sign(&difference)?;
        let n = self.quotient(&difference.re, BOUND_PREC).0;
        if n.get_exponent().is_some_and(|e| *e > 62u32) {
            return None;
        }
        let n = i64::exact_from(&Integer::rounding_from(&n, Exact).0);
        if n.unsigned_abs() > limits.factors {
            return None;
        }
        let [x, y] = if is_positive { &self.b } else { &self.a };
        let d = self.d();
        let factors = (0..n.unsigned_abs())
            .map(|j| SparseComplex {
                real: SparseReal::from_terms(
                    vec![x.clone(), &d * BigExponentFloat::from(j)],
                    None,
                    EXACT,
                ),
                imaginary: SparseReal::new(&-y),
            })
            .collect::<Vec<_>>();
        Some(sparse_product(&factors, limits.products))
    }

    // Enclosures of the parts of B(a, b) at the Ziv level `w`, or `None` if there are none at this
    // level. If `for_float` is true, numbers that are far out of the range of `Float`s are replaced
    // by other such numbers with the same signs.
    //
    // If the quotient of the parts is that of the parts of `conjugate_product`, the part that may
    // be less accurate is computed from the other one, so a part may also be found to be 0.
    fn enclosure(
        &self,
        w: u64,
        conjugate_product: Option<&SparseComplex>,
        for_float: bool,
        state: &LnGammaState,
    ) -> Option<ComplexBracket> {
        let adjusted = |factor: ComplexBracket| {
            let Some(product) = conjugate_product else {
                return factor;
            };
            let prec = w + 16;
            let product = [&product.real, &product.imaginary].map(|x| encl_from_sparse(x, prec));
            let i = usize::from(abs_encl(&product[1]).0 > abs_encl(&product[0]).0);
            let mut factor = factor;
            // The divisor isn't 0, because the product isn't.
            let is_negative = product[i].1 < 0u32;
            let mut quotient = encl_div_signed(prec, &product[1 - i], &abs_encl(&product[i]));
            if is_negative {
                quotient = encl_neg(&quotient);
            }
            factor[1 - i] = encl_mul_signed(prec, &factor[i], &quotient);
            factor
        };
        let (a, b) = (self.a_point(), self.b_point());
        let size = max(self.size(&a), self.size(&b));
        let scaled = if size <= LARGE_EXPONENT {
            // The size of the logarithm of a gamma function is at most about 2^e * e.
            let extra = size + (u64::from((size + 4).ilog2()) << 1);
            let prec = w + extra + 16;
            self.gamma(&a, w, extra, false, state)?
                .mul(prec, &self.gamma(&b, w, extra, false, state)?)
                .mul(prec, &self.gamma(&self.sum_point(), w, extra, true, state)?)
        } else {
            if for_float
                && let Some(Scaled { scale, factor }) = self.large_enclosure(w, true, state)
            {
                // Usually the real part of the logarithm is so large that its value doesn't matter.
                let huge = huge_logarithm();
                let scale = if scale.0 >= huge {
                    Some(huge)
                } else if scale.1 <= -&huge {
                    Some(-huge)
                } else {
                    None
                };
                if let Some(scale) = scale {
                    return Some(scale_encl(
                        w,
                        &adjusted(factor),
                        &exp_encl(w, &encl_exact(scale))?,
                    ));
                }
            }
            self.large_enclosure(w, false, state)?
        };
        let prec = w + 16;
        Some(scale_encl(
            prec,
            &adjusted(scaled.factor),
            &exp_encl(prec, &scaled.scale)?,
        ))
    }

    // psi(z). The error is about 2^-w, relative to the parts if they are small.
    //
    // This is like `GammaArgument::digamma_enclosure`, but z may be real.
    fn digamma(&self, z: &Point, w: u64, state: &LnGammaState) -> Option<ComplexBracket> {
        let threshold = ln_gamma_shift_threshold(w, w);
        let prec = w + (threshold.ceiling_log_base_2() << 1) + (u64::from(w.ilog2()) << 1) + 16;
        let is_left = self.is_left(z);
        let mut x = self.enclose(
            &if is_left {
                self.complement(z)
            } else {
                z.clone()
            },
            prec,
        );
        let is_negative = x[1].1 < 0u32;
        x = conjugate_if(x, is_negative);
        let psi = conjugate_if(
            digamma_right_encl(prec, w, threshold, &x, state)?,
            is_negative,
        );
        if !is_left {
            return Some(psi);
        }
        // psi(z) = psi(1 - z) - pi * cos(pi z) / sin(pi z)
        let ([sin, cos], _) = self.sin_cos_pi(z, prec)?;
        let cot = scale_encl(prec, &complex_encl_div(prec, &cos, sin)?, &pi_encl(prec));
        Some([encl_sub(prec, &psi[0], &cot[0]), encl_sub(prec, &psi[1], &cot[1])])
    }

    // psi'(z). About 40 bits are correct.
    fn trigamma(&self, z: &Point) -> Option<ComplexBracket> {
        const PREC: u64 = 96;
        if !self.is_left(z) {
            return trigamma_right_encl(PREC, &self.enclose(z, PREC));
        }
        // psi'(z) = (pi / sin(pi z))^2 - psi'(1 - z)
        let right = trigamma_right_encl(PREC, &self.enclose(&self.complement(z), PREC))?;
        let Scaled { scale, factor } = self.sin_pi(z, PREC)?;
        let pi = [pi_encl(PREC), encl_exact(BigExponentFloat::ZERO)];
        let quotient = complex_encl_div(PREC, &pi, factor)?;
        let square = complex_encl_mul(PREC, &quotient, &quotient);
        // e^(-2 pi |y|) doesn't matter if it is less than 2^-1024.
        let (lo, hi) = encl_neg(&scale);
        let q = if hi < -512i32 {
            (
                BigExponentFloat::ZERO,
                BigExponentFloat::power_of_2(-1024i64),
            )
        } else {
            exp_encl(PREC, &(lo << 1u32, hi << 1u32))?
        };
        let square = scale_encl(PREC, &square, &q);
        Some([encl_sub(PREC, &square[0], &right[0]), encl_sub(PREC, &square[1], &right[1])])
    }

    // Exponents of bounds for the greater part of a number, the real part, and the imaginary part.
    // The number is divided by d. The results for parts that are 0 are `None`.
    fn exponents(&self, x: &SparseComplex) -> [Option<Integer>; 3] {
        let e_d = self
            .d
            .as_ref()
            .map_or(Integer::ZERO, |d| d.get_exponent().unwrap() - Integer::ONE);
        let [re, im] = [&x.real, &x.imaginary].map(|x| x.exponent().map(|e| e - &e_d));
        [max(re.clone(), im.clone()), re, im]
    }

    // The sum of 1 and the products of the pairs of numbers in `terms`, divided by the powers of d
    // that are also given there
    fn correction(&self, terms: Vec<([SparseComplex; 2], u64)>) -> Correction {
        let d = self.d();
        let d_exponent = terms.iter().map(|t| t.1).max().unwrap();
        Correction {
            terms: terms
                .into_iter()
                .map(|([t, c], e)| {
                    [sparse_scale(&t, &SparseReal::new(&(&d).pow(d_exponent - e))), c]
                })
                .collect(),
            d_exponent,
        }
    }

    // Multiplies `out` by Gamma(1 + x)Gamma(1 + y) / Gamma(1 + x + y), where x and y are the values
    // of `zeta` of two `NearInteger`s.
    //
    // The logarithm is the sum of the (-1)^n * zeta(n) / n * (x^n + y^n - (x + y)^n) for n > 1. So
    // the number is
    //
    // 1 + xy(-zeta(2) + zeta(3)(x + y) - zeta(4)(x^2 + y^2) + (zeta(2)^2 / 2 - 3 zeta(4) / 2)xy +
    // e),
    //
    // where e is a power series in x and y with real coefficients and without terms of a degree
    // less than 3. Since zeta(2)^2 = 5 zeta(4) / 2, the coefficient of xy is -zeta(4) / 4. The
    // absolute values of the coefficients of e of degree 3 add up to less than 11, those of degree
    // 4 to less than 32, and the others don't matter, because |x| and |y| are less than 2^-15.
    //
    // Let r and s be the greatest absolute values of the real and imaginary parts of x and y, and
    // let m be the greater of |x| and |y|. Every term of the real part of a power product contains
    // an even power of the imaginary parts, and every term of the imaginary part an odd one. So
    // |Re(e)| < 64(rm^2 + m^4) and |Im(e)| < 64(r^2 * s + s^3). And if y = conj(x), e is real, so
    // |Im(e)| < 512|y - conj(x)|m^2 in any case.
    fn push_gamma_correction(
        &self,
        out: &mut Quotient,
        x: &SparseComplex,
        y: &SparseComplex,
        p: u64,
    ) {
        let ([e_x, a, b], [e_y, c, d]) = (self.exponents(x), self.exponents(y));
        let (Some(e_x), Some(e_y)) = (e_x, e_y) else {
            // x or y is 0.
            return;
        };
        let xy = x.mul(y, EXACT);
        let (lo, hi) = zeta_2_encl(p);
        let minus_zeta_2 = sparse_real_from_encl(&(-&hi, -&lo));
        let (r, s) = (max(a, c), max(b, d));
        // m < 2^(e_m + 1)
        let e_m = max(e_x, e_y);
        let twice_e_m = &e_m << 1u32;
        let mut e = SparseComplex::zero();
        e.real.add_error(
            max(r.as_ref().map(|r| r + &twice_e_m), Some(&twice_e_m << 1u32)).unwrap()
                + const { Integer::const_from_unsigned(11) },
        );
        let difference = y.add(&x.clone().conjugate().neg(), EXACT);
        if let (Some(s), [Some(e_difference), _, _]) = (s, self.exponents(&difference)) {
            let bound = max(r, Some(s.clone())).unwrap() * Integer::TWO
                + s
                + const { Integer::const_from_unsigned(7) };
            let other_bound = e_difference + twice_e_m + const { Integer::const_from_unsigned(11) };
            e.imaginary.add_error(bound.min(other_bound));
        }
        let cubic = xy.mul(&x.add(y, EXACT), EXACT);
        // zeta(4) = 2 zeta(2)^2 / 5
        let (lo, hi) = encl_div(
            p,
            &encl_mul(p, &(lo.clone(), hi.clone()), &(lo.clone(), hi.clone())),
            &encl_exact(const { BigExponentFloat::const_from_unsigned(5) }),
        );
        let minus_quarter_zeta_4 = (-hi >> 1u32, -lo >> 1u32);
        // 4x^2 + 4y^2 + xy
        let four = SparseReal::new(&const { BigExponentFloat::const_from_unsigned(4) });
        let quadratic = sparse_scale(&x.mul(x, EXACT).add(&y.mul(y, EXACT), EXACT), &four)
            .add(&xy, EXACT)
            .mul(&xy, EXACT);
        out.corrections.push(self.correction(vec![
            ([xy.clone(), minus_zeta_2], 2),
            ([cubic, sparse_real_from_encl(&zeta_3_encl(p))], 3),
            ([quadratic, sparse_real_from_encl(&minus_quarter_zeta_4)], 4),
            ([xy, e], 2),
        ]));
    }

    // Multiplies `out` by pi x / sin(pi x), where x is the value of `zeta` of a `NearInteger`.
    //
    // The number is 1 + x^2 * (zeta(2) + e), where e is a power series in x^2 with real
    // coefficients. The series shows that |e| < 2|x|^2 and |Im(e)| < 2|Im(x^2)| = 4|Re(x)Im(x)|.
    fn push_sin_correction(&self, out: &mut Quotient, x: &SparseComplex, p: u64) {
        let [Some(e_x), re, im] = self.exponents(x) else {
            return;
        };
        let mut c = sparse_real_from_encl(&zeta_2_encl(p));
        c.real
            .add_error((e_x << 1u32) + const { Integer::const_from_unsigned(3) });
        if let (Some(re), Some(im)) = (re, im) {
            c.imaginary.add_error(re + im + Integer::TWO);
        }
        out.corrections
            .push(self.correction(vec![([x.mul(x, EXACT), c], 2)]));
    }

    // Multiplies `out` by x * sin(pi(x + y)) / ((x + y)sin(pi x)), where x and y are the values of
    // `zeta` of two `NearInteger`s.
    //
    // ln(sin(pi x) / (pi x)) = -zeta(2)x^2 - zeta(4)x^4 / 2 - .... So the number is 1 + y(2x + y)
    // (-zeta(2) + e), where e is a power series in x and y with real coefficients, whose terms have
    // even degrees that are at least 2. The absolute values of the coefficients of degree 2 add up
    // to less than 7. With r, s, and m as in `push_gamma_correction`, |e| < 8m^2 and |Im(e)| <
    // 16rs.
    fn push_sin_quotient_correction(
        &self,
        out: &mut Quotient,
        x: &SparseComplex,
        y: &SparseComplex,
        p: u64,
    ) {
        let ([e_x, a, b], [e_y, c, d]) = (self.exponents(x), self.exponents(y));
        let (lo, hi) = zeta_2_encl(p);
        let mut e = sparse_real_from_encl(&(-hi, -lo));
        if let Some(e_m) = max(e_x, e_y) {
            e.real
                .add_error((e_m << 1u32) + const { Integer::const_from_unsigned(4) });
        }
        if let (Some(r), Some(s)) = (max(a, c), max(b, d)) {
            e.imaginary
                .add_error(r + s + const { Integer::const_from_unsigned(4) });
        }
        let difference = x.add(x, EXACT).add(y, EXACT).mul(y, EXACT);
        out.corrections
            .push(self.correction(vec![([difference, e], 2)]));
    }

    // The imaginary part of psi(1 + z), if z = x + iy, where x is large and y is so much smaller
    // that the result is close to y / x.
    //
    // Let q = y / x. The imaginary part is arctan(q) - y / (2|z|^2) + Im(nu(z)), where nu(z) =
    // psi(z)
    // - ln z + 1 / (2z). arctan(q) differs from q - q^3 / 3 by at most |q|^5 / 5, y / (2|z|^2) from
    // y / (2x^2) by at most |q|^3 / (2x), and |Im(nu(z))| < |y| / (5x^3).
    fn digamma_imaginary_part_near_quotient(&self, z: &Point, p: u64) -> Option<SparseReal> {
        let x = self.quotient(&z.re, p).0;
        if x <= 0u32 || *x.get_exponent()? <= 16u32 {
            return None;
        }
        // The quotient of two numerators is used, so that the result is exact if possible.
        let (re, im) = (
            sum_helper(z.re.iter(), p, Nearest),
            sum_helper(z.im.iter(), p, Nearest),
        );
        let (q, o) = im.0.div_prec_ref_ref(&re.0, p);
        let e_q = q.get_exponent()?.clone();
        if e_q > -16i32 {
            return None;
        }
        // 1 / x < 2^i
        let i = Integer::TWO - x.get_exponent().unwrap();
        // The relative errors of these numbers are less than 2^(4 - p).
        let cube = q
            .square_prec_ref(p)
            .0
            .mul_prec_val_ref(&q, p)
            .0
            .div_prec(const { BigExponentFloat::const_from_unsigned(3) }, p)
            .0;
        let half = q.div_prec_ref_val(x, p).0 >> 1u32;
        let three = const { Integer::const_from_unsigned(3) };
        let e_cube = &e_q * &three;
        let relative = const { Integer::const_from_unsigned(4) } - Integer::from(p);
        let mut sum = SparseReal::from_terms(
            vec![q, -cube, -half],
            Some(&e_q * const { Integer::const_from_unsigned(5) }),
            EXACT,
        );
        sum.add_error(&e_cube + &i);
        sum.add_error(&e_q + (&i << 1u32));
        sum.add_error(e_cube + &relative);
        sum.add_error(&e_q + i + &relative);
        if o != Equal || re.1 != Equal || im.1 != Equal {
            sum.add_error(e_q + relative);
        }
        Some(sum)
    }

    // Multiplies `out` by Gamma(1 + z)Gamma(1 + t) / Gamma(1 + z + t), or by Gamma(1 + z) /
    // (Gamma(1 + z + t)Gamma(1 - t)) if `reciprocal` is true, where t is small, and z isn't close
    // to a negative integer. Returns `None` if t isn't small enough.
    //
    // This is e^(ut + vt^2 + e) = 1 + ut + (u^2 / 2 + v)t^2 + rt^3, where u = psi(1) - psi(1 + z)
    // and v = (+-psi'(1) - psi'(1 + z)) / 2; the sign is negative if `reciprocal` is true.
    //
    // Let D <= 1/4 be at most half the distance from z to -1, -2, .... For numbers z' and t'
    // instead of z and t, such that z' is at least 2D away from the negative integers, and |t'| <=
    // D / 4, with q = 1 / D and |z'| < 2^(s - 1), the series of psi and its derivatives give
    //
    // |u| < 2q + 10 + 3s, |v| < q^2 + 5/2, and |e| < (6q^3 + 2)|t'|^3.
    //
    // So with S = (7 + 3s)q^3, |u|, |v|, and |e / t'^3| add up to less than S - 1, and if |t'| <= 1
    // / (4S), |r| < 2S^3.
    //
    // r is a real analytic function of z and t. If |t| <= 1 / (8S), Cauchy's estimate, with circles
    // of radius 1 / (8S) around t' and D around z', gives |Im(r)| < 16S^4 * |Im(t)| + 2q * S^3 *
    // |Im(z)|, if D belongs to the real part of z. If the real part x is greater than 1, the circle
    // around z' may have a radius of x / 2, so that q can be replaced by 2 / x.
    fn push_digamma_correction(
        &self,
        out: &mut Quotient,
        z: &Point,
        t: &SparseComplex,
        reciprocal: bool,
        p: u64,
        state: &LnGammaState,
    ) -> Option<()> {
        let [e_t, _, e_t_im] = self.exponents(t);
        let Some(e_t) = e_t else {
            return Some(());
        };
        // |t| < 2^r
        let r = e_t + Integer::ONE;
        let s = Integer::from(self.size(z) + 1);
        let three = const { Integer::const_from_unsigned(3) };
        let s_bits = Integer::from(
            const { Integer::const_from_unsigned(7) }
                .add_mul(s, &three)
                .significant_bits(),
        );
        // The base-2 logarithms of q and S
        let logs = |distance_exponent: Option<Integer>| {
            let log_q = max(
                const { Integer::const_from_signed(3) } - distance_exponent?,
                Integer::TWO,
            );
            let log_s = (&s_bits).add_mul(&log_q, &three);
            // 2S * 2|t| <= 1/2
            (&log_s + &r <= -3i32).then_some((log_q, log_s))
        };
        let re = self.quotient(&z.re, BOUND_PREC).0;
        let remainder_exponent = if re >= -0.5f64 {
            Some(Integer::ZERO)
        } else {
            self.exponent(&self.reduce(&z.re).2)
        };
        let e_z_im = self.exponent(&z.im);
        let log_s = logs(max(remainder_exponent.clone(), e_z_im.clone()))?.1;
        let mut error = SparseComplex::zero();
        let real_error = Integer::ONE.add_mul(log_s, &three);
        if e_t_im.is_some() || e_z_im.is_some() {
            let bound = logs(remainder_exponent).map(|(log_q, log_s)| {
                let log_inverse_radius =
                    (re > 1u32).then(|| Integer::TWO - re.get_exponent().unwrap());
                let log_cube = &log_s * &three;
                max(
                    e_t_im
                        .map(|e| &log_cube + log_s + e + const { Integer::const_from_unsigned(5) }),
                    e_z_im.map(|e| {
                        &log_cube + log_inverse_radius.unwrap_or(log_q) + e + Integer::TWO
                    }),
                )
                .unwrap()
            });
            error
                .imaginary
                .add_error(bound.map_or_else(|| real_error.clone(), |e| e.min(real_error.clone())));
        }
        error.real.add_error(real_error);
        let w = max(p, BOUND_PREC);
        let mut one_plus_z = z.clone();
        one_plus_z.re.push(self.d());
        let psi = self.digamma(&one_plus_z, w, state)?;
        let minus_gamma = encl_neg(&floor_bracket(
            BigExponentFloat::eulers_constant_prec_round(w, Floor).0,
            w,
        ));
        let u = [encl_sub(w, &minus_gamma, &psi[0]), encl_neg(&psi[1])];
        let psi_1 = self.trigamma(&one_plus_z)?;
        let mut zeta_2 = zeta_2_encl(w);
        if reciprocal {
            zeta_2 = encl_neg(&zeta_2);
        }
        let u_squared = complex_encl_mul(w, &u, &u);
        let half = |(lo, hi): Bracket| (lo >> 1u32, hi >> 1u32);
        let v = [
            half(encl_sub(w, &encl_add(w, &u_squared[0], &zeta_2), &psi_1[0])),
            half(encl_sub(w, &u_squared[1], &psi_1[1])),
        ];
        let mut u = sparse_complex_from_encl(&u);
        if let Some(im) = self.digamma_imaginary_part_near_quotient(z, w)
            && im.error_exponent() < u.imaginary.error_exponent()
        {
            u.imaginary = im.neg();
        }
        let square = t.mul(t, EXACT);
        let cube = square.mul(t, EXACT);
        out.corrections.push(self.correction(vec![
            ([t.clone(), u], 1),
            ([square, sparse_complex_from_encl(&v)], 2),
            ([cube, error], 3),
        ]));
        Some(())
    }

    // B(a, b), if a, b, or a + b is close to an integer, or is one. `p` is the working precision.
    // For `Method::Sum`, the factor pi / sin(pi b) isn't part of the quotient, but b is given.
    //
    // The formulas are B(a, b) = the product of these numbers. The integers are k, m, and n, and
    // the differences are x, y, and z.
    //
    // - `Method::Both`, if a and b are close to integers: Gamma(k + x) / Gamma(1 + x), Gamma(m + y)
    //   / Gamma(1 + y), Gamma(1 + x + y) / Gamma(k + m + x + y), and the number from
    //   `push_gamma_correction`.
    // - `Method::One`, if b is: Gamma(m + y) / Gamma(1 + y), 1 / a, Gamma(a + 1 + y) / Gamma(a + m
    //   + y), and the number from `push_digamma_correction` for a and y.
    // - `Method::Sum`, if a + b is: pi / sin(pi b), 1 / a, Gamma(1 + z) / Gamma(n + z),
    //   Gamma(a+1-z) / Gamma(a+1-n-z), and the reciprocal case of `push_digamma_correction` for a
    //   and the negative of z.
    //
    // More than one of them may apply. The first one is more accurate if x and y are about equally
    // small, and the others if one of the numbers is much closer to an integer than the others are.
    pub(crate) fn near_integer_quotient(
        &self,
        method: Method,
        p: u64,
        limits: Limits,
        state: &LnGammaState,
    ) -> Option<(Quotient, Option<(Point, Option<NearInteger>)>)> {
        let (mut a, mut b) = (self.a_point(), self.b_point());
        let mut near_a = self.near_integer(&a, limits.factors);
        let mut near_b = self.near_integer(&b, limits.factors);
        let k = |x: &Option<NearInteger>| x.as_ref().and_then(|x| x.k);
        let mut out = Quotient::new(limits.products);
        match method {
            Method::Both => {
                let near_a = near_a?;
                let near_b = near_b?;
                let (x, y) = (&near_a.zeta, &near_b.zeta);
                let sum = x.add(y, EXACT);
                if let (Some(k_a), Some(k_b)) = (near_a.k, near_b.k) {
                    out.mul_gamma_quotient(k_a, false, |j| self.shifted(x, j));
                    out.mul_gamma_quotient(k_b, false, |j| self.shifted(y, j));
                    out.mul_gamma_quotient(k_a + k_b, true, |j| self.shifted(&sum, j));
                    self.push_gamma_correction(&mut out, x, y, p);
                } else {
                    // If a is close to a large negative integer, let c = 1 - a - b. Then B(a, b) =
                    // B(c, b)sin(pi(a + b)) / sin(pi a), and the quotient of the sines is (-1)^m *
                    // sin(pi(x + y)) / sin(pi x). `Method::One` is used for B(c, b).
                    let ((x, a_is_negative), (y, k_b)) = if near_b.k.is_some() {
                        ((x, near_a.is_negative), (y, near_b.k))
                    } else {
                        ((y, near_b.is_negative), (x, near_a.k))
                    };
                    let k_b = k_b?;
                    if !a_is_negative {
                        return None;
                    }
                    out.is_negative = k_b.odd();
                    self.push_sin_quotient_correction(&mut out, x, y, p);
                    out.numerator.push(sum);
                    out.denominator.push(x.clone());
                    let c = self.complement(&self.sum_point());
                    self.push_one(&mut out, &c, k_b, y, p, state)?;
                }
            }
            Method::One => {
                // Now b is the number that is closer to an integer.
                let size = |x: &Option<NearInteger>| {
                    x.as_ref()
                        .filter(|x| x.k.is_some())
                        .map(|x| self.exponents(&x.zeta)[0].clone())
                };
                let must_swap = match (size(&near_a), size(&near_b)) {
                    (Some(e_a), Some(e_b)) => e_a < e_b,
                    (e_a, _) => e_a.is_some(),
                };
                if must_swap {
                    swap(&mut a, &mut b);
                    swap(&mut near_a, &mut near_b);
                }
                let k_b = k(&near_b)?;
                self.push_one(&mut out, &a, k_b, &near_b?.zeta, p, state)?;
            }
            Method::Sum => {
                let near_s = self.near_integer(&self.sum_point(), limits.factors)?;
                let n = near_s.k?;
                // sin(pi b) must not be 0, and a should not be close to a negative integer.
                if self.integer_sign(&b).is_some()
                    || self.integer_sign(&a).is_none()
                        && near_a.as_ref().is_some_and(|a| a.is_negative)
                {
                    swap(&mut a, &mut b);
                    swap(&mut near_a, &mut near_b);
                }
                let z = &near_s.zeta;
                let a_sparse = Self::sparse_point(&a);
                let difference = a_sparse.add(&z.neg(), EXACT);
                out.mul_gamma_quotient(n, true, |j| self.shifted(z, j));
                out.mul_gamma_quotient(1 - n, true, |j| self.shifted(&difference, j));
                out.denominator.push(a_sparse);
                self.push_digamma_correction(&mut out, &a, &z.neg(), true, p, state)?;
                return Some((out, Some((b, near_b))));
            }
        }
        Some((out, None))
    }

    // The parts of B(a, b), not yet rounded, from `near_integer_quotient`. A part isn't always
    // found.
    fn parts_near_integers(
        &self,
        method: Method,
        precs: [u64; 2],
        p: u64,
        limits: Limits,
        for_float: bool,
        state: &LnGammaState,
    ) -> Option<[Option<BigExponentFloat>; 2]> {
        let (mut out, sine) = self.near_integer_quotient(method, p, limits, state)?;
        let Some((b, near_b)) = sine else {
            return Some(self.quotient_parts(&out, precs));
        };
        let parts = self.mul_pi_over_sin(&out, &b, precs, p, for_float);
        let Some(NearInteger { k_is_odd, zeta, .. }) = near_b else {
            return parts;
        };
        if let Some([Some(_), Some(_)]) = parts {
            return parts;
        }
        // pi / sin(pi(m + y)) = (-1)^m / y * (pi y / sin(pi y))
        out.is_negative = k_is_odd;
        self.push_sin_correction(&mut out, &zeta, p);
        out.denominator.push(zeta);
        let mut found = parts.unwrap_or([None, None]);
        fill_parts(&mut found, self.quotient_parts(&out, precs));
        Some(found)
    }

    // The parts of `quotient`, not yet rounded
    fn quotient_parts(
        &self,
        quotient: &Quotient,
        precs: [u64; 2],
    ) -> [Option<BigExponentFloat>; 2] {
        let (numerator, denominator) = quotient.evaluate(self.d.as_ref());
        let part = |x: &SparseReal, prec| {
            if x.is_zero() {
                Some(BigExponentFloat::ZERO)
            } else {
                x.unrounded_quotient(&denominator, prec, EXACT)
            }
        };
        [part(&numerator.real, precs[0]), part(&numerator.imaginary, precs[1])]
    }

    // z, multiplied by d
    fn sparse_point(z: &Point) -> SparseComplex {
        SparseComplex {
            real: SparseReal::from_terms(z.re.clone(), None, EXACT),
            imaginary: SparseReal::from_terms(z.im.clone(), None, EXACT),
        }
    }

    // Multiplies `out` by B(a, m + y) as in `Method::One`.
    fn push_one(
        &self,
        out: &mut Quotient,
        a: &Point,
        m: i64,
        y: &SparseComplex,
        p: u64,
        state: &LnGammaState,
    ) -> Option<()> {
        let a_sparse = Self::sparse_point(a);
        let sum = a_sparse.add(y, EXACT);
        out.mul_gamma_quotient(m, false, |j| self.shifted(y, j));
        out.mul_gamma_quotient(m, true, |j| self.shifted(&sum, j));
        out.denominator.push(a_sparse);
        self.push_digamma_correction(out, a, y, false, p, state)
    }

    // The product of `quotient` and pi / sin(pi b), multiplied by e^(pi |Im(b)|), and an enclosure
    // of pi |Im(b)|
    pub(crate) fn pi_over_sin_factor(
        &self,
        quotient: &Quotient,
        b: &Point,
        p: u64,
    ) -> Option<(ComplexBracket, Bracket)> {
        let (numerator, denominator) = quotient.evaluate(self.d.as_ref());
        let denominator = encl_from_sparse(&denominator, p);
        let quotient = [&numerator.real, &numerator.imaginary]
            .map(|x| encl_div_signed(p, &encl_from_sparse(x, p), &denominator));
        let Scaled { scale, factor } = self.sin_pi(b, p)?;
        Some((
            complex_encl_div(p, &scale_encl(p, &quotient, &pi_encl(p)), factor)?,
            scale,
        ))
    }

    // The parts of the product of `quotient` and pi / sin(pi b), not yet rounded
    fn mul_pi_over_sin(
        &self,
        quotient: &Quotient,
        b: &Point,
        precs: [u64; 2],
        p: u64,
        for_float: bool,
    ) -> Option<[Option<BigExponentFloat>; 2]> {
        let (factor, scale) = self.pi_over_sin_factor(quotient, b, p)?;
        // The value of the scale doesn't matter if e^(-`scale`) is far out of the range of
        // `Float`s.
        let huge = huge_logarithm();
        let scale = if for_float && scale.0 >= huge {
            encl_exact(huge)
        } else {
            let prec = p + self.real_size(&b.im);
            encl_mul(prec, &abs_encl(&self.quotient(&b.im, prec)), &pi_encl(prec))
        };
        let y = scale_encl(p, &factor, &exp_encl(p, &encl_neg(&scale))?);
        Some([unrounded_part(&y[0], precs[0]), unrounded_part(&y[1], precs[1])])
    }

    // The parts of B(a, b) that are known to be 0. This includes some cases that would also be
    // found in the Ziv loop, but possibly only with a high working precision.
    //
    // - If a + b is a nonpositive integer, B(a, b) = 0.
    // - If b = conj(a), B(a, b) is real.
    // - If a + b = 1, B(a, b) = pi / sin(pi a). If the real part of a is an integer, the sine is
    //   imaginary, and if it is a half-integer, it is real.
    // - If b is a positive integer n, and the real part of a is (1 - n) / 2, conj(a) = 1 - a - b,
    //   so Gamma(a)Gamma(b)Gamma(1 - a - b) is real. sin(pi(a + b)) is real if n is even, and
    //   imaginary if n is odd.
    fn zero_parts(&self) -> [bool; 2] {
        let s = self.sum_point();
        if self.integer_sign(&s) == Some(false) {
            return [true; 2];
        }
        if self.a[0] == self.b[0] && self.a[1] == -&self.b[1] {
            return [false, true];
        }
        if self.exponent(&self.complement(&s).re).is_none() && self.exponent(&s.im).is_none() {
            let x = &self.a[0];
            let [is_integer, is_half_integer] =
                [x.clone(), x << 1u32].map(|x| self.exponent(&self.reduce(&[x]).2).is_none());
            return [is_integer, is_half_integer && !is_integer];
        }
        for ([x, _], [n, y]) in [(&self.a, &self.b), (&self.b, &self.a)] {
            if *y == 0u32 {
                let n_point = Point {
                    re: vec![n.clone()],
                    im: vec![],
                };
                let sum = [x << 1u32, n.clone(), -self.d()];
                if self.integer_sign(&n_point).is_some() && self.exponent(&sum).is_none() {
                    let is_odd = self.reduce(&n_point.re).1;
                    return [is_odd, !is_odd];
                }
            }
        }
        [false; 2]
    }

    // The parts of B(a, b), not yet rounded: rounding either part of the result to the
    // corresponding precision, with any rounding mode, gives the same value and `Ordering` as
    // rounding that part of the exact value. If `for_float` is true, this only holds for `Float`s,
    // whose exponents are bounded.
    fn unrounded(&self, precs: [u64; 2], for_float: bool) -> [BigExponentFloat; 2] {
        let zero_parts = self.zero_parts();
        if zero_parts == [true; 2] {
            return [BigExponentFloat::ZERO, BigExponentFloat::ZERO];
        }
        let state = LnGammaState::new(false);
        let mut found = zero_parts.map(|is_zero| is_zero.then_some(BigExponentFloat::ZERO));
        let mut w = max(precs[0], precs[1]) + 32;
        let mut level = 0;
        loop {
            let limits = self.limits(w, level);
            // At first, the special cases are considered before the general one, because they are
            // often exact. Later there may be many more factors, so that the order is reversed.
            for is_general in [level != 0, level == 0] {
                if is_general {
                    let product = self.conjugate_product(limits);
                    if let Some([x, y]) = self.enclosure(w, product.as_ref(), for_float, &state) {
                        fill_parts(
                            &mut found,
                            [unrounded_part(&x, precs[0]), unrounded_part(&y, precs[1])],
                        );
                    }
                } else {
                    for method in [Method::Both, Method::One, Method::Sum] {
                        if found.iter().all(Option::is_some) {
                            break;
                        }
                        if let Some(parts) =
                            self.parts_near_integers(method, precs, w, limits, for_float, &state)
                        {
                            fill_parts(&mut found, parts);
                        }
                    }
                }
                if found.iter().all(Option::is_some) {
                    return found.map(Option::unwrap);
                }
            }
            w <<= 1;
            level += 1;
        }
    }
}

pub(crate) const NAN_PARTS: [BigExponentFloat; 2] = [BigExponentFloat::NAN, BigExponentFloat::NAN];

pub(crate) const fn is_finite(z: &ComplexBigExponentFloat) -> bool {
    z.real.is_finite() && z.imaginary.is_finite()
}

// Whether z is 0 or a negative integer
pub(crate) fn is_pole(z: &ComplexBigExponentFloat) -> bool {
    z.imaginary == 0u32 && z.real <= 0u32 && z.real.is_integer()
}

// This is `is_pole` for `GaussianRational`s.
pub(crate) fn is_rational_pole(z: &GaussianRational) -> bool {
    let numerator = z.numerator_ref();
    numerator.imaginary == 0u32 && numerator.real <= 0u32 && *z.denominator_ref() == 1u32
}

// The parts of B(a, b), not yet rounded, if a and b are real
fn unrounded_real(arguments: &BetaArguments, prec: u64, for_float: bool) -> [BigExponentFloat; 2] {
    let (t, o) = arguments.beta(prec + 2, Floor, for_float);
    // No number with `prec` + 1 bits is strictly between t and the next number with `prec` + 2
    // bits.
    let real = if o == Equal { t } else { beside(t, true, prec) };
    [real, BigExponentFloat::ZERO]
}

// The parts of B(a, b), not yet rounded: rounding either part of the result to the corresponding
// precision, with any rounding mode, gives the same value and `Ordering` as rounding that part of
// the exact value. If `for_float` is true, this only holds for `Float`s, whose exponents are
// bounded. A part is 0 if and only if the exact part is.
//
// This is equivalent to `betaPart` from `AzComplexBigExpFloat/Beta.lean`, Azurite, except that it
// has no fuel, and that the parts aren't rounded.
pub(crate) fn unrounded_beta(
    a: ComplexBigExponentFloat,
    b: ComplexBigExponentFloat,
    precs: [u64; 2],
    for_float: bool,
) -> [BigExponentFloat; 2] {
    if !is_finite(&a) || !is_finite(&b) || is_pole(&a) || is_pole(&b) {
        NAN_PARTS
    } else if a.imaginary == 0u32 && b.imaginary == 0u32 {
        unrounded_real(
            &BetaArguments::from_floats(a.real, b.real),
            precs[0],
            for_float,
        )
    } else {
        ComplexBetaArguments::from_floats(a, b).unrounded(precs, for_float)
    }
}

// This is `unrounded_beta` for a `ComplexBigExponentFloat` and a `GaussianRational`.
//
// This is equivalent to `betaFloatGaussianRatPart` from
// `AzComplexBigExpFloat/BetaGaussianRat.lean`, Azurite, except that it has no fuel, and that the
// parts aren't rounded.
pub(crate) fn unrounded_beta_float_rational(
    a: ComplexBigExponentFloat,
    b: &GaussianRational,
    precs: [u64; 2],
    for_float: bool,
) -> [BigExponentFloat; 2] {
    let numerator = b.numerator_ref();
    if !is_finite(&a) || is_pole(&a) || is_rational_pole(b) {
        NAN_PARTS
    } else if a.imaginary == 0u32 && numerator.imaginary == 0u32 {
        unrounded_real(
            &BetaArguments::from_float_and_rational(a.real, &b.real()),
            precs[0],
            for_float,
        )
    } else {
        ComplexBetaArguments::from_float_and_rational(a, b).unrounded(precs, for_float)
    }
}

// This is `unrounded_beta` for `GaussianRational`s.
//
// This is equivalent to `betaGaussianRatPart` from `AzComplexBigExpFloat/BetaGaussianRat.lean`,
// Azurite, except that it has no fuel, and that the parts aren't rounded.
pub(crate) fn unrounded_beta_rational(
    a: &GaussianRational,
    b: &GaussianRational,
    precs: [u64; 2],
    for_float: bool,
) -> [BigExponentFloat; 2] {
    if is_rational_pole(a) || is_rational_pole(b) {
        return NAN_PARTS;
    }
    if a.numerator_ref().imaginary == 0u32 && b.numerator_ref().imaginary == 0u32 {
        return unrounded_real(
            &BetaArguments::from_rationals(&a.real(), &b.real()),
            precs[0],
            for_float,
        );
    }
    ComplexBetaArguments::from_rationals(a, b).unrounded(precs, for_float)
}
