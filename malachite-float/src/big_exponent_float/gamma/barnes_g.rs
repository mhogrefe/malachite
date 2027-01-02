// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::InnerBigExponentFloat::{Finite, Infinity, NaN, Zero};
use crate::big_exponent_float::arithmetic::add::significand_prec;
use crate::big_exponent_float::bracket::*;
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::gamma::{
    GammaTarget, LnGammaState, gamma_rational_is_tiny, gamma_rational_tiny,
    ln_gamma_shift_threshold, ln_of_encl, reciprocal_gamma_tiny,
};
use crate::big_exponent_float::gamma::polygamma::encl_power;
use crate::float::constants::glaisher_kinkelin_constant::{
    float_power_product_encl, glaisher_kinkelin_constant_encl, power_product_encl,
};
use alloc::vec::Vec;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use core::iter::Product;
use core::mem::swap;
use malachite_base::num::arithmetic::traits::{
    Abs, AddMul, FloorSqrt, MulShrRound, Parity, PowerOf2, SaturatingAddAssign, UnsignedAbs,
};
use malachite_base::num::basic::integers::PrimitiveInt;
use malachite_base::num::basic::traits::{
    Infinity as InfinityTrait, NaN as NaNTrait, One, Two, Zero as ZeroTrait,
};
use malachite_base::num::conversion::traits::{ExactFrom, IsInteger, RoundingFrom, SaturatingFrom};
use malachite_base::num::logic::traits::{BitAccess, SignificantBits};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// x + n, rounded outward at precision `prec`
fn plus_integer_encl(x: &GammaTarget, n: &Integer, prec: u64) -> Bracket {
    match x {
        GammaTarget::BigExponentFloat(x) => {
            let n = BigExponentFloat::from(n);
            (
                x.add_prec_round_ref_ref(&n, prec, Floor).0,
                x.add_prec_round_ref_val(n, prec, Ceiling).0,
            )
        }
        GammaTarget::Rational(q) => {
            let q = *q + Rational::from(n);
            (
                BigExponentFloat::from_rational_prec_round_ref(&q, prec, Floor).0,
                BigExponentFloat::from_rational_prec_round(q, prec, Ceiling).0,
            )
        }
    }
}

// The product of |x + j|^(j + 1) for 0 <= j < `count`, where x isn't an integer less than or equal
// to 0.
//
// If the numerators of the x + j have few bits, the product is found from them by
// `power_product_encl` or `float_power_product_encl`. Otherwise that isn't faster, and takes more
// memory; so it is the product of s_j for 0 <= j < `count`, where s_j is the product of |x + i| for
// j <= i < `count`. Then every operation is rounded down, and there are at most `count`^2 + 2 *
// `count` roundings behind the result, each of which makes it smaller by a factor of 1 - u at most,
// where u = 2^(1 - `prec`).
//
// This is equivalent to `barnesProdNum`, `barnesProdLo`, `barnesFrac`, and `barnesRatFrac` from
// `AzBigExpFloat/BarnesGBracket.lean` and `AzBigExpFloat/BarnesGRat.lean`, Azurite.
fn shift_product_encl(x: &GammaTarget, count: u64, prec: u64) -> Bracket {
    // x = numerator / denominator, if the denominator isn't too long
    let parts = match x {
        GammaTarget::BigExponentFloat(x) => {
            let shift = Integer::from(x.get_prec().unwrap()) - x.get_exponent().unwrap();
            let shift = if shift < 0u32 {
                Some(0)
            } else {
                u64::try_from(&shift).ok().filter(|&s| s <= prec)
            };
            shift.map(|s| {
                (
                    Integer::rounding_from(*x << s, Exact).0,
                    Natural::power_of_2(s),
                )
            })
        }
        GammaTarget::Rational(q) => Some((
            Integer::from_sign_and_abs_ref(**q > 0u32, q.numerator_ref()),
            q.to_denominator(),
        )),
    };
    let pairs = Natural::from(count)
        .mul_shr_round(Natural::from(count + 1), 1, Exact)
        .0;
    if let Some((n, d)) = parts {
        let bits = max(
            n.significant_bits(),
            d.significant_bits() + count.significant_bits(),
        ) + 1;
        let product = if bits < i64::WIDTH {
            let n = i64::exact_from(&n);
            let d = i64::exact_from(&d);
            Some(power_product_encl(
                |k| (n + (i64::exact_from(k) - 1) * d).unsigned_abs(),
                count,
                prec,
            ))
        } else if bits <= prec >> 3 {
            let d = Integer::from(&d);
            let numerators = (0..count).map(|j| {
                BigExponentFloat::from((&n).add_mul(&d, &Integer::from(j)).unsigned_abs())
            });
            Some(float_power_product_encl(numerators, prec))
        } else {
            None
        };
        if let Some(product) = product {
            let d = encl_power(prec, &natural_encl(&d, prec), &pairs);
            return encl_div(prec, &product, &d);
        }
    }
    let mut s = BigExponentFloat::ONE;
    let mut product = BigExponentFloat::ONE;
    for j in (0..count).rev() {
        let factor = match x {
            GammaTarget::BigExponentFloat(x) => {
                x.add_prec_round_ref_val(BigExponentFloat::from(j), prec, Down)
                    .0
            }
            GammaTarget::Rational(q) => {
                let n = Integer::from_sign_and_abs_ref(**q > 0u32, q.numerator_ref())
                    + Integer::from(q.denominator_ref() * Natural::from(j));
                BigExponentFloat::from_integer_prec_round(n, prec, Down).0
            }
        };
        s.mul_prec_round_assign(factor.abs(), prec, Floor);
        product.mul_prec_round_assign_ref(&s, prec, Floor);
    }
    let roundings = Natural::from(count) * Natural::from(count + 2);
    let excess = &product >> (prec - 2 - roundings.significant_bits());
    let hi = product.add_prec_round_ref_val(excess, prec, Ceiling).0;
    let product = (product, hi);
    if let GammaTarget::Rational(q) = x {
        let d = encl_power(prec, &natural_encl(q.denominator_ref(), prec), &pairs);
        encl_div(prec, &product, &d)
    } else {
        product
    }
}

