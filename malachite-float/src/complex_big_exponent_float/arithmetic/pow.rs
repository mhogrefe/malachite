// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::arithmetic::mul_rational::shift_finite;
use crate::big_exponent_float::arithmetic::pow::{PowBase, PowExponent, pow_general_helper};
use crate::big_exponent_float::arithmetic::round_to_integer::finite_is_integer;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::pow_integer::*;
use crate::complex_big_exponent_float::arithmetic::sparse::*;
use crate::complex_big_exponent_float::exponential::ln::unrounded_ln_abs_of_parts;
use crate::complex_big_exponent_float::exponential::power_of_2_x_minus_1::PowerAndDifference;
use crate::complex_big_exponent_float::rounding::{beside, refine, working_prec};
use crate::complex_big_exponent_float::trigonometric::from_polar_form::cos_and_sin;
use alloc::borrow::Cow;
use alloc::vec;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{AddMul, Conjugate, MulIPow, Parity, PowerOf2, Sign};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, One, Two, Zero};
use malachite_base::num::comparison::traits::{EqAbs, PartialOrdAbs};
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::modular::traits::ModPowerOf2;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;

// If the real part of a logarithm of the result is greater than 2^40 in absolute value, the parts
// of the result are far out of the range of `Float`.
const LOG_LIMIT: u64 = 40;

// The largest exponent of an integer n such that z^n is computed by binary exponentiation.
const MAX_POW_BITS: u32 = 1024;

// (k, s, t), where a + bi = i^k (s + ti), s >= |t|, and the argument of a + bi is k pi/2 plus that
// of s + ti.
fn axis_rotation(
    a: &BigExponentFloat,
    b: &BigExponentFloat,
) -> (i32, BigExponentFloat, BigExponentFloat) {
    if a.ge_abs(b) {
        if *a > 0u32 {
            (0, a.clone(), b.clone())
        } else {
            (if *b < 0u32 { -2 } else { 2 }, -a, -b)
        }
    } else if *b > 0u32 {
        (1, b.clone(), -a)
    } else {
        (-1, -b, a.clone())
    }
}

// x mod 4, if x is an integer.
fn mod_4(x: &BigExponentFloat) -> Option<u64> {
    if *x == 0u32 {
        return Some(0);
    } else if !finite_is_integer(x) {
        return None;
    }
    // x may have an enormous exponent.
    Some(if lowest_bit(x) >= 2u32 {
        0
    } else {
        u64::exact_from(&Integer::exact_from(x).mod_power_of_2(2))
    })
}

// A number that rounds to `prec` bits, with any rounding mode, in the same way as s^u. s is
// positive, and both numbers are finite.
fn unrounded_positive_pow(
    s: &BigExponentFloat,
    u: &BigExponentFloat,
    prec: u64,
) -> BigExponentFloat {
    let (t, o) = pow_general_helper(
        &PowBase::BigExponentFloat(Cow::Borrowed(s)),
        &PowExponent::BigExponentFloat(Cow::Borrowed(u)),
        false,
        prec + 1,
        Down,
        true,
    );
    if o == Equal { t } else { beside(t, true, prec) }
}

// The principal square root of z, if it can be represented exactly. z is finite and nonzero.
fn exact_sqrt(z: &ComplexBigExponentFloat) -> Option<ComplexBigExponentFloat> {
    // The parts of the square root have at most as many bits as the longest part of z.
    let prec = max(z.real.get_prec(), z.imaginary.get_prec()).unwrap();
    let (z, o_re, o_im) = z.sqrt_prec_round_ref(prec, prec, Down, Down);
    (o_re == Equal && o_im == Equal).then_some(z)
}

// (r, n), where n is a nonzero integer and r^n = z^u, if u is an integer with a moderate exponent
// or if there is such an r with an odd n. Otherwise, u is not an integer, and no part of z^u can be
// represented exactly or as a quotient, unless z is on an axis. z is finite and nonzero, and u is
// finite.
fn exact_pow_base(
    z: &ComplexBigExponentFloat,
    u: &BigExponentFloat,
) -> Option<(ComplexBigExponentFloat, Integer)> {
    if *u == 0u32 || *z == ComplexBigExponentFloat::ONE {
        return Some((ComplexBigExponentFloat::ONE, Integer::ONE));
    } else if *u.get_exponent().unwrap() > MAX_POW_BITS {
        return None;
    }
    let low = lowest_bit(u);
    if low >= 0u32 {
        return Some((z.clone(), Integer::exact_from(u)));
    }
    let mut r = z.clone();
    let mut k = low.clone();
    while k < 0u32 {
        // This fails soon if k is large, because the root has fewer bits, or an exponent that is
        // half as large, and r is never 1.
        r = exact_sqrt(&r)?;
        k += Integer::ONE;
    }
    Some((r, Integer::exact_from(&shift_finite(u.clone(), &-low))))
}

// A real number, and an e such that its error is less than 2^e, or `None` if it is exact.
type Approximation = (BigExponentFloat, Option<Integer>);

// x * f + y * g, or x * f - y * g if `subtract` is true, where the relative errors of f and g are
// less than 2^(2 - `prec`).
fn linear_combination(
    x: &BigExponentFloat,
    f: &BigExponentFloat,
    y: &BigExponentFloat,
    g: &BigExponentFloat,
    subtract: bool,
    prec: u64,
) -> Approximation {
    let xf = x.mul_prec_ref_ref(f, prec).0;
    let yg = y.mul_prec_ref_ref(g, prec).0;
    // The error of each product is less than 2^(e + 3 - `prec`), and that of the sum, which is less
    // than 2^(e + 1), is less than 2^(e + 1 - `prec`).
    let error_exponent = max(xf.get_exponent(), yg.get_exponent())
        .map(|e| e + const { Integer::const_from_unsigned(5) } - Integer::from(prec));
    let value = if subtract {
        xf.sub_prec_val_ref(&yg, prec).0
    } else {
        xf.add_prec_val_ref(&yg, prec).0
    };
    (value, error_exponent)
}

