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
    encl_mul, encl_mul_signed, encl_neg, encl_round, encl_sub, encl_widen, exp_encl, floor_bracket,
    lesser, next_term_prec, one_minus_exp_neg_encl, pi_encl,
};
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::gamma::{
    LnGammaState, gamma_int_bound, ln_gamma_shift_threshold, ln_gamma_terms, ln_of_encl,
};
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use crate::complex_big_exponent_float::arithmetic::sparse::{
    EXACT, SparseComplex, SparseLimits, SparseReal,
};
use crate::complex_big_exponent_float::bracket::{
    ComplexBracket, complex_encl_abs_squared, complex_encl_conjugate, complex_encl_div,
    complex_encl_mul, unrounded_from_bracket,
};
use crate::complex_big_exponent_float::rounding::nudged;
use alloc::vec;
use core::cmp::Ordering::*;
use core::cmp::max;
use malachite_base::fail_on_untested_path;
use malachite_base::num::arithmetic::traits::{Abs, NegAssign, Parity, PowerOf2, Square};
use malachite_base::num::basic::traits::{Infinity, One, OneHalf, Two, Zero};
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::{ExactFrom, IsInteger, RoundingFrom, SaturatingFrom};
use malachite_base::num::exponential::traits::CeilingLogBase2;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::number_theory::traits::Factorial;
use malachite_base::rounding_modes::RoundingMode::*;
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;

// The gamma function of a complex number z = a + bi with b > 0 is computed with enclosures of the
// real and imaginary parts, following Azurite's `AzComplexBigExpFloat/Gamma.lean` and the files
// that it is based on, where the bounds are proven:
//
// - If a >= 1/2, Gamma(z) = e^S * sqrt(2 pi) / P, where P = z(z + 1)...(z + n - 1), y = z + n, and
//   S = (y - 1/2) ln y - y + mu(y). mu(y) is enclosed by Stirling's series.
// - If a < 1/2, Gamma(z) = pi * conj(P) / (sin(pi z) * conj(e^S) * sqrt(2 pi)), where e^S and P
//   belong to 1 - conj(z).
//
// All the errors are small relative to the parts themselves and not only to the absolute value, so
// b may be extremely small. A few cases where a part is extremely close to a number with few bits
// are treated separately.
//
// The reciprocal and the logarithm of the gamma function and the digamma function are computed from
// the same quantities, in `reciprocal_gamma_parts.rs`, `ln_gamma_parts.rs`, and `digamma_parts.rs`.

// (x + i)(x + i + 1)...(x + j - 1), where i < j. The factors are multiplied in a balanced way,
// because every complex multiplication may double the relative widths of the enclosures.
pub(crate) fn rising_product(prec: u64, [a, b]: &ComplexBracket, i: u64, j: u64) -> ComplexBracket {
    if j - i == 1 {
        return [encl_add(prec, a, &encl_exact(BigExponentFloat::from(i))), b.clone()];
    }
    let mid = i.midpoint(j);
    let x = [a.clone(), b.clone()];
    complex_encl_mul(
        prec,
        &rising_product(prec, &x, i, mid),
        &rising_product(prec, &x, mid, j),
    )
}

// An upper bound for U = 2|y| / (|y| + x), where y = x + bi and x may be negative. This is the
// square of the secant of half the argument of y.
pub(crate) fn secant_squared_bound(
    y: &ComplexBracket,
    y_abs_squared: &Bracket,
) -> BigExponentFloat {
    // U is an increasing function of |y|.
    let abs = y_abs_squared.1.sqrt_prec_round_ref(BOUND_PREC, Ceiling).0;
    (&abs << 1u32)
        .div_prec_round(
            abs.add_prec_round_ref_ref(&y[0].0, BOUND_PREC, Floor).0,
            BOUND_PREC,
            Ceiling,
        )
        .0
}

// An upper bound for the sum of the absolute values of the parts of an enclosed number
pub(crate) fn complex_abs_bound(x: &ComplexBracket) -> BigExponentFloat {
    let mut abs = BigExponentFloat::ZERO;
    for (lo, hi) in x {
        let end = if hi.ge_abs(lo) { hi } else { lo };
        abs.add_prec_round_assign(end.abs(), BOUND_PREC, Ceiling);
    }
    abs
}