// The sums m_1 and m_2 of (-1)^(k + 1) * q_k for k >= 1, and of (-1)^(k + 1) * q_k / (2k - 2) for k
// >= 2, where q_k = a_k / y^(2k - 2), and the a_k are the coefficients of Stirling's series, at the
// Ziv level `w`. Both are asymptotic expansions, whose remainders are between 0 and the first terms
// that are left out.
fn asymptotic_sums(y: &Bracket, w: u64, state: &LnGammaState) -> (Bracket, Bracket) {
    let prec = w + 32;
    let tolerance = power_of_2_integer(-Integer::from(w + 16));
    let one = encl_exact(BigExponentFloat::ONE);
    let inverse = encl_div(prec, &one, y);
    let inverse_square = encl_mul(prec, &inverse, &inverse);
    let mut power = one;
    let mut term_prec = prec;
    let zero = encl_exact(BigExponentFloat::ZERO);
    let (mut m_1, mut m_2) = (zero.clone(), zero);
    let mut k = 1u64;
    loop {
        let q = encl_mul(term_prec, &state.stirling_coefficient(k, term_prec), &power);
        if q.1 <= tolerance {
            // k > 1, so q_k / (2k - 2) <= q_k.
            if k.odd() {
                m_1.1.add_prec_round_assign_ref(&q.1, prec, Ceiling);
                m_2.1.add_prec_round_assign(q.1, prec, Ceiling);
            } else {
                m_1.0.sub_prec_round_assign_ref(&q.1, prec, Floor);
                m_2.0.sub_prec_round_assign(q.1, prec, Floor);
            }
            return (m_1, m_2);
        }
        let add = |m: &Bracket, q: &Bracket| {
            if k.odd() {
                encl_add(prec, m, q)
            } else {
                encl_sub(prec, m, q)
            }
        };
        m_1 = add(&m_1, &q);
        if k > 1 {
            let d = encl_exact(BigExponentFloat::from((k - 1) << 1));
            m_2 = add(&m_2, &encl_div(term_prec, &q, &d));
        }
        // The terms decrease, so if this one is less than 2^-e, the next one needs e fewer bits.
        let e = u64::saturating_from(&-q.1.get_exponent().unwrap());
        term_prec = max(BOUND_PREC, prec.saturating_sub(e));
        power = encl_mul(term_prec, &power, &inverse_square);
        k += 1;
    }
}