// e^(a + bi), computed with a precision of w bits. If the relative errors of a and b are small, so
// are those of the parts. If also |a| < 1/4, the real part is given as 1 + (e^a cos(b) - 1), where
// the relative error of the second term is small. Returns `None` if a or b isn't known accurately
// enough.
fn sparse_exp(
    (a, a_error): &Approximation,
    (b, b_error): &Approximation,
    limits: SparseLimits,
    w: u64,
) -> Option<SparseComplex> {
    let is_accurate = |x: &BigExponentFloat, e: &Option<Integer>| {
        e.as_ref().is_none_or(|e| *x != 0u32 && *e < 0u32)
    };
    if !is_accurate(a, a_error) || !is_accurate(b, b_error) {
        return None;
    }
    let w_integer = Integer::from(w);
    let is_near_0 = a.get_exponent().is_none_or(|e| *e < -1i32);
    // The terms of the real part without the cosine, and an exponent of their error
    let (power, mut real, mut real_error) = if is_near_0 {
        let r = PowerAndDifference::from_difference(a.exp_x_minus_1_prec_ref(w).0, w);
        (
            r.power,
            vec![BigExponentFloat::ONE, r.difference],
            r.error_exponent,
        )
    } else {
        let power = a.exp_prec_ref(w).0;
        let error_exponent = power.get_exponent().unwrap() - &w_integer;
        (power.clone(), vec![power], Some(error_exponent))
    };
    let r_exponent = power.get_exponent().unwrap();
    // Changing a by less than 2^e, where e < 0, changes e^a by less than 2^(e + 1) e^a.
    let a_error = a_error.as_ref().map(|e| e + Integer::ONE);
    real_error = max(real_error, a_error.as_ref().map(|e| r_exponent + e));
    let imaginary = if *b == 0u32 {
        SparseReal::new(&BigExponentFloat::ZERO)
    } else {
        let [(cos, _), (mut sin, _)] = cos_and_sin(b, None, w);
        let r_sin = power.mul_prec_ref_ref(&sin, w).0;
        let sin_exponent = sin.get_exponent().unwrap().clone();
        if is_near_0 {
            // v = 1 - cos(b) = sin(b)^2 / (1 + cos(b)). See `real_part` in
            // `power_of_2_x_minus_1.rs`.
            let v = if cos > 0u32 {
                sin.square_prec_assign(w);
                sin.div_prec(cos.add_prec(BigExponentFloat::ONE, w).0, w).0
            } else {
                BigExponentFloat::ONE.sub_prec(cos, w).0
            };
            real.push(-v.mul_prec_val_ref(&power, w).0);
        } else {
            real[0].mul_prec_assign(cos, w);
        }
        // The relative error of the last term is less than 2^(4 - w).
        real_error = max(
            real_error,
            Some(
                real.last().unwrap().get_exponent().unwrap()
                    + const { Integer::const_from_unsigned(4) }
                    - &w_integer,
            ),
        );
        let r_sin_exponent = r_sin.get_exponent().unwrap();
        let mut imaginary_error =
            r_sin_exponent + const { Integer::const_from_unsigned(3) } - &w_integer;
        if let Some(e) = &a_error {
            imaginary_error = max(imaginary_error, r_sin_exponent + e);
        }
        if let Some(e) = b_error {
            // Changing b by less than 2^e changes cos(b) by less than 2^(e + 1) max(|sin(b)|, 2^e),
            // and sin(b) by less than 2^e.
            real_error = max(
                real_error,
                Some(max(&sin_exponent, e) + e + r_exponent + Integer::ONE),
            );
            imaginary_error = max(imaginary_error, r_exponent + e);
        }
        SparseReal::from_terms(vec![r_sin], Some(imaginary_error + Integer::TWO), limits)
    };
    Some(SparseComplex {
        // There are up to four errors.
        real: SparseReal::from_terms(real, real_error.map(|e| e + Integer::TWO), limits),
        imaginary,
    })
}

// A complex number, given as a numerator and a positive denominator. The denominator is `None` if
// it is 1.
struct SparseQuotient {
    numerator: SparseComplex,
    denominator: Option<SparseReal>,
}

impl SparseQuotient {
    // r^n, where r is finite and nonzero, and n is nonzero
    fn pow(r: &ComplexBigExponentFloat, n: &Integer, limits: SparseLimits) -> Self {
        let power = pow_by_squaring(&SparseComplex::new(r), n.unsigned_abs_ref(), |x, y| {
            x.mul(y, limits)
        });
        if *n > 0u32 {
            Self {
                numerator: power,
                denominator: None,
            }
        } else {
            Self {
                denominator: Some(power.abs_squared(limits)),
                numerator: power.conjugate(),
            }
        }
    }

    fn mul(self, other: Self, limits: SparseLimits) -> Self {
        Self {
            numerator: self.numerator.mul(&other.numerator, limits),
            denominator: match (self.denominator, other.denominator) {
                (Some(x), Some(y)) => Some(x.mul(&y, limits)),
                (x, None) => x,
                (None, y) => y,
            },
        }
    }

    // Numbers that round to the corresponding precisions in the same way as the parts, if they can
    // be found. The parts are irrational.
    fn unrounded(
        &self,
        (prec_re, prec_im): (u64, u64),
        limits: SparseLimits,
    ) -> (Option<BigExponentFloat>, Option<BigExponentFloat>) {
        let part = |x: &SparseReal, prec| match &self.denominator {
            None => x.unrounded(prec),
            Some(y) => x.unrounded_quotient(y, prec, limits),
        };
        (
            part(&self.numerator.real, prec_re),
            part(&self.numerator.imaginary, prec_im),
        )
    }
}