// mu(y) = ln Gamma(y) - (y - 1/2) ln y + y - ln(2 pi) / 2, where y = x + bi, b is nonnegative and
// positive unless x is, and `abs_squared` encloses |y|^2, by Stirling's series a_1 / y - a_2 / y^3
// + a_3 / y^5 - ..., using fewer than `m` terms.
//
// Let U = 2|y| / (|y| + x). If the series is ended before the kth term, the absolute value of the
// remainder is at most U^k * a_k / |y|^(2k - 1), and that of its imaginary part is at most b * U^(k
// + 1) * (2k - 1) * a_k / x^(2k) if x is positive. So the enclosure is valid for any number of
// terms.
//
// This is equivalent to `cgamMu` from `AzComplexBigExpFloat/GammaBracket.lean`, Azurite.
pub(crate) fn stirling_mu_encl(
    prec: u64,
    w: u64,
    m: u64,
    y: &ComplexBracket,
    y_abs_squared: &Bracket,
    state: &LnGammaState,
) -> ComplexBracket {
    let mul_up = |x: &BigExponentFloat, y: &BigExponentFloat| {
        x.mul_prec_round_ref_ref(y, BOUND_PREC, Ceiling).0
    };
    let [x, b] = y;
    let u = secant_squared_bound(y, y_abs_squared);
    // An upper bound for 1 / x^2, or infinity if x isn't positive
    let x_inverse_square = if x.0 > 0u32 {
        x.0.square_prec_round_ref(BOUND_PREC, Floor)
            .0
            .reciprocal_prec_round(BOUND_PREC, Ceiling)
            .0
    } else {
        BigExponentFloat::INFINITY
    };
    let tolerance = power_of_2_integer(-Integer::from(w + 16));
    // 1 / y^(2k - 1)
    let mut p = complex_encl_conjugate(y.clone()).map(|z| encl_div_signed(prec, &z, y_abs_squared));
    let inverse_square = complex_encl_mul(prec, &p, &p);
    let mut u_power = u.clone();
    let mut x_power = x_inverse_square.clone();
    let mut sum = [const { (BigExponentFloat::ZERO, BigExponentFloat::ZERO) }; 2];
    let mut term_prec = prec;
    let mut k = 1;
    loop {
        let a = state.stirling_coefficient(k, term_prec);
        let term = p.each_ref().map(|p| encl_mul_signed(term_prec, p, &a));
        let remainder = mul_up(&u_power, &complex_abs_bound(&term));
        if k >= m || remainder <= tolerance {
            let imaginary_remainder =
                [&u_power, &u, &x_power, &BigExponentFloat::from((k << 1) - 1)]
                    .into_iter()
                    .fold(mul_up(&b.1, &a.1), |r, x| mul_up(&r, x));
            let [re, im] = &sum;
            return [
                encl_widen(prec, re, &remainder),
                encl_widen(prec, im, &lesser(remainder, imaginary_remainder)),
            ];
        }
        for (s, t) in sum.iter_mut().zip(&term) {
            *s = if k.odd() {
                encl_add(prec, s, t)
            } else {
                encl_sub(prec, s, t)
            };
        }
        term_prec = next_term_prec(prec, &remainder);
        let factor = inverse_square.each_ref().map(|x| encl_round(term_prec, x));
        p = complex_encl_mul(term_prec, &p, &factor);
        u_power = mul_up(&u_power, &u);
        x_power = mul_up(&x_power, &x_inverse_square);
        k += 1;
    }
}

// A lower bound for the absolute value of the logarithm of a number that is so large, or so close
// to 0, that no `Float` is close to it, even after a multiplication by any other factor that occurs
// here
pub(crate) fn huge_logarithm() -> BigExponentFloat {
    BigExponentFloat::power_of_2(40i64)
}