// |G(x)| * A at the Ziv level `w`, where A is the Glaisher-Kinkelin constant, and x isn't an
// integer less than or equal to 0. `None` if there is no enclosure at this level.
//
// Let n be a shift that makes y = x + n - 1 large. By the recurrence G(x + 1) = Gamma(x) * G(x),
//
// G(x) = G(y + 1) * p / Gamma(y + 1)^n,
//
// where p is the product of (x + j)^(j + 1) for 0 <= j < n. By the asymptotic expansions of ln(G)
// and ln(Gamma),
//
// ln(G(y + 1) * A) = (y^2 / 2 - 1/12) * ln(y) - 3 * y^2 / 4 + y * ln(2 * pi) / 2 + m_1 + m_2 and
//
// ln(Gamma(y + 1)) = (y + 1/2) * ln(y) - y + ln(2 * pi) / 2 + m_1 / y,
//
// where m_1 and m_2 are as in `asymptotic_sums`. So G(x) * A is p times the exponential of
//
// (y^2 / 2 - 1/12 - n * (y + 1/2)) * ln(y) + n * y - 3 * y^2 / 4 + (x - 1) * ln(2 * pi) / 2 + (x -
// 1) / y * m_1 + m_2.
//
// This is equivalent to `barnesGLnEnclOf` from `AzBigExpFloat/BarnesGBracket.lean`, Azurite, except
// that the terms are combined, so that it takes fewer logarithms, and that it isn't divided by A.
fn unnormalized_encl(x: &GammaTarget, w: u64, state: &LnGammaState) -> Option<Bracket> {
    let (x_bits, x_floor) = match x {
        GammaTarget::BigExponentFloat(x) => (
            x.get_prec().unwrap(),
            if **x < w {
                Integer::rounding_from(*x, Floor).0
            } else {
                Integer::from(w)
            },
        ),
        GammaTarget::Rational(q) => (
            q.denominator_ref().significant_bits(),
            if **q < w {
                Integer::rounding_from(*q, Floor).0
            } else {
                Integer::from(w)
            },
        ),
    };
    // The threshold is less than w.
    let threshold = ln_gamma_shift_threshold(w, x_bits) + 2;
    let n = u64::saturating_from(&(Integer::from(threshold) - x_floor));
    let y = plus_integer_encl(x, &(Integer::from(n) - Integer::ONE), 64);
    // y < 2^e
    let e = y.1.get_exponent().unwrap();
    let prec = w + 32 + u64::exact_from(&(e << 1u32)) + e.significant_bits();
    let y = plus_integer_encl(x, &(Integer::from(n) - Integer::ONE), prec);
    let x_minus_1 = plus_integer_encl(x, &-Integer::ONE, prec);
    let half = |x: Bracket| (x.0 >> 1u32, x.1 >> 1u32);
    let integer = |n| encl_exact(BigExponentFloat::from(n));
    let add = |x: &Bracket, y: &Bracket| encl_add(prec, x, y);
    let sub = |x: &Bracket, y: &Bracket| encl_sub(prec, x, y);
    let n_y = encl_mul(prec, &integer(n), &y);
    let y_squared = encl_mul(prec, &y, &y);
    let twelfth = encl_div(prec, &integer(1), &integer(12));
    let coefficient = sub(
        &sub(&half(y_squared.clone()), &twelfth),
        &add(&n_y, &half(integer(n))),
    );
    let ln_term = encl_mul_signed(prec, &coefficient, &ln_of_encl(&y, prec));
    let pi = pi_encl(prec);
    let ln_tau = ln_of_encl(&(pi.0 << 1u32, pi.1 << 1u32), prec);
    let tau_term = encl_mul_signed(prec, &half(x_minus_1.clone()), &ln_tau);
    let square_term = half(half(encl_mul(prec, &integer(3), &y_squared)));
    let (m_1, m_2) = asymptotic_sums(&y, w, state);
    let m_1 = encl_mul_signed(w + 32, &encl_div_signed(w + 32, &x_minus_1, &y), &m_1);
    let exponent = add(
        &add(&ln_term, &sub(&n_y, &square_term)),
        &add(&tau_term, &add(&m_1, &m_2)),
    );
    let g = exp_encl(w + 32, &exponent)?;
    if n == 0 {
        return Some(g);
    }
    let product = shift_product_encl(x, n, w + 32 + (n.significant_bits() << 1));
    Some(encl_mul(w + 32, &g, &product))
}