// The sum of the terms of degrees 0 to m of the binomial series for (1 + it / s)^(u + vi), and its
// error, or `None` if it converges too slowly to be useful with a working precision of w bits. s is
// positive, and t is nonzero.
//
// Let x = it / s, let z = u + vi, and let b = max(1, |z|) |x|. If n >= 2, the term of degree n is
// at most |z| |z - 1| |x|^2 b^(n - 2) / 2 in absolute value, since |z - j| / (j + 1) <= max(1, |z|)
// if j >= 0. So if b <= 1/2, the sum of the other terms is at most |z| |z - 1| |x|^2 b^(m - 1).
//
// The sum is 1 + zx (1 + (z - 1)x/2 (1 + (z - 2)x/3 (1 + ...))). The denominator is m! s^m, and
// then the terms of the numerator are exact, unless there are too many or they are too long.
fn sparse_binomial_series(
    u: &BigExponentFloat,
    v: &BigExponentFloat,
    s: &BigExponentFloat,
    t: &BigExponentFloat,
    limits: SparseLimits,
    w: u64,
) -> Option<SparseQuotient> {
    const MAX_TERMS: u64 = 40;
    // |x| < 2^`x_exponent`, |z| < 2^`z_exponent`, and b < 2^`b_exponent`
    let x_exponent = t.get_exponent().unwrap() - s.get_exponent().unwrap() + Integer::ONE;
    let z_exponent = max(u.get_exponent(), v.get_exponent()).unwrap() + Integer::ONE;
    let b_exponent = &x_exponent + max(&z_exponent, &Integer::ZERO);
    if b_exponent > -8i32 {
        return None;
    }
    let m = Integer::from(w) / -&b_exponent + const { Integer::const_from_unsigned(7) };
    if m > MAX_TERMS {
        return None;
    }
    let m = u64::exact_from(&m);
    // |z - 1| < 2^`z_minus_1_exponent`, if it isn't 0
    let z_minus_1_exponent = max(
        u.sub_prec_ref_val(BigExponentFloat::ONE, 10)
            .0
            .get_exponent(),
        v.get_exponent(),
    )
    .unwrap()
        + Integer::TWO;
    let mut numerator = SparseComplex::new(&ComplexBigExponentFloat::ONE);
    let mut denominator = SparseReal::new(&BigExponentFloat::ONE);
    let exact = SparseLimits {
        terms: usize::MAX,
        prec: None,
    };
    let minus_tv = SparseReal::new(&-(t * v));
    for n in (1..=m).rev() {
        // (z - (n - 1))it
        let factor = SparseComplex {
            real: minus_tv.clone(),
            imaginary: SparseReal::from_terms(
                vec![t * u, -(t * BigExponentFloat::from(n - 1))],
                None,
                exact,
            ),
        };
        denominator = denominator.mul(&SparseReal::new(&(s * BigExponentFloat::from(n))), limits);
        numerator = numerator.mul(&factor, limits);
        numerator.real = numerator.real.add(&denominator, limits);
    }
    let error_exponent =
        (z_exponent + z_minus_1_exponent + (x_exponent << 1u32) + denominator.exponent().unwrap())
            .add_mul(b_exponent, Integer::from(m - 1));
    numerator.real.add_error(error_exponent.clone());
    numerator.imaginary.add_error(error_exponent);
    Some(SparseQuotient {
        numerator,
        denominator: Some(denominator),
    })
}