// y = x + bi + n and n, where x is at least about 1/2, b > 0, and n is so large that Stirling's
// series for y, and its derivative, converge fast. The result is `None` if the enclosures are too
// wide.
pub(crate) fn shifted_argument(
    prec: u64,
    threshold: u64,
    [x, b]: &ComplexBracket,
) -> Option<(ComplexBracket, u64)> {
    if x.0 <= 0u32 || b.0 < 0u32 {
        // Both numbers are positive, and their enclosures have small relative widths.
        fail_on_untested_path("shifted_argument, enclosure not positive");
        return None;
    }
    // The series converge fast if |x + bi| is large and the argument isn't close to pi / 2, or if b
    // is even larger.
    let shift = if x.0 >= threshold || b.0 >= threshold << 1 {
        0
    } else {
        threshold - u64::rounding_from(&x.0, Floor).0
    };
    let y = if shift == 0 {
        x.clone()
    } else {
        encl_add(prec, x, &encl_exact(BigExponentFloat::from(shift)))
    };
    Some(([y, b.clone()], shift))
}

// The number of terms of Stirling's series for y, given an enclosure of |y|^2
pub(crate) fn stirling_terms(w: u64, threshold: u64, y_abs_squared: &Bracket) -> u64 {
    // y is at least about 2^(e - 1).
    let e = u64::saturating_from(&(y_abs_squared.0.get_exponent().unwrap() >> 1u32));
    ln_gamma_terms(w, max(threshold.significant_bits(), e))
}

// S for x + bi, where x is at least about 1/2 and b > 0, and the number n of factors of P. The
// result is `None` if the enclosures are too wide.
//
// This is equivalent to `cgamCore` from `AzComplexBigExpFloat/GammaBracket.lean`, Azurite, except
// that the threshold need not be a power of 2, and that the constant sqrt(2 pi), the exponential,
// and the product are left to the caller.
pub(crate) fn stirling_encl(
    prec: u64,
    w: u64,
    threshold: u64,
    x: &ComplexBracket,
    state: &LnGammaState,
) -> Option<(ComplexBracket, u64)> {
    let (y, shift) = shifted_argument(prec, threshold, x)?;
    let norm = complex_encl_abs_squared(prec, &y);
    let (ln_lo, ln_hi) = ln_of_encl(&norm, prec);
    let ln = (ln_lo >> 1u32, ln_hi >> 1u32);
    let arg = atan_encl(prec, &encl_div(prec, &y[1], &y[0]));
    let terms = stirling_terms(w, threshold, &norm);
    let mu = stirling_mu_encl(prec, w, terms, &y, &norm, state);
    let h = encl_sub(prec, &y[0], &encl_exact(BigExponentFloat::ONE_HALF));
    // (x - 1/2) ln|y| - b * arg(y) - x
    let re = encl_sub(
        prec,
        &encl_sub(
            prec,
            &encl_mul_signed(prec, &h, &ln),
            &encl_mul(prec, &y[1], &arg),
        ),
        &y[0],
    );
    // (x - 1/2) arg(y) + b(ln|y| - 1)
    let im = encl_add(
        prec,
        &encl_mul_signed(prec, &h, &arg),
        &encl_mul_signed(
            prec,
            &y[1],
            &encl_sub(prec, &ln, &encl_exact(BigExponentFloat::ONE)),
        ),
    );
    Some((
        [encl_add(prec, &re, &mu[0]), encl_add(prec, &im, &mu[1])],
        shift,
    ))
}

// What the reflection formula needs: an integer k nearest to a. The number k * d is given, where d
// is the denominator.
pub(crate) struct Reflection {
    pub(crate) kd: BigExponentFloat,
    k_is_odd: bool,
}

// The number (a + bi) / d, where b and d are positive, and `reflection` is given if a / d < 1/2.
pub(crate) struct GammaArgument {
    pub(crate) a: BigExponentFloat,
    pub(crate) b: BigExponentFloat,
    // `None` if d = 1
    d: Option<BigExponentFloat>,
    pub(crate) reflection: Option<Reflection>,
}

impl GammaArgument {
    pub(crate) fn new(a: BigExponentFloat, b: BigExponentFloat) -> Self {
        let reflection = if a >= const { BigExponentFloat::ONE_HALF } {
            None
        } else if a.is_integer() {
            Some(Reflection {
                k_is_odd: !(&a >> 1u32).is_integer(),
                kd: a.clone(),
            })
        } else {
            let k = Integer::rounding_from(&a, Nearest).0;
            Some(Reflection {
                k_is_odd: k.odd(),
                kd: BigExponentFloat::from(k),
            })
        };
        Self {
            a,
            b,
            d: None,
            reflection,
        }
    }