// Whether G(x) is negative, and |G(x)|, at the Ziv level `w`, where x isn't an integer less than or
// equal to 0. `None` if there is no enclosure at this level.
//
// If x < 0, let u = x + m, where m is an integer and 0 < u < 1. The sign of G(x) is that of the
// product of (x + j)^(j + 1) for 0 <= j < m, so G(x) is negative if m(m + 1) / 2 is odd. If m is
// large, and `direct` isn't set, the formula
//
// |G(x)| = G(2 - x) * G(u) / G(2 - u) * (sin(pi * u) / pi)^m
//
// is used, which takes about twice as long as the evaluation at a small argument. It follows by
// induction on m from the recurrence, G(x) = G(x + 1) / Gamma(x) and G(2 - x) = Gamma(1 - x) * G(1
// - x), and from the reflection formula Gamma(x) * Gamma(1 - x) = pi / sin(pi * x). Otherwise the
// number of operations would be proportional to |x|.
//
// This is equivalent to `barnesGCoreOf` from `AzBigExpFloat/BarnesGBracket.lean`, Azurite, except
// that it treats a large negative x differently.
fn barnes_g_encl(
    direct: bool,
    x: &GammaTarget,
    w: u64,
    state: &LnGammaState,
) -> Option<(bool, Bracket)> {
    let m = match x {
        GammaTarget::BigExponentFloat(x) if **x < 0u32 => Integer::rounding_from(*x, Floor).0,
        GammaTarget::Rational(q) if **q < 0u32 => Integer::rounding_from(*q, Floor).0,
        _ => Integer::ZERO,
    }
    .unsigned_abs();
    let prec = w + 32;
    let a = glaisher_kinkelin_constant_encl(w + 8, state)?;
    let g = if direct || m <= w + 200 {
        unnormalized_encl(x, w + 8, state)?
    } else {
        let [g_1, g_2, g_3] = match x {
            GammaTarget::BigExponentFloat(x) => {
                let m = BigExponentFloat::from(&m);
                // The last bit of x is less than 1, so these numbers are exact.
                let x_prec = x.get_prec().unwrap() + 2;
                let u = x.add_prec_ref_val(m, x_prec).0;
                let y = BigExponentFloat::TWO.sub_prec_val_ref(x, x_prec).0;
                let v = BigExponentFloat::TWO.sub_prec_val_ref(&u, x_prec).0;
                [y, u, v]
                    .map(|x| unnormalized_encl(&GammaTarget::BigExponentFloat(&x), w + 8, state))
            }
            GammaTarget::Rational(q) => {
                let u = *q + Rational::from(&m);
                let v = Rational::TWO - &u;
                [Rational::TWO - *q, u, v]
                    .map(|q| unnormalized_encl(&GammaTarget::Rational(&q), w + 8, state))
            }
        };
        let g = encl_div(prec, &encl_mul(prec, &g_1?, &g_2?), &g_3?);
        let power_prec = prec + m.significant_bits();
        let sin = x.sin_encl(power_prec)?.1;
        let ratio = encl_div(power_prec, &sin, &pi_encl(power_prec));
        encl_mul(prec, &g, &encl_power(power_prec, &ratio, &m))
    };
    Some((m.get_bit(0) != m.get_bit(1), encl_div(prec, &g, &a)))
}

// The greatest positive integer whose value is found exactly at precision `prec`. G(n) has many
// more bits than `prec` beyond it.
//
// This is equivalent to `barnesGExactBound` from `AzBigExpFloat/BarnesG.lean`, Azurite.
fn barnes_g_integer_bound(prec: u64) -> u64 {
    max(64, prec.saturating_mul(4).saturating_add(64).floor_sqrt())
}

// G(n) = 1! * 2! * ... * (n - 2)! for a positive integer n
//
// This is equivalent to `barnesGNat` from `AzBigExpFloat/BarnesG.lean`, Azurite.
fn barnes_g_of_integer(n: u64, prec: u64, rm: RoundingMode) -> (BigExponentFloat, Ordering) {
    let mut factorial = Natural::ONE;
    let factorials: Vec<Natural> = (2..n.saturating_sub(1))
        .map(|k| {
            factorial *= Natural::from(k);
            factorial.clone()
        })
        .collect();
    BigExponentFloat::from_natural_prec_round(Natural::product(factorials.into_iter()), prec, rm)
}

fn barnes_g_ziv_loop(
    direct: bool,
    x: &GammaTarget,
    prec: u64,
    rm: RoundingMode,
    start: u64,
) -> (BigExponentFloat, Ordering) {
    let state = LnGammaState::new(false);
    ziv_loop_certified_from(
        &|w| {
            strict_bracket(
                barnes_g_encl(direct, x, w, &state)
                    .map(|(negative, g)| if negative { encl_neg(&g) } else { g }),
                w,
            )
        },
        prec,
        rm,
        start,
    )
}