// The parts of z^w = e^(w ln(z)), not yet rounded: rounding either part of the result to the
// corresponding precision, with any rounding mode, gives the same value and `Ordering` as rounding
// that part of the exact power. If a part of the power is 0, so is that of the result. z and w are
// finite, and z is nonzero. If `clamp` is true, parts that are far out of the range of `Float` may
// be replaced by others with the same signs that also are.
//
// Let z = a + bi and w = u + vi. A part of the power can be 0 or represented exactly only in these
// cases, which are treated separately:
// - w = 0 or z = 1.
// - z = i^k s for a positive real s, and ku is an integer. If also v = 0, the power is i^(ku) s^u.
//   If also s = 1, it is i^(ku) e^(-vk pi/2).
// - v = 0, and u is an integer or u = n / 2^j for an odd n, and z has an exact principal 2^j-th
//   root r. Then the power is z^u or r^n.
//
// Otherwise the parts are irrational. If v = 0 this can be proved using the minimal polynomial of
// z^u, and if z is positive or a unit, by the Gelfond-Schneider theorem. In the remaining cases it
// follows from Schanuel's conjecture. If the conjecture were false, this function might not return,
// but it would never return a wrong result. This has been formalized in Lean, as part of the
// Azurite project.
//
// The power is e^(w ln(z)), and that is usually accurate enough. But if a part of z or w is tiny, a
// part of the power may be extremely close to a number with few bits. Then it is written as an
// exact number, plus one that is known with a small relative error, in one of these ways:
// - z^w = z^u e^(iv ln(z)), if z^u can be represented exactly, possibly as a quotient. This is
//   useful if v is tiny.
// - z^w = Pe^A (1 + it / s)^w, if z = i^k (s + ti) for a tiny t / s. If (i^k s)^u can be
//   represented exactly, possibly as a quotient, P is this, and A = iv(ln(s) + ik pi/2). Otherwise,
//   if ku is an integer, P = i^(ku) and A = u ln(s) + iv(ln(s) + ik pi/2). Otherwise, P = 1 and A =
//   w(ln(s) + ik pi/2). The last factor is computed using its binomial series, with exact terms.
//   There may be cancellations between them: for example, if x is tiny, the real part of (1 +
//   xi)^(2 - xi) is 1 + x^4/6 + ....
pub(crate) fn unrounded_complex_pow(
    z: &ComplexBigExponentFloat,
    w: &ComplexBigExponentFloat,
    precs: (u64, u64),
    clamp: bool,
) -> ComplexBigExponentFloat {
    let (a, b) = (&z.real, &z.imaginary);
    let (u, v) = (&w.real, &w.imaginary);
    if *u == 0u32 && *v == 0u32 || *z == ComplexBigExponentFloat::ONE {
        return ComplexBigExponentFloat::ONE;
    }
    let (k, s, t) = axis_rotation(a, b);
    let k_float = BigExponentFloat::from(k);
    // If the clamped value is used, the result is out of range.
    let clamped = |(x, e): Approximation| {
        if clamp && x.get_exponent().is_some_and(|e| *e > LOG_LIMIT) {
            let limit = BigExponentFloat::power_of_2(LOG_LIMIT);
            (if x > 0u32 { limit } else { -limit }, None)
        } else {
            (x, e)
        }
    };
    let half_pi = |prec| BigExponentFloat::pi_prec(prec).0 >> 1u32;
    if t == 0u32
        && (*v == 0u32 || s == 1u32)
        && let Some(quarter_turns) = mod_4(&(u * &k_float))
    {
        let prec = if quarter_turns.even() {
            precs.0
        } else {
            precs.1
        };
        let abs = if *v == 0u32 {
            unrounded_positive_pow(&s, u, prec)
        } else {
            // e^(-vk pi/2)
            let minus_vk = -(v * k_float);
            let extra_prec = u64::exact_from(max(minus_vk.get_exponent().unwrap(), &Integer::ZERO));
            let approximate = |w| {
                let x = minus_vk
                    .mul_prec_ref_val(half_pi(w + extra_prec + 2), w + extra_prec + 2)
                    .0;
                clamped((x, None)).0.exp_prec(w).0
            };
            let w = working_prec(prec);
            // If v is tiny, the power is extremely close to 1.
            if *minus_vk.get_exponent().unwrap() < -Integer::from(prec + 3) {
                beside(BigExponentFloat::ONE, minus_vk > 0u32, prec)
            } else {
                refine(approximate(w), prec, w, approximate)
            }
        };
        return ComplexBigExponentFloat::from(abs).mul_i_pow(quarter_turns);
    }
    if *v == 0u32 {
        if a.eq_abs(b) && finite_is_integer(u) {
            return unrounded_pow(z, &Integer::exact_from(u), precs);
        } else if let Some((r, n)) = exact_pow_base(z, u) {
            return unrounded_pow(&r, &n, precs);
        }
    }
    // The logarithm of |z| is less than 2^`ln_exponent`, and its argument is less than 4.
    let ln_exponent = max(a.get_exponent(), b.get_exponent())
        .unwrap()
        .significant_bits()
        + 2;
    let w_exponent = max(u.get_exponent(), v.get_exponent()).unwrap();
    let extra_prec = if *w_exponent > 0u32 {
        u64::exact_from(w_exponent)
    } else {
        0
    } + ln_exponent
        + 6;
    let zero = BigExponentFloat::ZERO;
    let one = BigExponentFloat::ONE;
    // z^w, computed directly
    let direct = |limits, w: u64| {
        let prec = w + extra_prec;
        let ln = unrounded_ln_abs_of_parts(a, b, prec);
        let arg = b.atan2_prec_ref_ref(a, prec).0;
        let x = clamped(linear_combination(u, &ln, v, &arg, true, prec));
        let y = linear_combination(u, &arg, v, &ln, false, prec);
        Some(SparseQuotient {
            numerator: sparse_exp(&x, &y, limits, w)?,
            denominator: None,
        })
    };
    let is_too_large =
        |x: &Approximation| clamp && x.0.get_exponent().is_some_and(|e| *e > LOG_LIMIT);
    // z^u e^(iv ln(z)), if z^u = r^n
    let beside_exact_pow = |(r, n): &(ComplexBigExponentFloat, Integer), limits, w: u64| {
        let prec = w + extra_prec;
        let arg = b.atan2_prec_ref_ref(a, prec).0;
        let x = linear_combination(&zero, &one, v, &arg, true, prec);
        if is_too_large(&x) {
            return None;
        }
        let ln = unrounded_ln_abs_of_parts(a, b, prec);
        let y = linear_combination(&zero, &one, v, &ln, false, prec);
        let exp = SparseQuotient {
            numerator: sparse_exp(&x, &y, limits, w)?,
            denominator: None,
        };
        Some(SparseQuotient::pow(r, n, limits).mul(exp, limits))
    };
    // Pe^A (1 + it / s)^w, where P = r^n if this is given
    let near_axis = |base: &Option<(ComplexBigExponentFloat, Integer)>, limits, w: u64| {
        if t == 0u32 {
            return None;
        }
        let series = sparse_binomial_series(u, v, &s, &t, limits, w)?;
        let prec = w + extra_prec;
        let ln = s.ln_prec_ref(prec).0;
        let half_pi = half_pi(prec);
        let u = if base.is_some() { &zero } else { u };
        let quarter_turns = mod_4(&(u * &k_float));
        let angle = if quarter_turns.is_some() {
            zero.clone()
        } else {
            u * &k_float
        };
        let mut x = linear_combination(u, &ln, &(v * &k_float), &half_pi, true, prec);
        let y = linear_combination(&angle, &half_pi, v, &ln, false, prec);
        if base.is_none() {
            x = clamped(x);
        } else if is_too_large(&x) {
            return None;
        }
        let product = series.mul(
            SparseQuotient {
                numerator: sparse_exp(&x, &y, limits, w)?,
                denominator: None,
            },
            limits,
        );
        Some(match base {
            None => {
                let unit = ComplexBigExponentFloat::ONE.mul_i_pow(quarter_turns.unwrap_or(0));
                product.mul(
                    SparseQuotient {
                        numerator: SparseComplex::new(&unit),
                        denominator: None,
                    },
                    limits,
                )
            }
            Some((r, n)) => {
                let mut power = SparseQuotient::pow(r, n, limits);
                if k == -2 {
                    // r^n is a power of -s with the argument pi, not -pi.
                    power.numerator = power.numerator.conjugate();
                }
                power.mul(product, limits)
            }
        })
    };
    let mut w = working_prec(max(precs.0, precs.1));
    let mut real = None;
    let mut imaginary = None;
    let mut exact_bases = None;
    let mut terms = 4;
    loop {
        let limits = SparseLimits {
            terms,
            prec: Some(w),
        };
        let mut attempt = |power: Option<SparseQuotient>| {
            if let Some(power) = power {
                let (new_real, new_imaginary) = power.unrounded(precs, limits);
                real = real.take().or(new_real);
                imaginary = imaginary.take().or(new_imaginary);
            }
            real.is_some() && imaginary.is_some()
        };
        if attempt(direct(limits, w)) || {
            let (z_base, axis_base) = exact_bases.get_or_insert_with(|| {
                let axis_point =
                    ComplexBigExponentFloat::from(&s).mul_i_pow(u64::exact_from(k & 3));
                (
                    if *v == 0u32 {
                        None
                    } else {
                        exact_pow_base(z, u)
                    },
                    exact_pow_base(&axis_point, u),
                )
            });
            z_base
                .as_ref()
                .is_some_and(|base| attempt(beside_exact_pow(base, limits, w)))
                || attempt(near_axis(axis_base, limits, w))
        } {
            return ComplexBigExponentFloat {
                real: real.unwrap(),
                imaginary: imaginary.unwrap(),
            };
        }
        terms <<= 1;
        w <<= 1;
    }
}