    pub(crate) fn new_rational(z: &GaussianRational) -> Self {
        let a = z.real();
        let d = z.denominator_ref();
        let reflection = (a < Rational::ONE_HALF).then(|| {
            let k = Integer::rounding_from(a, Nearest).0;
            Reflection {
                k_is_odd: k.odd(),
                kd: BigExponentFloat::from(k * Integer::from(d)),
            }
        });
        let numerator = z.numerator_ref();
        Self {
            a: BigExponentFloat::from(&numerator.real),
            b: BigExponentFloat::from(&numerator.imaginary),
            d: (*d != 1u32).then(|| BigExponentFloat::from(d)),
            reflection,
        }
    }

    pub(crate) fn d(&self) -> BigExponentFloat {
        self.d.clone().unwrap_or(BigExponentFloat::ONE)
    }

    // The sum of the terms divided by d
    pub(crate) fn quotient(&self, terms: &[&BigExponentFloat], prec: u64) -> Bracket {
        let mut lo = sum_helper(terms.iter().copied(), prec, Floor).0;
        let mut hi = sum_helper(terms.iter().copied(), prec, Ceiling).0;
        if let Some(d) = &self.d {
            lo.div_prec_round_assign_ref(d, prec, Floor);
            hi.div_prec_round_assign_ref(d, prec, Ceiling);
        }
        (lo, hi)
    }

    // An e such that |x / d| < 2^e, or `None` if x = 0
    pub(crate) fn exponent(&self, x: &BigExponentFloat) -> Option<Integer> {
        let e = x.get_exponent()?;
        Some(if let Some(d) = &self.d {
            e - d.get_exponent().unwrap() + Integer::ONE
        } else {
            e.clone()
        })
    }

    // cos(pi r) and sin(pi |r|), where the real part of this number is k + r, and k is the integer
    // from `reflection`; and whether r is negative
    pub(crate) fn cos_sin_pi_abs(&self, prec: u64) -> Option<([Bracket; 2], bool)> {
        let kd = &self.reflection.as_ref().unwrap().kd;
        let is_negative = self.a < *kd;
        let (x, y) = if is_negative {
            (-&self.a, kd.clone())
        } else {
            (self.a.clone(), -kd)
        };
        let pi = pi_encl(prec);
        // The sine and cosine are only computed between 0 and about pi / 4.
        let abs_r = self.quotient(&[&x, &y], prec);
        let cos_sin = if abs_r.1 <= 0.25f64 {
            cos_sin_encl(prec, &encl_mul(prec, &abs_r, &pi))?
        } else {
            let half = self.d() >> 1u32;
            let [s, c] = cos_sin_encl(
                prec,
                &encl_mul(prec, &self.quotient(&[&half, &-x, &-y], prec), &pi),
            )?;
            [c, s]
        };
        Some((cos_sin, is_negative))
    }

    // sin(pi(|r| + bi)) * e^(-pi b), where b is the imaginary part of this number, whose real part
    // is k + r, and k is the integer from `reflection`; and whether r is negative. The result is
    //
    // sin(pi |r|) * (1 + q) / 2 + i * cos(pi r) * (1 - q) / 2, where q = e^(-2 pi b).
    pub(crate) fn scaled_sin_pi_abs(
        &self,
        prec: u64,
        pi_b: &Bracket,
    ) -> Option<(ComplexBracket, bool)> {
        let ([cos, sin], is_negative) = self.cos_sin_pi_abs(prec)?;
        // (1 - q) / 2
        let (sinh_lo, sinh_hi) = one_minus_exp_neg_encl(prec, &(&pi_b.0 << 1u32, &pi_b.1 << 1u32));
        let sinh = (sinh_lo >> 1u32, sinh_hi >> 1u32);
        let cosh = encl_sub(prec, &encl_exact(BigExponentFloat::ONE), &sinh);
        Some((
            [encl_mul(prec, &sin, &cosh), encl_mul_signed(prec, &cos, &sinh)],
            is_negative,
        ))
    }