// G(x), rounded to `prec` bits with `rm`.
//
// This is equivalent to `barnesGPrecRound` from `AzBigExpFloat/BarnesG.lean`, Azurite, except that
// it has no fuel, and that a tiny x is treated separately.
pub(crate) fn barnes_g_helper(
    x: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    match x {
        BigExponentFloat(NaN | Infinity { sign: false }) => (BigExponentFloat::NAN, Equal),
        BigExponentFloat(Infinity { sign: true }) => (BigExponentFloat::INFINITY, Equal),
        BigExponentFloat(Zero) => (BigExponentFloat::ZERO, Equal),
        BigExponentFloat(Finite {
            sign,
            exponent,
            significand,
        }) => {
            if x.is_integer() {
                if !*sign {
                    return (BigExponentFloat::ZERO, Equal);
                } else if *x <= barnes_g_integer_bound(prec) {
                    let n = u64::exact_from(&Natural::rounding_from(x, Exact).0);
                    return barnes_g_of_integer(n, prec, rm);
                }
            }
            assert_ne!(rm, Exact, "Inexact Barnes G-function");
            // G(x) = x + c * x^2 + O(x^3), where c = (ln(2 * pi) - 1) / 2 + gamma, which is between
            // 0.99 and 1, so the bounds for 1 / Gamma(x), whose c is gamma, hold for G(x) too.
            if let Some(r) =
                reciprocal_gamma_tiny(x, exponent, significand_prec(significand), prec, rm)
            {
                return r;
            }
            let x = GammaTarget::BigExponentFloat(x);
            barnes_g_ziv_loop(false, &x, prec, rm, max(64, prec + 32))
        }
    }
}

fn barnes_g_rational_helper_with(
    direct: bool,
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    if q.is_integer() {
        if *q <= 0u32 {
            return (BigExponentFloat::ZERO, Equal);
        } else if *q <= barnes_g_integer_bound(prec) {
            return barnes_g_of_integer(u64::exact_from(q.numerator_ref()), prec, rm);
        }
    }
    assert_ne!(rm, Exact, "Inexact Barnes G-function");
    // |q| < 2^e
    let e = rational_exponent_bound(q);
    let mut start = max(64, prec + 32);
    if gamma_rational_is_tiny(&e, prec) {
        // See `barnes_g_helper`.
        if let Some(r) = gamma_rational_tiny(true, q, prec, rm) {
            return r;
        }
        // The value has to be known to about |e| bits beyond the precision.
        start.saturating_add_assign(u64::saturating_from(&-e));
    }
    barnes_g_ziv_loop(direct, &GammaTarget::Rational(q), prec, rm, start)
}

// G(q) for a `Rational` q, rounded to `prec` bits with `rm`.
//
// This is equivalent to `barnesGRatPrecRound` from `AzBigExpFloat/BarnesGRat.lean`, Azurite, except
// that it has no fuel, and that a tiny q is treated separately.
#[inline]
pub(crate) fn barnes_g_rational_helper(
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    barnes_g_rational_helper_with(false, q, prec, rm)
}

crate_test_fn! {
    // `barnes_g_rational_helper` without the formula for large negative arguments.
    barnes_g_rational_prec_round_direct(
        q: &Rational,
        prec: u64,
        rm: RoundingMode
    ) -> (BigExponentFloat, Ordering) {
        barnes_g_rational_helper_with(true, q, prec, rm)
    }
}