// What matters about a real number when computing a special value: whether it is NaN, infinite,
// zero, or finite and nonzero, and its sign.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum Kind {
    NaN,
    Zero,
    Infinite { is_positive: bool },
    Finite { is_positive: bool },
}

impl Kind {
    // `o` is the result of comparing the number with 0.
    pub(crate) const fn new(o: Option<Ordering>, is_finite: bool) -> Self {
        let is_positive = match o {
            None => return Self::NaN,
            Some(Equal) => return Self::Zero,
            Some(o) => matches!(o, Greater),
        };
        if is_finite {
            Self::Finite { is_positive }
        } else {
            Self::Infinite { is_positive }
        }
    }

    pub(crate) const fn sign(self) -> i32 {
        match self {
            Self::NaN | Self::Zero => 0,
            Self::Infinite { is_positive } | Self::Finite { is_positive } => {
                if is_positive {
                    1
                } else {
                    -1
                }
            }
        }
    }

    // A product with a zero is zero, even if the other factor is infinite or NaN.
    const fn mul(self, other: Self) -> Self {
        let is_positive = self.sign() == other.sign();
        match (self, other) {
            (Self::Zero, _) | (_, Self::Zero) => Self::Zero,
            (Self::NaN, _) | (_, Self::NaN) => Self::NaN,
            (Self::Finite { .. }, Self::Finite { .. }) => Self::Finite { is_positive },
            _ => Self::Infinite { is_positive },
        }
    }

    const fn neg(self) -> Self {
        match self {
            Self::NaN | Self::Zero => self,
            Self::Infinite { is_positive } => Self::Infinite {
                is_positive: !is_positive,
            },
            Self::Finite { is_positive } => Self::Finite {
                is_positive: !is_positive,
            },
        }
    }

    // The sum, but if it's finite, it is not known whether it is zero, or what its sign is, and
    // `Zero` is returned.
    const fn add(self, other: Self) -> Self {
        match (self, other) {
            (Self::NaN, _) | (_, Self::NaN) => Self::NaN,
            (Self::Infinite { is_positive: x }, Self::Infinite { is_positive: y }) => {
                if x == y {
                    self
                } else {
                    Self::NaN
                }
            }
            (Self::Infinite { .. }, _) => self,
            (_, Self::Infinite { .. }) => other,
            _ => Self::Zero,
        }
    }
}

// How the absolute value r and the argument t of a special power determine it.
#[derive(Clone, Copy, Eq, PartialEq)]
pub(crate) enum SpecialPow {
    // A part is r times the sign of cos(t) or sin(t), or 0 if that is 0. r is 0, infinite, or NaN.
    Direction(Kind),
    // The parts don't depend on t, since it is infinite or NaN. The imaginary part is NaN, unless
    // both parts are 0.
    NoDirection(Kind),
}

// z^w = e^(ul - vt) (cos(ut + vl) + i sin(ut + vl)), where w = u + vi, l = ln|z|, and t is the
// argument of z. At least one of the numbers is infinite or NaN, and w isn't 0.
pub(crate) const fn special_pow(l: Kind, t: Kind, u: Kind, v: Kind) -> SpecialPow {
    let r = match u.mul(l).add(v.mul(t).neg()) {
        Kind::Infinite { is_positive: false } => Kind::Zero,
        r @ Kind::Infinite { .. } => r,
        _ => Kind::NaN,
    };
    if matches!(u.mul(t).add(v.mul(l)), Kind::Zero) {
        SpecialPow::Direction(r)
    } else {
        SpecialPow::NoDirection(r)
    }
}

// The kind of ln|z|, where `cmp_abs_with_1` compares |z| with 1 if z is finite and nonzero.
pub(crate) fn ln_abs_kind<F: FnOnce() -> Ordering>(a: Kind, b: Kind, cmp_abs_with_1: F) -> Kind {
    let is_infinite = |x| matches!(x, Kind::Infinite { .. });
    if is_infinite(a) || is_infinite(b) {
        Kind::Infinite { is_positive: true }
    } else if a == Kind::NaN || b == Kind::NaN {
        Kind::NaN
    } else if a == Kind::Zero && b == Kind::Zero {
        Kind::Infinite { is_positive: false }
    } else {
        Kind::new(Some(cmp_abs_with_1()), true)
    }
}

pub(crate) fn cmp_abs_with_1(z: &ComplexBigExponentFloat) -> Ordering {
    let one = BigExponentFloat::ONE;
    BigExponentFloat::dot_prec(
        &[z.real.clone(), z.imaginary.clone(), one.clone()],
        &[z.real.clone(), z.imaginary.clone(), -one],
        1,
    )
    .0
    .sign()
}