    // sin(pi z) * e^(-pi b), where z is this number and b its imaginary part: if a = k + r, where k
    // is an integer, sin(pi z) = (-1)^k * sin(pi(r + bi)).
    //
    // This is equivalent to `cgamSinPi` from `AzComplexBigExpFloat/GammaBracket.lean`, Azurite,
    // apart from the factor e^(-pi b).
    fn scaled_sin_pi(&self, prec: u64, pi_b: &Bracket) -> Option<ComplexBracket> {
        let k_is_odd = self.reflection.as_ref().unwrap().k_is_odd;
        let ([mut re, mut im], is_negative) = self.scaled_sin_pi_abs(prec, pi_b)?;
        if is_negative != k_is_odd {
            re = encl_neg(&re);
        }
        if k_is_odd {
            im = encl_neg(&im);
        }
        Some([re, im])
    }

    // Enclosures of the parts of Gamma(z), where z is this number, or of 1 / Gamma(z) if
    // `reciprocal` is true, at the Ziv level `w`, or `None` if there are none at this level. If
    // `for_float` is true, numbers that are far out of the range of `Float`s are replaced by other
    // such numbers with the same signs.
    //
    // This is equivalent to `cgamBoxE`, `cgamBox`, and `cgamBoxRat` from
    // `AzComplexBigExpFloat/GammaBracket.lean` and `AzComplexBigExpFloat/GammaGaussianRat.lean`,
    // Azurite, and to `crgamBoxE`, `crgamBox`, and `crgamBoxRat` from
    // `AzComplexBigExpFloat/ReciprocalGammaBracket.lean` and
    // `AzComplexBigExpFloat/ReciprocalGammaGaussianRat.lean`.
    pub(crate) fn enclosure(
        &self,
        w: u64,
        reciprocal: bool,
        for_float: bool,
        state: &LnGammaState,
    ) -> Option<ComplexBracket> {
        let positive = |e: Option<Integer>| match e {
            Some(e) if e > 0u32 => u64::exact_from(&e),
            _ => 0,
        };
        let e_b = positive(self.exponent(&self.b));
        let e = max(positive(self.exponent(&self.a)), e_b);
        // The absolute value of the real part of S is at most about 2^e * e, and that of the
        // imaginary part is at most about 2^e_b * e.
        let extra = |e_s: u64| e_s + (u64::from((e + 2).ilog2()) << 1);
        if for_float && e > 64 {
            // Usually the real part of S is so large that its value doesn't matter.
            if let Some((scale, factor)) = self.scaled_enclosure(w, extra(e_b), reciprocal, state) {
                let huge = huge_logarithm();
                let scale = if scale.0 >= huge {
                    Some(huge)
                } else if scale.1 <= -&huge {
                    Some(-huge)
                } else {
                    None
                };
                if let Some(scale) = scale {
                    let scale = exp_encl(w, &encl_exact(scale))?;
                    return Some(factor.map(|x| encl_mul_signed(w, &x, &scale)));
                }
            }
        }
        let (scale, factor) = self.scaled_enclosure(w, extra(e), reciprocal, state)?;
        let prec = w + 16;
        let scale = exp_encl(prec, &scale)?;
        Some(factor.map(|x| encl_mul_signed(prec, &x, &scale)))
    }

    // The arguments of `stirling_encl` for z, or for 1 - conj(z) if z is reflected
    pub(crate) fn stirling_argument(&self, prec: u64) -> ComplexBracket {
        let x = if self.reflection.is_some() {
            self.quotient(&[&self.d(), &-&self.a], prec)
        } else {
            self.quotient(&[&self.a], prec)
        };
        [x, self.quotient(&[&self.b], prec)]
    }