impl BigExponentFloat {
    /// Computes $G(x)$, the Barnes G-function, of a [`BigExponentFloat`], rounding the result to
    /// the specified precision and with the specified rounding mode. The [`BigExponentFloat`] is
    /// taken by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p,m)=\text{NaN}$
    /// - $f(\infty,p,m)=\infty$
    /// - $f(-\infty,p,m)=\text{NaN}$
    /// - $f(x,p,m)=0$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::barnes_g_prec_round), this function never
    /// overflows or underflows.
    ///
    /// Warning: $\ln |G(x)|$ is about $(x^2 \ln |x|)/2$ for a large $|x|$ that is not close to a
    /// negative integer, so an argument with exponent $e > 0$ takes about $2e$ bits of working
    /// precision beyond `prec`, and gives a result whose exponent has about $2e$ bits. The time and
    /// memory needed therefore grow with the exponent, without any limit: an argument near
    /// $2^{2^{40}}$ needs more than $2^{41}$ bits, or 256 GiB.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`BigExponentFloat::barnes_g_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m)^3 \log (n + m))$
    ///
    /// $M(n, m) = O((n + m)^2 \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec, self.significant_bits())`,
    /// and $m$ is the exponent of $x$ if that is positive, and 0 otherwise.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a
    /// positive integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_round(5, Floor);
    /// assert_eq!(g.to_string(), "0.594");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_round(5, Ceiling);
    /// assert_eq!(g.to_string(), "0.62");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_round(5, Nearest);
    /// assert_eq!(g.to_string(), "0.594");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_round(20, Floor);
    /// assert_eq!(g.to_string(), "0.60324383");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_round(20, Ceiling);
    /// assert_eq!(g.to_string(), "0.6032448");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_round(20, Nearest);
    /// assert_eq!(g.to_string(), "0.60324383");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_prec_round(self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        barnes_g_helper(&self, prec, rm)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`BigExponentFloat`], rounding the result to
    /// the specified precision and with the specified rounding mode. The [`BigExponentFloat`] is
    /// taken by reference. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p,m)=\text{NaN}$
    /// - $f(\infty,p,m)=\infty$
    /// - $f(-\infty,p,m)=\text{NaN}$
    /// - $f(x,p,m)=0$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::barnes_g_prec_round), this function never
    /// overflows or underflows.
    ///
    /// Warning: $\ln |G(x)|$ is about $(x^2 \ln |x|)/2$ for a large $|x|$ that is not close to a
    /// negative integer, so an argument with exponent $e > 0$ takes about $2e$ bits of working
    /// precision beyond `prec`, and gives a result whose exponent has about $2e$ bits. The time and
    /// memory needed therefore grow with the exponent, without any limit: an argument near
    /// $2^{2^{40}}$ needs more than $2^{41}$ bits, or 256 GiB.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::barnes_g_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m)^3 \log (n + m))$
    ///
    /// $M(n, m) = O((n + m)^2 \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec, self.significant_bits())`,
    /// and $m$ is the exponent of $x$ if that is positive, and 0 otherwise.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a
    /// positive integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_round_ref(5, Floor);
    /// assert_eq!(g.to_string(), "0.594");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_round_ref(5, Ceiling);
    /// assert_eq!(g.to_string(), "0.62");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_round_ref(5, Nearest);
    /// assert_eq!(g.to_string(), "0.594");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_round_ref(20, Floor);
    /// assert_eq!(g.to_string(), "0.60324383");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_round_ref(20, Ceiling);
    /// assert_eq!(g.to_string(), "0.6032448");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_round_ref(20, Nearest);
    /// assert_eq!(g.to_string(), "0.60324383");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        barnes_g_helper(self, prec, rm)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`BigExponentFloat`] in place, rounding the
    /// result to the specified precision and with the specified rounding mode. An [`Ordering`] is
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$.
    ///
    /// See the [`BigExponentFloat::barnes_g_prec_round`] documentation for information on special
    /// cases, running time, and termination.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::barnes_g_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m)^3 \log (n + m))$
    ///
    /// $M(n, m) = O((n + m)^2 \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec, self.significant_bits())`,
    /// and $m$ is the exponent of $x$ if that is positive, and 0 otherwise.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a
    /// positive integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.barnes_g_prec_round_assign(5, Floor), Less);
    /// assert_eq!(x.to_string(), "0.594");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.barnes_g_prec_round_assign(5, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "0.62");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.barnes_g_prec_round_assign(5, Nearest), Less);
    /// assert_eq!(x.to_string(), "0.594");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.barnes_g_prec_round_assign(20, Floor), Less);
    /// assert_eq!(x.to_string(), "0.60324383");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.barnes_g_prec_round_assign(20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "0.6032448");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.barnes_g_prec_round_assign(20, Nearest), Less);
    /// assert_eq!(x.to_string(), "0.60324383");
    /// ```
    #[inline]
    pub fn barnes_g_prec_round_assign(&mut self, prec: u64, rm: RoundingMode) -> Ordering {
        let (mut g, o) = barnes_g_helper(self, prec, rm);
        swap(self, &mut g);
        o
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`BigExponentFloat`], rounding the result to
    /// the nearest value of the specified precision. The [`BigExponentFloat`] is taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p)=\text{NaN}$
    /// - $f(\infty,p)=\infty$
    /// - $f(-\infty,p)=\text{NaN}$
    /// - $f(x,p)=0$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::barnes_g_prec_round), this function never
    /// overflows or underflows.
    ///
    /// Warning: $\ln |G(x)|$ is about $(x^2 \ln |x|)/2$ for a large $|x|$ that is not close to a
    /// negative integer, so an argument with exponent $e > 0$ takes about $2e$ bits of working
    /// precision beyond `prec`, and gives a result whose exponent has about $2e$ bits. The time and
    /// memory needed therefore grow with the exponent, without any limit: an argument near
    /// $2^{2^{40}}$ needs more than $2^{41}$ bits, or 256 GiB.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::barnes_g_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m)^3 \log (n + m))$
    ///
    /// $M(n, m) = O((n + m)^2 \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec, self.significant_bits())`,
    /// and $m$ is the exponent of $x$ if that is positive, and 0 otherwise.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec(5);
    /// assert_eq!(g.to_string(), "0.594");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec(20);
    /// assert_eq!(g.to_string(), "0.60324383");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::from(1.0e9).barnes_g_prec(20);
    /// assert_eq!(g.to_string(), "4.1978939e4174279130405945548");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn barnes_g_prec(self, prec: u64) -> (Self, Ordering) {
        self.barnes_g_prec_round(prec, Nearest)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`BigExponentFloat`], rounding the result to
    /// the nearest value of the specified precision. The [`BigExponentFloat`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p)=\text{NaN}$
    /// - $f(\infty,p)=\infty$
    /// - $f(-\infty,p)=\text{NaN}$
    /// - $f(x,p)=0$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::barnes_g_prec_round), this function never
    /// overflows or underflows.
    ///
    /// Warning: $\ln |G(x)|$ is about $(x^2 \ln |x|)/2$ for a large $|x|$ that is not close to a
    /// negative integer, so an argument with exponent $e > 0$ takes about $2e$ bits of working
    /// precision beyond `prec`, and gives a result whose exponent has about $2e$ bits. The time and
    /// memory needed therefore grow with the exponent, without any limit: an argument near
    /// $2^{2^{40}}$ needs more than $2^{41}$ bits, or 256 GiB.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::barnes_g_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m)^3 \log (n + m))$
    ///
    /// $M(n, m) = O((n + m)^2 \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec, self.significant_bits())`,
    /// and $m$ is the exponent of $x$ if that is positive, and 0 otherwise.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_ref(5);
    /// assert_eq!(g.to_string(), "0.594");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::ONE_HALF.barnes_g_prec_ref(20);
    /// assert_eq!(g.to_string(), "0.60324383");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::from(1.0e9).barnes_g_prec_ref(20);
    /// assert_eq!(g.to_string(), "4.1978939e4174279130405945548");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn barnes_g_prec_ref(&self, prec: u64) -> (Self, Ordering) {
        self.barnes_g_prec_round_ref(prec, Nearest)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`BigExponentFloat`] in place, rounding the
    /// result to the nearest value of the specified precision. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$.
    ///
    /// See the [`BigExponentFloat::barnes_g_prec_round`] documentation for information on special
    /// cases, running time, and termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::barnes_g_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O((n + m)^3 \log (n + m))$
    ///
    /// $M(n, m) = O((n + m)^2 \log (n + m))$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec, self.significant_bits())`,
    /// and $m$ is the exponent of $x$ if that is positive, and 0 otherwise.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.barnes_g_prec_assign(5), Less);
    /// assert_eq!(x.to_string(), "0.594");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.barnes_g_prec_assign(20), Less);
    /// assert_eq!(x.to_string(), "0.60324383");
    ///
    /// let mut x = BigExponentFloat::from(1.0e9);
    /// assert_eq!(x.barnes_g_prec_assign(20), Greater);
    /// assert_eq!(x.to_string(), "4.1978939e4174279130405945548");
    /// ```
    #[inline]
    pub fn barnes_g_prec_assign(&mut self, prec: u64) -> Ordering {
        self.barnes_g_prec_round_assign(prec, Nearest)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Rational`], rounding the result to the
    /// specified precision and with the specified rounding mode and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] is taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(x,p,m)=0$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::barnes_g_rational_prec_round), this function
    /// never overflows or underflows.
    ///
    /// Warning: $\ln |G(x)|$ is about $(x^2 \ln |x|)/2$ for a large $|x|$ that is not close to a
    /// negative integer, so an argument with exponent $e > 0$ takes about $2e$ bits of working
    /// precision beyond `prec`, and gives a result whose exponent has about $2e$ bits. The time and
    /// memory needed therefore grow with the exponent, without any limit: an argument near
    /// $2^{2^{40}}$ needs more than $2^{41}$ bits, or 256 GiB.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::barnes_g_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a
    /// positive integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Floor,
    /// );
    /// assert_eq!(g.to_string(), "0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Ceiling,
    /// );
    /// assert_eq!(g.to_string(), "0.406");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Nearest,
    /// );
    /// assert_eq!(g.to_string(), "0.406");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(g.to_string(), "0.40007830");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(g.to_string(), "0.4000788");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(g.to_string(), "0.40007830");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn barnes_g_rational_prec_round(
        x: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        barnes_g_rational_helper(&x, prec, rm)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Rational`], rounding the result to the
    /// specified precision and with the specified rounding mode and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] is taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p+1}$.
    /// - If $G(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |G(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(x,p,m)=0$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::barnes_g_rational_prec_round), this function
    /// never overflows or underflows.
    ///
    /// Warning: $\ln |G(x)|$ is about $(x^2 \ln |x|)/2$ for a large $|x|$ that is not close to a
    /// negative integer, so an argument with exponent $e > 0$ takes about $2e$ bits of working
    /// precision beyond `prec`, and gives a result whose exponent has about $2e$ bits. The time and
    /// memory needed therefore grow with the exponent, without any limit: an argument near
    /// $2^{2^{40}}$ needs more than $2^{41}$ bits, or 256 GiB.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::barnes_g_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the given precision (it can only when it is zero, infinite, or `NaN`, or when $x$ is a
    /// positive integer and $G(x)$ fits in the precision).
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Floor,
    /// );
    /// assert_eq!(g.to_string(), "0.391");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Ceiling,
    /// );
    /// assert_eq!(g.to_string(), "0.406");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Nearest,
    /// );
    /// assert_eq!(g.to_string(), "0.406");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(g.to_string(), "0.40007830");
    /// assert_eq!(o, Less);
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(g.to_string(), "0.4000788");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(g.to_string(), "0.40007830");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_rational_prec_round_ref(
        x: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        barnes_g_rational_helper(x, prec, rm)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Rational`], rounding the result to the
    /// nearest value of the specified precision and returning the result as a [`BigExponentFloat`].
    /// The [`Rational`] is taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(x,p)=0$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::barnes_g_rational_prec_round), this function
    /// never overflows or underflows.
    ///
    /// Warning: $\ln |G(x)|$ is about $(x^2 \ln |x|)/2$ for a large $|x|$ that is not close to a
    /// negative integer, so an argument with exponent $e > 0$ takes about $2e$ bits of working
    /// precision beyond `prec`, and gives a result whose exponent has about $2e$ bits. The time and
    /// memory needed therefore grow with the exponent, without any limit: an argument near
    /// $2^{2^{40}}$ needs more than $2^{41}$ bits, or 256 GiB.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::barnes_g_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec(Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(g.to_string(), "0.406");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) = BigExponentFloat::barnes_g_rational_prec(Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(g.to_string(), "0.40007830");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_rational_prec(x: Rational, prec: u64) -> (Self, Ordering) {
        Self::barnes_g_rational_prec_round(x, prec, Nearest)
    }

    /// Computes $G(x)$, the Barnes G-function, of a [`Rational`], rounding the result to the
    /// nearest value of the specified precision and returning the result as a [`BigExponentFloat`].
    /// The [`Rational`] is taken by reference. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// $G(x)$ satisfies $G(1) = 1$ and $G(x+1) = \Gamma(x) G(x)$, where $\Gamma$ is the gamma
    /// function, so if $n$ is an integer and $n > 1$, $G(n) = 1!\,2!\cdots (n-2)!$. It is defined
    /// for every real $x$, and its only zeros are $0, -1, -2, \ldots$.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = G(x)+\varepsilon.
    /// $$
    /// - If $G(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $G(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |G(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(x,p)=0$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::barnes_g_rational_prec_round), this function
    /// never overflows or underflows.
    ///
    /// Warning: $\ln |G(x)|$ is about $(x^2 \ln |x|)/2$ for a large $|x|$ that is not close to a
    /// negative integer, so an argument with exponent $e > 0$ takes about $2e$ bits of working
    /// precision beyond `prec`, and gives a result whose exponent has about $2e$ bits. The time and
    /// memory needed therefore grow with the exponent, without any limit: an argument near
    /// $2^{2^{40}}$ needs more than $2^{41}$ bits, or 256 GiB.
    ///
    /// The result is correctly rounded. Finding it takes $G(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. This is known when $x$ is an
    /// integer. Nothing suggests that it ever fails, but it has not been proven for any other $x$,
    /// and this function would not terminate if it did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::barnes_g_rational_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (g, o) =
    ///     BigExponentFloat::barnes_g_rational_prec_ref(&Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(g.to_string(), "0.406");
    /// assert_eq!(o, Greater);
    ///
    /// let (g, o) =
    ///     BigExponentFloat::barnes_g_rational_prec_ref(&Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(g.to_string(), "0.40007830");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn barnes_g_rational_prec_ref(x: &Rational, prec: u64) -> (Self, Ordering) {
        Self::barnes_g_rational_prec_round_ref(x, prec, Nearest)
    }
}