fn pow_helper(
    z: &ComplexBigExponentFloat,
    w: &ComplexBigExponentFloat,
    (prec_re, prec_im): (u64, u64),
    (rm_re, rm_im): (RoundingMode, RoundingMode),
) -> (ComplexBigExponentFloat, Ordering, Ordering) {
    assert_ne!(prec_re, 0);
    assert_ne!(prec_im, 0);
    let (a, b) = (&z.real, &z.imaginary);
    let (u, v) = (&w.real, &w.imaginary);
    if *u == 0u32 && *v == 0u32 || *z == ComplexBigExponentFloat::ONE {
        return (ComplexBigExponentFloat::ONE, Equal, Equal);
    }
    let z_is_finite = a.is_finite() && b.is_finite();
    let z_is_zero = *a == 0u32 && *b == 0u32;
    if z_is_finite && !z_is_zero && u.is_finite() && v.is_finite() {
        return unrounded_complex_pow(z, w, (prec_re, prec_im), false)
            .round_to_prec_round(prec_re, prec_im, rm_re, rm_im);
    }
    let kind = |x: &BigExponentFloat| Kind::new(x.partial_cmp(&0u32), x.is_finite());
    let (a_kind, b_kind) = (kind(a), kind(b));
    let l = ln_abs_kind(a_kind, b_kind, || cmp_abs_with_1(z));
    // A number with the argument of z
    let direction = if z_is_zero {
        ComplexBigExponentFloat::ONE
    } else if z_is_finite {
        z.clone()
    } else {
        direction_of_infinite(z)
    };
    // Whether the argument of z is -pi rather than pi, because b is finite and negative and a is
    // -Infinity
    let is_minus_pi = direction.imaginary == 0u32 && direction.real < 0u32 && *b < 0u32;
    let t = if a.is_nan() || b.is_nan() {
        Kind::NaN
    } else if direction.imaginary != 0u32 {
        kind(&direction.imaginary)
    } else if direction.real > 0u32 {
        Kind::Zero
    } else {
        Kind::Finite {
            is_positive: !is_minus_pi,
        }
    };
    let nan = || BigExponentFloat::NAN;
    let (real, imaginary) = match special_pow(l, t, kind(u), kind(v)) {
        // The sign of a zero z is unknown.
        _ if z_is_zero && *u < 0u32 => (nan(), nan()),
        SpecialPow::NoDirection(Kind::Zero) => (BigExponentFloat::ZERO, BigExponentFloat::ZERO),
        SpecialPow::NoDirection(Kind::Infinite { .. }) => (BigExponentFloat::INFINITY, nan()),
        SpecialPow::NoDirection(_) => (nan(), nan()),
        SpecialPow::Direction(r) => {
            let w = direction_exponent(w, z_is_finite && !z_is_zero);
            let signs = if is_minus_pi {
                unrounded_complex_pow(&direction, &w.conjugate(), (1, 1), true).conjugate()
            } else {
                unrounded_complex_pow(&direction, &w, (1, 1), true)
            };
            let part = |x: BigExponentFloat| match (x.sign(), r) {
                (Equal, _) | (_, Kind::Zero) => BigExponentFloat::ZERO,
                (Greater, Kind::Infinite { .. }) => BigExponentFloat::INFINITY,
                (_, Kind::Infinite { .. }) => BigExponentFloat::NEGATIVE_INFINITY,
                _ => BigExponentFloat::NAN,
            };
            (part(signs.real), part(signs.imaginary))
        }
    };
    (ComplexBigExponentFloat { real, imaginary }, Equal, Equal)
}

// If the argument ut + vl of a special power is finite, any infinite or NaN factor in it is
// multiplied by 0. This is w with those parts replaced by 0. `ln_is_finite` is whether l is.
pub(crate) fn direction_exponent(
    w: &ComplexBigExponentFloat,
    ln_is_finite: bool,
) -> ComplexBigExponentFloat {
    let part = |x: &BigExponentFloat, keep: bool| {
        if keep && x.is_finite() {
            x.clone()
        } else {
            BigExponentFloat::ZERO
        }
    };
    ComplexBigExponentFloat {
        real: part(&w.real, true),
        imaginary: part(&w.imaginary, ln_is_finite),
    }
}