    // A real number s and a complex number f such that Gamma(z) = e^s * f, or 1 / Gamma(z) = e^s *
    // f if `reciprocal` is true. The working precision is greater than `w` by `extra` and a few
    // bits.
    fn scaled_enclosure(
        &self,
        w: u64,
        extra: u64,
        reciprocal: bool,
        state: &LnGammaState,
    ) -> Option<(Bracket, ComplexBracket)> {
        // The number of bits of z only matters at high precisions.
        let threshold = ln_gamma_shift_threshold(w, w);
        let prec =
            w + extra + (threshold.ceiling_log_base_2() << 2) + (u64::from(w.ilog2()) << 1) + 16;
        let x = self.stirling_argument(prec);
        let ([s_re, s_im], shift) = stirling_encl(prec, w, threshold, &x, state)?;
        let product = (shift != 0).then(|| rising_product(prec, &x, 0, shift));
        let one_over_sqrt_tau = floor_bracket(
            BigExponentFloat::one_over_sqrt_tau_prec_round(prec, Floor).0,
            prec,
        );
        let cis = cos_sin_encl(prec, &s_im)?;
        Some(if self.reflection.is_some() {
            let pi = pi_encl(prec);
            let pi_b = encl_mul(prec, &x[1], &pi);
            // Gamma(z) = e^(-Re(S) - pi b) * c * conj(P) / s
            let s = complex_encl_mul(
                prec,
                &self.scaled_sin_pi(prec, &pi_b)?,
                &complex_encl_conjugate(cis),
            );
            let c = encl_mul(prec, &pi, &one_over_sqrt_tau);
            let numerator = if let Some(p) = product {
                complex_encl_conjugate(p).map(|x| encl_mul_signed(prec, &x, &c))
            } else {
                [c, encl_exact(BigExponentFloat::ZERO)]
            };
            let scale = encl_add(prec, &s_re, &pi_b);
            if reciprocal {
                (scale, complex_encl_div(prec, &s, numerator)?)
            } else {
                (encl_neg(&scale), complex_encl_div(prec, &numerator, s)?)
            }
        } else if reciprocal {
            // 1 / Gamma(z) = e^(-Re(S)) * P * e^(-i Im(S)) / sqrt(2 pi)
            let inverse = complex_encl_conjugate(cis);
            let f = if let Some(p) = product {
                complex_encl_mul(prec, &p, &inverse)
            } else {
                inverse
            };
            (
                encl_neg(&s_re),
                f.map(|x| encl_mul_signed(prec, &x, &one_over_sqrt_tau)),
            )
        } else {
            let f = if let Some(p) = product {
                complex_encl_div(prec, &cis, p)?
            } else {
                cis
            };
            (
                s_re,
                f.map(|x| encl_div_signed(prec, &x, &one_over_sqrt_tau)),
            )
        })
    }

    // n if the real part of z is an integer n
    pub(crate) fn integer_real_part(&self) -> Option<BigExponentFloat> {
        let n = if let Some(d) = &self.d {
            if let Some(Reflection { kd, .. }) = &self.reflection
                && *kd != self.a
            {
                return None;
            }
            // If the quotient is an integer, its number of bits is at most that of a.
            let (n, o) = self.a.div_prec_ref_ref(d, self.a.get_prec().unwrap_or(1));
            if o != Equal {
                return None;
            }
            n
        } else {
            self.a.clone()
        };
        n.is_integer().then_some(n)
    }

    // The real part of Gamma(z), if z = n + bi, where n is a positive integer and b is so small
    // that the result rounds in the same way as numbers slightly less than (n - 1)!.
    //
    // The quotient of the real part and (n - 1)! is less than 1 and at least 1 - 2(n + 2)b.
    //
    // This is equivalent to `cgamIntRe?` from `AzComplexBigExpFloat/GammaNear.lean`, Azurite.
    fn real_part_near_factorial(&self, prec: u64) -> Option<BigExponentFloat> {
        if self.reflection.is_some() {
            return None;
        }
        let n = self.integer_real_part()?;
        if n > gamma_int_bound(prec) {
            return None;
        }
        let n = u64::rounding_from(&n, Exact).0;
        let g = self.exponent(&self.b)? + Integer::from((n + 2).significant_bits() + 1);
        if g > -Integer::from(prec + 2) {
            return None;
        }
        nudged(
            BigExponentFloat::from(Natural::factorial(n - 1)),
            true,
            &g,
            prec,
        )
    }

    // The parts of Gamma(z), not yet rounded, if z is close to 0, -1, -2, ..., or -`MAX_POLE`. A
    // part isn't always found. `p` is the working precision.
    //
    // Let z = -n + t, where |t| < 2^-17. Then Gamma(z) = Gamma(t) / ((t - 1)(t - 2)...(t - n)), and
    // Gamma(t) = 1 / t - gamma + ct + r, where c = gamma^2 / 2 + pi^2 / 12.
    //
    // If |t| = 1/2, |Gamma(t)| <= Gamma(Re(t) + 2) / |t(t + 1)| <= 4 * Gamma(5/2) < 5.4, so
    // |Gamma(t)
    // - 1 / t| < 7.4. By Cauchy's estimate, the coefficients c_k of the power series of Gamma(t) -
    //   1
    // / t are less than 7.4 * 2^k in absolute value. They are real, and |Im(t^k)| <= k|Im(t)| *
    // |t|^(k - 1). Adding this up for k >= 2 gives |Re(r)| < 30|t|^2 and |Im(r)| < 60|Im(t)| * |t|.
    //
    // This replaces `cgamTinyRe`, `cgamTinyIm`, `cgamPole1`, and `cgamPole2` from
    // `AzComplexBigExpFloat/GammaNear.lean`, Azurite.
    fn parts_near_pole(&self, precs: [u64; 2], p: u64) -> Option<[Option<BigExponentFloat>; 2]> {
        // If z = -n + bi, the imaginary part is close to 1 / (n! * b) or its negative. If b is a
        // `BigExponentFloat`, that is only close to a number with few bits if n <= 2. If b is a
        // `Rational`, this may also happen for a greater n, but then the denominator of b must be
        // about as large as 1 / b.
        const MAX_POLE: u32 = 2;
        const TERMS: SparseLimits = SparseLimits {
            terms: 4,
            prec: None,
        };
        let kd = &self.reflection.as_ref()?.kd;
        let d = self.d();
        let n = (0..=MAX_POLE).find(|&n| *kd == -(&d * BigExponentFloat::from(n)))?;
        // t = (a + bi) / d
        let a = &self.a - kd;
        let b = &self.b;
        // |a / d| and |b / d| are less than 2^r, so |t| < 2^(r + 1/2).
        let r = max(self.exponent(&a), self.exponent(b)).unwrap();
        if r > -17i32 {
            return None;
        }
        let d_exponent = d.get_exponent().unwrap().clone();
        let p_integer = Integer::from(p);
        // The errors of gamma and c are less than 2^-p and 2^(2 - p).
        let gamma = BigExponentFloat::eulers_constant_prec(p).0;
        let c = (gamma.square_prec_ref(p).0 >> 1u32)
            .add_prec(
                BigExponentFloat::pi_prec(p)
                    .0
                    .square_prec(p)
                    .0
                    .div_prec(const { BigExponentFloat::const_from_unsigned(12) }, p)
                    .0,
                p,
            )
            .0;
        let sparse = SparseReal::new;
        // (-gamma + ct + r) * d
        let mut h = SparseComplex {
            real: SparseReal::from_terms(
                vec![-gamma * &d, &c * &a],
                Some(&d_exponent - &p_integer),
                EXACT,
            ),
            imaginary: SparseReal::from_terms(
                vec![c * b],
                Some(b.get_exponent().unwrap() - &p_integer + Integer::TWO),
                EXACT,
            ),
        };
        if let Some(e) = a.get_exponent() {
            h.real.add_error(e - p_integer + Integer::TWO);
        }
        h.real
            .add_error((&r << 1u32) + d_exponent + const { Integer::const_from_unsigned(6) });
        h.imaginary
            .add_error(b.get_exponent().unwrap() + r + const { Integer::const_from_unsigned(7) });
        // The numerator and denominator of Gamma(t) = (d^2(a - bi) + (a^2 + b^2)h) / (d(a^2 + b^2))
        let t = SparseComplex {
            real: sparse(&a),
            imaginary: sparse(b),
        };
        let d_squared = sparse(&(&d).square());
        let norm = t.abs_squared(EXACT);
        let conjugate = t.clone().conjugate();
        let mut numerator = SparseComplex {
            real: conjugate
                .real
                .mul_add_mul(&d_squared, &norm, &h.real, false, EXACT),
            imaginary: conjugate.imaginary.mul_add_mul(
                &d_squared,
                &norm,
                &h.imaginary,
                false,
                EXACT,
            ),
        };
        let mut denominator = norm.mul(&sparse(&d), EXACT);
        for j in 1..=n {
            // d / (dt - jd)
            let factor = SparseComplex {
                real: t
                    .real
                    .sub(&sparse(&(&d * BigExponentFloat::from(j))), EXACT),
                imaginary: t.imaginary.clone(),
            };
            denominator = denominator.mul(&factor.abs_squared(EXACT), TERMS);
            let factor = factor.conjugate();
            let scaled = SparseComplex {
                real: factor.real.mul(&sparse(&d), EXACT),
                imaginary: factor.imaginary.mul(&sparse(&d), EXACT),
            };
            numerator = numerator.mul(&scaled, TERMS);
        }
        let part = |x: &SparseReal, prec| x.unrounded_quotient(&denominator, prec, EXACT);
        Some([part(&numerator.real, precs[0]), part(&numerator.imaginary, precs[1])])
    }