impl ComplexBigExponentFloat {
    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Both numbers are taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// Let $y=u+vi$, let $l=\ln|x|$, and let $t$ be the argument of $x$, in $[-\pi,\pi]$. Then
    /// $x^y$ is $e^{ul-vt}(\cos(ut+vl)+i\sin(ut+vl))$, the principal value of the power. Its branch
    /// cut, as a function of $x$, is the negative real axis. Each part is rounded only once, even
    /// if the parts of $x$ and $y$ have very different sizes.
    ///
    /// The special cases follow from this formula. The special cases of $t$ are those of
    /// [`ComplexBigExponentFloat::arg_prec_round`]; $l$ is $\infty$ if a part of $x$ is infinite,
    /// even if the other is NaN, and $-\infty$ if $x$ is zero; and a product with a zero factor is
    /// 0, even if the other factor is infinite or NaN:
    /// - $f(x,0)=1$ for any $x$, and $f(1,y)=1$ for any $y$, even if a part is NaN
    /// - If $ul-vt=-\infty$, $f(x,y)=0$
    /// - If $ul-vt=\infty$ and $ut+vl$ is finite, the parts are infinities with the signs of
    ///   $\cos(ut+vl)$ and $\sin(ut+vl)$, but a part is zero if its cosine or sine is
    /// - If $ul-vt=\infty$ and $ut+vl$ is infinite or NaN, $f(x,y)=\infty+\text{NaN}i$
    /// - In all other cases where $l$ or a part of $y$ is infinite or NaN, the parts are NaN, but
    ///   if $ut+vl$ is finite, a part is zero if its cosine or sine is
    /// - $f(0,y)=\text{NaN}+\text{NaN}i$ if $u<0$, since the sign of the zero is unknown
    ///
    /// If $x$ and $y$ are real, the real part of the result is usually that of
    /// [`BigExponentFloat::pow_prec_round`](crate::BigExponentFloat::pow_prec_round). But
    /// $(-2)^\infty$ is $\infty+\text{NaN}i$, since its direction is unknown, while the function
    /// for real numbers treats the exponent as an even integer.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_prec_round(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec_round(
        self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(&self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The first number is taken by value and the
    /// second by reference. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded power are less than, equal to, or greater than those of the
    /// exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// Let $y=u+vi$, let $l=\ln|x|$, and let $t$ be the argument of $x$, in $[-\pi,\pi]$. Then
    /// $x^y$ is $e^{ul-vt}(\cos(ut+vl)+i\sin(ut+vl))$, the principal value of the power. Its branch
    /// cut, as a function of $x$, is the negative real axis. Each part is rounded only once, even
    /// if the parts of $x$ and $y$ have very different sizes.
    ///
    /// The special cases follow from this formula. The special cases of $t$ are those of
    /// [`ComplexBigExponentFloat::arg_prec_round`]; $l$ is $\infty$ if a part of $x$ is infinite,
    /// even if the other is NaN, and $-\infty$ if $x$ is zero; and a product with a zero factor is
    /// 0, even if the other factor is infinite or NaN:
    /// - $f(x,0)=1$ for any $x$, and $f(1,y)=1$ for any $y$, even if a part is NaN
    /// - If $ul-vt=-\infty$, $f(x,y)=0$
    /// - If $ul-vt=\infty$ and $ut+vl$ is finite, the parts are infinities with the signs of
    ///   $\cos(ut+vl)$ and $\sin(ut+vl)$, but a part is zero if its cosine or sine is
    /// - If $ul-vt=\infty$ and $ut+vl$ is infinite or NaN, $f(x,y)=\infty+\text{NaN}i$
    /// - In all other cases where $l$ or a part of $y$ is infinite or NaN, the parts are NaN, but
    ///   if $ut+vl$ is finite, a part is zero if its cosine or sine is
    /// - $f(0,y)=\text{NaN}+\text{NaN}i$ if $u<0$, since the sign of the zero is unknown
    ///
    /// If $x$ and $y$ are real, the real part of the result is usually that of
    /// [`BigExponentFloat::pow_prec_round`](crate::BigExponentFloat::pow_prec_round). But
    /// $(-2)^\infty$ is $\infty+\text{NaN}i$, since its direction is unknown, while the function
    /// for real numbers treats the exponent as an even integer.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_prec_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_prec_round_val_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_val_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_prec_round_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(&self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. The first number is taken by reference and
    /// the second by value. Two [`Ordering`]s are also returned, indicating whether the real and
    /// imaginary parts of the rounded power are less than, equal to, or greater than those of the
    /// exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// Let $y=u+vi$, let $l=\ln|x|$, and let $t$ be the argument of $x$, in $[-\pi,\pi]$. Then
    /// $x^y$ is $e^{ul-vt}(\cos(ut+vl)+i\sin(ut+vl))$, the principal value of the power. Its branch
    /// cut, as a function of $x$, is the negative real axis. Each part is rounded only once, even
    /// if the parts of $x$ and $y$ have very different sizes.
    ///
    /// The special cases follow from this formula. The special cases of $t$ are those of
    /// [`ComplexBigExponentFloat::arg_prec_round`]; $l$ is $\infty$ if a part of $x$ is infinite,
    /// even if the other is NaN, and $-\infty$ if $x$ is zero; and a product with a zero factor is
    /// 0, even if the other factor is infinite or NaN:
    /// - $f(x,0)=1$ for any $x$, and $f(1,y)=1$ for any $y$, even if a part is NaN
    /// - If $ul-vt=-\infty$, $f(x,y)=0$
    /// - If $ul-vt=\infty$ and $ut+vl$ is finite, the parts are infinities with the signs of
    ///   $\cos(ut+vl)$ and $\sin(ut+vl)$, but a part is zero if its cosine or sine is
    /// - If $ul-vt=\infty$ and $ut+vl$ is infinite or NaN, $f(x,y)=\infty+\text{NaN}i$
    /// - In all other cases where $l$ or a part of $y$ is infinite or NaN, the parts are NaN, but
    ///   if $ut+vl$ is finite, a part is zero if its cosine or sine is
    /// - $f(0,y)=\text{NaN}+\text{NaN}i$ if $u<0$, since the sign of the zero is unknown
    ///
    /// If $x$ and $y$ are real, the real part of the result is usually that of
    /// [`BigExponentFloat::pow_prec_round`](crate::BigExponentFloat::pow_prec_round). But
    /// $(-2)^\infty$ is $\infty+\text{NaN}i$, since its direction is unknown, while the function
    /// for real numbers treats the exponent as an even integer.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_prec_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_ref_val(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_ref_val(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec_round_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and the
    /// imaginary part to `prec_im` bits with `rm_im`. Both numbers are taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,y,p_r,p_i,m_r,m_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// Let $y=u+vi$, let $l=\ln|x|$, and let $t$ be the argument of $x$, in $[-\pi,\pi]$. Then
    /// $x^y$ is $e^{ul-vt}(\cos(ut+vl)+i\sin(ut+vl))$, the principal value of the power. Its branch
    /// cut, as a function of $x$, is the negative real axis. Each part is rounded only once, even
    /// if the parts of $x$ and $y$ have very different sizes.
    ///
    /// The special cases follow from this formula. The special cases of $t$ are those of
    /// [`ComplexBigExponentFloat::arg_prec_round`]; $l$ is $\infty$ if a part of $x$ is infinite,
    /// even if the other is NaN, and $-\infty$ if $x$ is zero; and a product with a zero factor is
    /// 0, even if the other factor is infinite or NaN:
    /// - $f(x,0)=1$ for any $x$, and $f(1,y)=1$ for any $y$, even if a part is NaN
    /// - If $ul-vt=-\infty$, $f(x,y)=0$
    /// - If $ul-vt=\infty$ and $ut+vl$ is finite, the parts are infinities with the signs of
    ///   $\cos(ut+vl)$ and $\sin(ut+vl)$, but a part is zero if its cosine or sine is
    /// - If $ul-vt=\infty$ and $ut+vl$ is infinite or NaN, $f(x,y)=\infty+\text{NaN}i$
    /// - In all other cases where $l$ or a part of $y$ is infinite or NaN, the parts are NaN, but
    ///   if $ut+vl$ is finite, a part is zero if its cosine or sine is
    /// - $f(0,y)=\text{NaN}+\text{NaN}i$ if $u<0$, since the sign of the zero is unknown
    ///
    /// If $x$ and $y$ are real, the real part of the result is usually that of
    /// [`BigExponentFloat::pow_prec_round`](crate::BigExponentFloat::pow_prec_round). But
    /// $(-2)^\infty$ is $\infty+\text{NaN}i$, since its direction is unknown, while the function
    /// for real numbers treats the exponent as an even integer.
    ///
    /// The result never overflows or underflows, but the exponent of its parts may be very large.
    ///
    /// Warning: if a part of $y\ln x$ has an exponent $e > 0$, it is reduced modulo $\ln 2$ or
    /// $\pi/2$, which takes about $e$ bits of $\ln 2$ or $\pi$. The time and memory needed
    /// therefore grow with the exponent, without any limit.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_prec_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_ref_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_round_ref_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_prec_round_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(self, other, (prec_re, prec_im), (rm_re, rm_im))
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`] in
    /// place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. The second number is taken by value. Two
    /// [`Ordering`]s are returned, indicating whether the real and imaginary parts of the rounded
    /// power are less than, equal to, or greater than those of the exact power. Whenever a part of
    /// the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_round_assign(y.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_round_assign(y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec_round_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_helper(self, &other, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`] in
    /// place, rounding each part of the result: the real part to `prec_re` bits with `rm_re`, and
    /// the imaginary part to `prec_im` bits with `rm_im`. The second number is taken by reference.
    /// Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r+1}$.
    /// - If $\Re(x^y)$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$, $p_i$, and $m_i$ in place of
    ///   $\Re(x^y)$, $p_r$, and $m_r$.
    ///
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexBigExponentFloat::pow_prec_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_round_assign_ref(&y, 5, 20, Floor, Ceiling);
    /// assert_eq!(x.to_string(), "-0.938-9.3064728i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_round_assign_ref(&y, 20, 5, Nearest, Nearest);
    /// assert_eq!(x.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_prec_round_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_helper(self, other, (prec_re, prec_im), (rm_re, rm_im));
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. Both numbers are taken by value.
    /// Two [`Ordering`]s are also returned, indicating whether the real and imaginary parts of the
    /// rounded power are less than, equal to, or greater than those of the exact power. Whenever a
    /// part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_prec(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec(y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec(self, other: Self, prec_re: u64, prec_im: u64) -> (Self, Ordering, Ordering) {
        pow_helper(&self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The first number is taken by value
    /// and the second by reference. Two [`Ordering`]s are also returned, indicating whether the
    /// real and imaginary parts of the rounded power are less than, equal to, or greater than those
    /// of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.clone().pow_prec_val_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_val_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_prec_val_ref(
        self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(&self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. The first number is taken by
    /// reference and the second by value. Two [`Ordering`]s are also returned, indicating whether
    /// the real and imaginary parts of the rounded power are less than, equal to, or greater than
    /// those of the exact power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_prec_ref_val(y.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_ref_val(y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec_ref_val(
        &self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`],
    /// rounding the real part of the result to the nearest value with `prec_re` bits, and the
    /// imaginary part to the nearest value with `prec_im` bits. Both numbers are taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the real and imaginary
    /// parts of the rounded power are less than, equal to, or greater than those of the exact
    /// power. Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,y,p_r,p_i) = x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let (z, o_re, o_im) = x.pow_prec_ref_ref(&y, 5, 20);
    /// assert_eq!(z.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = x.pow_prec_ref_ref(&y, 20, 5);
    /// assert_eq!(z.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_prec_ref_ref(
        &self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        pow_helper(self, other, (prec_re, prec_im), (Nearest, Nearest))
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`] in
    /// place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. The second number is taken by
    /// value. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts of
    /// the rounded power are less than, equal to, or greater than those of the exact power.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_assign(y.clone(), 5, 20);
    /// assert_eq!(x.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_assign(y, 20, 5);
    /// assert_eq!(x.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pow_prec_assign(
        &mut self,
        other: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_helper(self, &other, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }

    /// Raises a [`ComplexBigExponentFloat`] to the power of another [`ComplexBigExponentFloat`] in
    /// place, rounding the real part of the result to the nearest value with `prec_re` bits, and
    /// the imaginary part to the nearest value with `prec_im` bits. The second number is taken by
    /// reference. Two [`Ordering`]s are returned, indicating whether the real and imaginary parts
    /// of the rounded power are less than, equal to, or greater than those of the exact power.
    /// Whenever a part of the result is NaN, its [`Ordering`] is `Equal`.
    ///
    /// If a part of the power is equidistant from two values with the specified precision, the one
    /// with fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of
    /// the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets x^y+\varepsilon_r+\varepsilon_i i.
    /// $$
    /// - If $\Re(x^y)$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be
    ///   0.
    /// - If $\Re(x^y)$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |\Re(x^y)|\rfloor-p_r}$.
    /// - The same holds for $\varepsilon_i$, with $\Im(x^y)$ and $p_i$ in place of $\Re(x^y)$ and
    ///   $p_r$.
    ///
    /// See [`ComplexBigExponentFloat::pow_prec_round`] for the special cases.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::pow_prec_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, e) = O(n^{3/2} \log n \log\log n + (n+e) (\log (n+e))^2 \log\log (n+e))$
    ///
    /// $M(n, e) = O((n+e) \log (n+e))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is the maximum of `prec_re`, `prec_im`, and
    /// the numbers of significant bits of the parts of `self` and `other`, and $e$ is the maximum
    /// of the exponents of the parts of $y\ln x$ (0 if they are negative).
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
    /// let y = ComplexBigExponentFloat::from_str("1.5+0.5i").unwrap();
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_assign_ref(&y, 5, 20);
    /// assert_eq!(x.to_string(), "-0.906-9.3064728i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = x.pow_prec_assign_ref(&y, 20, 5);
    /// assert_eq!(x.to_string(), "-0.9209881-9.50i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn pow_prec_assign_ref(
        &mut self,
        other: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Ordering, Ordering) {
        let (z, o_re, o_im) = pow_helper(self, other, (prec_re, prec_im), (Nearest, Nearest));
        *self = z;
        (o_re, o_im)
    }
}