    // The parts of Gamma(z), not yet rounded: rounding either part of the result to the
    // corresponding precision, with any rounding mode, gives the same value and `Ordering` as
    // rounding that part of the exact value. If `for_float` is true, this only holds for `Float`s,
    // whose exponents are bounded.
    //
    // It isn't known whether a part of the gamma function of a number that isn't real can be 0 or
    // another number with few bits. If there were such a part, this would not terminate.
    fn unrounded(&self, precs: [u64; 2], for_float: bool) -> [BigExponentFloat; 2] {
        let state = LnGammaState::new(false);
        unrounded_parts(
            [self.real_part_near_factorial(precs[0]), None],
            precs,
            |w| self.parts_near_pole(precs, w),
            |w| self.enclosure(w, false, for_float, &state),
        )
    }
}

// The parts of a complex number, not yet rounded, with a Ziv loop. The parts that are already known
// are in `found`. `special` finds a part in some cases where it is very close to a number with few
// bits, and `enclosure` gives enclosures of both parts. Their arguments are the Ziv level.
pub(crate) fn unrounded_parts<
    F: Fn(u64) -> Option<[Option<BigExponentFloat>; 2]>,
    G: Fn(u64) -> Option<ComplexBracket>,
>(
    mut found: [Option<BigExponentFloat>; 2],
    precs: [u64; 2],
    special: F,
    enclosure: G,
) -> [BigExponentFloat; 2] {
    let mut w = max(precs[0], precs[1]) + 32;
    loop {
        for is_special in [true, false] {
            let parts = if is_special {
                special(w)
            } else {
                enclosure(w).map(|[x, y]| {
                    [unrounded_from_bracket(&x, precs[0]), unrounded_from_bracket(&y, precs[1])]
                })
            };
            if let Some(parts) = parts {
                for (found, part) in found.iter_mut().zip(parts) {
                    if found.is_none() {
                        *found = part;
                    }
                }
            }
            if found.iter().all(Option::is_some) {
                return found.map(Option::unwrap);
            }
        }
        w <<= 1;
    }
}

// f(z), where f(conj(z)) = conj(f(z)), and `f` computes the parts of f(z) if the imaginary part of
// z is positive. z is finite and not real.
pub(crate) fn unrounded_by_symmetry<F: Fn(&GammaArgument) -> [BigExponentFloat; 2]>(
    z: ComplexBigExponentFloat,
    f: F,
) -> [BigExponentFloat; 2] {
    let is_negative = z.imaginary < 0u32;
    let b = if is_negative {
        -z.imaginary
    } else {
        z.imaginary
    };
    let [x, y] = f(&GammaArgument::new(z.real, b));
    [x, if is_negative { -y } else { y }]
}

// This is `unrounded_by_symmetry` for `GaussianRational`s.
pub(crate) fn unrounded_by_symmetry_rational<F: Fn(&GammaArgument) -> [BigExponentFloat; 2]>(
    z: &GaussianRational,
    f: F,
) -> [BigExponentFloat; 2] {
    let mut argument = GammaArgument::new_rational(z);
    let is_negative = argument.b < 0u32;
    if is_negative {
        argument.b.neg_assign();
    }
    let [x, y] = f(&argument);
    [x, if is_negative { -y } else { y }]
}

// The parts of Gamma(z), not yet rounded, as in `GammaArgument::unrounded`. z is finite and not
// real.
pub(crate) fn unrounded_gamma(
    z: ComplexBigExponentFloat,
    precs: [u64; 2],
    for_float: bool,
) -> [BigExponentFloat; 2] {
    unrounded_by_symmetry(z, |z| z.unrounded(precs, for_float))
}

// This is `unrounded_gamma` for `GaussianRational`s.
pub(crate) fn unrounded_gamma_rational(
    z: &GaussianRational,
    precs: [u64; 2],
    for_float: bool,
) -> [BigExponentFloat; 2] {
    unrounded_by_symmetry_rational(z, |z| z.unrounded(precs, for_float))
}
