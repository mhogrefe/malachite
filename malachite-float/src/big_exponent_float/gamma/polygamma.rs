// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::InnerBigExponentFloat::{Finite, Infinity, NaN, Zero};
use crate::big_exponent_float::bracket::{
    Bracket, encl_add, encl_div, encl_exact, encl_mul, encl_neg, encl_round, encl_sub,
    floor_bracket, natural_encl, next_term_prec, strict_bracket, ziv_loop_certified_from,
};
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::digamma::{digamma_helper, digamma_rational_helper};
use crate::big_exponent_float::gamma::gamma::{
    GammaTarget, LnGammaState, digamma_shift_threshold, ln_gamma_terms,
};
use crate::big_exponent_float::number_theory::factorial::factorial_helper;
use crate::complex_big_exponent_float::rounding::nudged;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{AddMul, Floor as _, Parity, UnsignedAbs};
use malachite_base::num::basic::traits::{
    Infinity as InfinityTrait, NaN as NaNTrait, One, Zero as ZeroTrait,
};
use malachite_base::num::conversion::traits::{IsInteger, RoundingFrom, SaturatingFrom};
use malachite_base::num::logic::traits::{BitIterable, SignificantBits};
use malachite_base::num::number_theory::traits::Factorial;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// The polygamma function psi_n(x) is the nth derivative of the digamma function. Let n > 0 and
//
// h_n(x) = (-1)^(n + 1) * psi_n(x) / n!.
//
// h_n(x) is the sum of (x + j)^(-n - 1) for j >= 0. As in Azurite's
// `AzBigExpFloat/PolygammaBracket.lean`, for a positive x it is computed from its asymptotic
// series, after enough terms of this sum have been split off to make x large, and for a negative x
// it is written in terms of its values at positive numbers, without trigonometric functions. These
// things are different from Azurite:
//
// - If n is large, the terms of the sum decrease so fast that the rest soon becomes negligible.
//   Then the sum is ended, and the asymptotic series isn't used. So the time hardly depends on how
//   large n is.
// - If x is a power of 2 that is tiny or huge, psi_n(x) may be extremely close to a number with few
//   bits. In these cases it is rounded by means of its leading term and a bound for the rest. If x
//   isn't a power of 2, the leading term is never a number with few bits.
// - If n is even and x is a negative half-integer, psi_n(x) = psi_n(1 - x), which avoids a complete
//   cancellation of the greatest terms.

// y^n, rounded up at every step, where y and n are positive. It is at most (1 + u)^(4n) times as
// large as y^n, where u = 2^(1 - `prec`).
//
// This is equivalent to `powUp` from `AzBigExpFloat/PolygammaBracket.lean`, Azurite.
fn power_ceiling(prec: u64, y: &BigExponentFloat, n: &Natural) -> BigExponentFloat {
    let mut power = y.clone();
    for bit in n.bits().rev().skip(1) {
        power.square_prec_round_assign(prec, Ceiling);
        if bit {
            power.mul_prec_round_assign_ref(y, prec, Ceiling);
        }
    }
    power
}

// y^n, where y and n are positive
//
// This is equivalent to `Encl.powBin` from `AzBigExpFloat/PolygammaBracket.lean`, Azurite.
pub(crate) fn encl_power(prec: u64, y: &Bracket, n: &Natural) -> Bracket {
    let mut power = y.clone();
    for bit in n.bits().rev().skip(1) {
        power = encl_mul(prec, &power, &power);
        if bit {
            power = encl_mul(prec, &power, y);
        }
    }
    power
}

// The sum of (x + j)^(-n - 1) for 0 <= j < `count`, from an enclosure [a, b] of x > 0, with a > 0,
// and whether the sum has been ended early. In that case it is the sum for all j >= 0, whose rest
// is less than 2^(-`w` - 16) times the sum and is included in the enclosure.
//
// Every term is only computed once, rounded down, for the upper end b. Let k = n + 1 and u = 2^(1 -
// `prec`). The quotient is a lower bound for the term, which is at most (b / a)^k * (1 + u)^(5k) /
// (1 - u) times as large. So the upper end is the sum of the quotients, rounded up, times an upper
// bound for (b / a)^k * (1 + 2^(c - `prec`)), where 2^c > 32k. And the sum of the terms after the
// one for j is at most the integral of t^-k from x + j to infinity, which is that term times (x +
// j) / n.
//
// This is equivalent to `polyShiftSum` and `polyShiftLoop` from
// `AzBigExpFloat/PolygammaBracket.lean`, Azurite, except that the sum may be ended early.
fn power_sum_encl(
    prec: u64,
    w: u64,
    (a, b): &Bracket,
    n: &Natural,
    count: &Natural,
) -> (Bracket, bool) {
    let k = n + Natural::ONE;
    let n_bits = Integer::from(n.significant_bits());
    let mut lo = BigExponentFloat::ZERO;
    let mut hi = BigExponentFloat::ZERO;
    let mut j = 0u64;
    let mut is_complete = false;
    while *count > j {
        let y = b
            .add_prec_round_ref_val(BigExponentFloat::from(j), prec, Ceiling)
            .0;
        let q = power_ceiling(prec, &y, &k)
            .reciprocal_prec_round(prec, Floor)
            .0;
        lo.add_prec_round_assign_ref(&q, prec, Floor);
        // q * y / n < 2^e
        let e = q.get_exponent().unwrap() + y.get_exponent().unwrap() - &n_bits + Integer::ONE;
        is_complete = e < lo.get_exponent().unwrap() - Integer::from(w + 20);
        hi.add_prec_round_assign(q, prec, Ceiling);
        if is_complete {
            hi.add_prec_round_assign(power_of_2_integer(e), prec, Ceiling);
            break;
        }
        j += 1;
    }
    let c = Integer::from((&k << 5u32).significant_bits());
    let factor = BigExponentFloat::ONE
        .add_prec_round(power_of_2_integer(c - Integer::from(prec)), prec, Ceiling)
        .0;
    hi.mul_prec_round_assign(factor, prec, Ceiling);
    if a != b {
        let ratio = b.div_prec_round_ref_ref(a, prec, Ceiling).0;
        hi.mul_prec_round_assign(power_ceiling(prec, &ratio, &k), prec, Ceiling);
    }
    ((lo, hi), is_complete)
}

// h_n(y) for y > 0, from an enclosure of y with a positive lower end, using at most `terms` terms
// of the asymptotic series
//
// h_n(y) = y^-n / n * (1 + n / (2y) + c_1 / y^2 - c_2 / y^4 + c_3 / y^6 - ...),
//
// where c_k = (2k - 1) * a_k * n(n + 1)...(n + 2k - 1) / (2k - 1)!, and the a_k are the
// coefficients of Stirling's series. The remainder is between 0 and the first term that is left
// out. The series is ended by a term that is at most 2^-(`w` + 16), or by the last one. `None` if
// the terms don't become small enough to give a positive lower end.
//
// This is equivalent to `polyTermEncl`, `polySumLoop`, and `polyStirlingEncl` from
// `AzBigExpFloat/PolygammaBracket.lean`, Azurite, divided by n!.
fn asymptotic_encl(
    prec: u64,
    w: u64,
    terms: u64,
    y: &Bracket,
    n: &Natural,
    state: &LnGammaState,
) -> Option<Bracket> {
    let encl = |x: Natural| natural_encl(&x, prec);
    let n_encl = encl(n.clone());
    let inverse = encl_div(prec, &encl_exact(BigExponentFloat::ONE), y);
    let inverse_square = encl_mul(prec, &inverse, &inverse);
    let tolerance = power_of_2_integer(-Integer::from(w + 16));
    let (lo, hi) = encl_mul(prec, &n_encl, &inverse);
    let mut sum = encl_add(
        prec,
        &encl_exact(BigExponentFloat::ONE),
        &(lo >> 1u32, hi >> 1u32),
    );
    // n(n + 1)...(n + 2k - 1) / ((2k - 1)! * y^(2k))
    let mut factor = encl_mul(prec, &inverse_square, &encl(n * (n + Natural::ONE)));
    let mut term_prec = prec;
    let mut k = 1u64;
    loop {
        let odd = encl_exact(BigExponentFloat::from((k << 1) - 1));
        let term = encl_mul(
            term_prec,
            &encl_mul(term_prec, &state.stirling_coefficient(k, term_prec), &odd),
            &factor,
        );
        if k >= terms || term.1 <= tolerance {
            if k.odd() {
                sum.1.add_prec_round_assign(term.1, prec, Ceiling);
            } else {
                sum.0.sub_prec_round_assign(term.1, prec, Floor);
            }
            break;
        }
        sum = if k.odd() {
            encl_add(prec, &sum, &term)
        } else {
            encl_sub(prec, &sum, &term)
        };
        let two_k = Natural::from(k) << 1u32;
        let n_2_k = n + &two_k;
        term_prec = next_term_prec(prec, &term.1);
        let encl = |x: Natural| natural_encl(&x, term_prec);
        let numerator = encl(&n_2_k * (&n_2_k + Natural::ONE));
        let denominator = encl(&two_k * (&two_k + Natural::ONE));
        factor = encl_div(
            term_prec,
            &encl_mul(
                term_prec,
                &encl_mul(term_prec, &factor, &encl_round(term_prec, &inverse_square)),
                &numerator,
            ),
            &denominator,
        );
        k += 1;
    }
    if sum.0 <= 0u32 {
        return None;
    }
    Some(encl_div(
        prec,
        &encl_mul(prec, &sum, &encl_power(prec, &inverse, n)),
        &n_encl,
    ))
}

// The number from which the asymptotic series of the digamma function is used at the Ziv level `w`,
// and the precision for h_n
//
// This is equivalent to `polyWork` from `AzBigExpFloat/PolygammaBracket.lean`, Azurite.
fn threshold_and_precision(n: &Natural, w: u64) -> (u64, u64) {
    let threshold = digamma_shift_threshold(w);
    (
        threshold,
        w + 16
            + ((threshold.significant_bits() + u64::from(w.ilog2()) + n.significant_bits()) << 1),
    )
}

// h_n(x) at the Ziv level `w`, from an enclosure of x > 0 with a positive lower end. `None` if
// there is no enclosure at this level.
//
// The ratio of the terms of the asymptotic series after the kth one is about (2k + n)(2k + n + 1) /
// (2 pi * y)^2. So if the digamma function needs at most M terms, y has to be 1 + n / (2M) times as
// large as for the digamma function. If n is much larger than M, the first terms are greater than
// those of the digamma function, and more terms are needed, but they still decrease fast after the
// Mth one.
//
// This is equivalent to `polygammaPosEncl` and `polyShift` from
// `AzBigExpFloat/PolygammaBracket.lean`, Azurite.
fn positive_encl(n: &Natural, x: &Bracket, w: u64, state: &LnGammaState) -> Option<Bracket> {
    let (threshold, prec) = threshold_and_precision(n, w);
    let terms = ln_gamma_terms(w, threshold.significant_bits());
    let target =
        Natural::from(threshold + 1) + Natural::from(threshold) * n / Natural::from(terms << 1);
    if x.0 >= target {
        return asymptotic_encl(prec, w, terms << 1, x, n, state);
    }
    let shift = target - Natural::rounding_from(&x.0, Floor).0;
    let (sum, is_complete) = power_sum_encl(prec, w, x, n, &shift);
    if is_complete {
        return Some(sum);
    }
    let y = encl_add(prec, x, &encl_exact(BigExponentFloat::from(shift)));
    Some(encl_add(
        prec,
        &sum,
        &asymptotic_encl(prec, w, terms << 1, &y, n, state)?,
    ))
}

// Enclosures of x + m and 1 - x - m, where -x is not an integer and m is the least integer that is
// greater than -x, and of 1 - x; and m
fn negative_arguments(target: &GammaTarget, prec: u64) -> ([Bracket; 3], Natural) {
    match target {
        GammaTarget::BigExponentFloat(x) => {
            let m = Integer::rounding_from(*x, Floor).0.unsigned_abs();
            let one = BigExponentFloat::ONE;
            let m_float = BigExponentFloat::from(&m);
            let one_minus_m = &one - &m_float;
            (
                [
                    (
                        x.add_prec_round_ref_ref(&m_float, prec, Floor).0,
                        x.add_prec_round_ref_ref(&m_float, prec, Ceiling).0,
                    ),
                    (
                        one_minus_m.sub_prec_round_ref_ref(x, prec, Floor).0,
                        one_minus_m.sub_prec_round_ref_ref(x, prec, Ceiling).0,
                    ),
                    (
                        one.sub_prec_round_ref_ref(x, prec, Floor).0,
                        one.sub_prec_round_ref_ref(x, prec, Ceiling).0,
                    ),
                ],
                m,
            )
        }
        GammaTarget::Rational(q) => {
            let m = (*q).floor().unsigned_abs();
            let u = *q + Rational::from(&m);
            (
                [u.clone(), Rational::ONE - u, Rational::ONE - *q].map(|q| {
                    (
                        BigExponentFloat::from_rational_prec_round_ref(&q, prec, Floor).0,
                        BigExponentFloat::from_rational_prec_round(q, prec, Ceiling).0,
                    )
                }),
                m,
            )
        }
    }
}

// psi_n(x) at the Ziv level `w`, where n > 0, and x is positive (if `pos` is set), or negative and
// not an integer. `None` if there is no enclosure at this level.
//
// If x < 0, let u = x + m and v = 1 - u, where m is an integer and 0 < u < 1. Then
//
// h_n(x) = h_n(u) - (-1)^n * (v^(-n - 1) + (v + 1)^(-n - 1) + ... + (v + m - 1)^(-n - 1)),
//
// which is used if m isn't large. The sum is h_n(v) - h_n(1 - x), which is used otherwise.
//
// This is equivalent to `polygammaEncl` and `polygammaNegEncl` from
// `AzBigExpFloat/PolygammaBracket.lean` and `polygammaRatEncl` and `polygammaRatNegEncl` from
// `AzBigExpFloat/PolygammaRatBracket.lean`, Azurite.
fn polygamma_encl(
    target: &GammaTarget,
    pos: bool,
    n: &Natural,
    w: u64,
    state: &LnGammaState,
) -> Option<Bracket> {
    let (threshold, prec) = threshold_and_precision(n, w);
    let h = if pos {
        let x = match target {
            GammaTarget::BigExponentFloat(x) => encl_exact((*x).clone()),
            GammaTarget::Rational(q) => (
                BigExponentFloat::from_rational_prec_round_ref(q, prec, Floor).0,
                BigExponentFloat::from_rational_prec_round_ref(q, prec, Ceiling).0,
            ),
        };
        positive_encl(n, &x, w, state)?
    } else {
        let ([u, v, one_minus_x], m) = negative_arguments(target, prec);
        let h_u = positive_encl(n, &u, w, state)?;
        let sum = if m <= threshold {
            power_sum_encl(prec, w, &v, n, &m).0
        } else {
            encl_sub(
                prec,
                &positive_encl(n, &v, w, state)?,
                &positive_encl(n, &one_minus_x, w, state)?,
            )
        };
        if n.even() {
            encl_sub(prec, &h_u, &sum)
        } else {
            encl_add(prec, &h_u, &sum)
        }
    };
    let factorial = floor_bracket(factorial_helper(n, prec, Floor).0, prec);
    let y = if h.0 > 0u32 {
        encl_mul(prec, &h, &factorial)
    } else if h.1 < 0u32 {
        encl_neg(&encl_mul(prec, &encl_neg(&h), &factorial))
    } else {
        return None;
    };
    Some(if n.even() { encl_neg(&y) } else { y })
}

crate_test_fn! {
    // The enclosure of psi_n(x) at the Ziv level `w`, where n > 0 and x is not 0 or a negative
    // integer
    polygamma_bracket(x: &BigExponentFloat, n: &Natural, w: u64) -> Option<Bracket> {
        let state = LnGammaState::new(false);
        polygamma_encl(&GammaTarget::BigExponentFloat(x), *x > 0u32, n, w, &state)
    }
}

crate_test_fn! {
    // The enclosure of psi_n(q) at the Ziv level `w`, where n > 0 and q is not 0 or a negative
    // integer
    polygamma_rational_bracket(q: &Rational, n: &Natural, w: u64) -> Option<Bracket> {
        let state = LnGammaState::new(false);
        polygamma_encl(&GammaTarget::Rational(q), *q > 0u32, n, w, &state)
    }
}

// psi_n(x), rounded to `prec` bits with `rm`, by Ziv's loop. If an enclosure has fewer than `prec`
// + 8 bits because of a cancellation, it is computed again with as many more as are missing.
//
// This is equivalent to `enclAccuracy`, `enclRefine`, and `polygammaEnclFor` from
// `AzBigExpFloat/PolygammaBracket.lean`, Azurite.
fn polygamma_loop(
    target: &GammaTarget,
    pos: bool,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    let state = LnGammaState::new(false);
    ziv_loop_certified_from(
        &|w| {
            let mut y = polygamma_encl(target, pos, n, w, &state);
            if let Some((lo, hi)) = &y
                && let Some(e) = hi.sub_prec_round_ref_ref(lo, 32, Ceiling).0.get_exponent()
            {
                let accuracy = lo.get_exponent().unwrap().min(hi.get_exponent().unwrap()) - e;
                let missing = Integer::from(prec + 8) - accuracy;
                if missing > 0u32 && missing <= w {
                    y = polygamma_encl(
                        target,
                        pos,
                        n,
                        w + u64::saturating_from(&missing) + 8,
                        &state,
                    );
                }
            }
            strict_bracket(y, w)
        },
        prec,
        rm,
        max(64, prec + 32),
    )
}

// psi_n(x), not yet rounded, if |x| is a power of 2 that is so small or so large that the leading
// term determines how the result is rounded. n is positive.
//
// - If |x| <= 1/4, h_n(x) = x^(-n - 1) + t, where 0 < t <= 2^(n + 2) * (n + 1). This is
//   `polygammaR_near_zero` from `Theory/Transcendental/PolygammaStirling.lean`, Azurite.
// - If x >= n, h_n(x) = x^-n / n * (1 + t), where 0 < t <= n / (2x) + n(n + 1) / (12x^2) < n / x.
//   These are the first terms of the asymptotic series.
fn unrounded_if_extreme(x: &BigExponentFloat, n: &Natural, prec: u64) -> Option<BigExponentFloat> {
    // Otherwise the leading term has more than `prec` + 1 bits, not counting trailing zeros, and
    // the result is only close to a number with few bits by accident.
    let m = u64::try_from(n).ok().filter(|&m| m <= prec + 64)?;
    if x.get_prec() != Some(1) {
        return None;
    }
    // |x| = 2^e
    let e = x.get_exponent().unwrap() - Integer::ONE;
    let n_integer = Integer::from(n);
    let (factorial, exponent, g, is_negative) = if e <= -2i32 {
        let k = &n_integer + Integer::ONE;
        (
            m,
            -&e * &k,
            Integer::from(n.significant_bits() + 2).add_mul(e + Integer::ONE, k),
            *x < 0u32 && n.even(),
        )
    } else if *x >= *n {
        (
            m - 1,
            -&e * &n_integer,
            Integer::from(n.significant_bits()) - e,
            false,
        )
    } else {
        return None;
    };
    let y = BigExponentFloat::from(Natural::factorial(factorial)) * power_of_2_integer(exponent);
    nudged(
        // The sign of psi_n is that of h_n if n is odd.
        if is_negative == n.even() { y } else { -y },
        is_negative,
        &g,
        prec,
    )
}

// psi_n(x), rounded to `prec` bits with `rm`. At the poles where both one-sided limits are
// infinity, it is infinity, and at the others NaN.
//
// This is equivalent to `polygammaPrecRound` from `AzBigExpFloat/Polygamma.lean`, Azurite, except
// that Ziv's loop has no fuel.
pub(crate) fn polygamma_helper(
    x: &BigExponentFloat,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    if *n == 0u32 {
        return digamma_helper(x, prec, rm);
    }
    match x {
        BigExponentFloat(Infinity { sign: true }) => (BigExponentFloat::ZERO, Equal),
        BigExponentFloat(NaN | Infinity { sign: false }) => (BigExponentFloat::NAN, Equal),
        BigExponentFloat(Zero) => polygamma_at_pole(n),
        BigExponentFloat(Finite { sign, .. }) => {
            if !sign && x.is_integer() {
                return polygamma_at_pole(n);
            }
            assert_ne!(rm, Exact, "Inexact polygamma function");
            if let Some(y) = unrounded_if_extreme(x, n, prec) {
                return y.round_to_prec_round(prec, rm);
            }
            if !sign && n.even() && (x << 1u32).is_integer() {
                let y = BigExponentFloat::ONE - x;
                return polygamma_loop(&GammaTarget::BigExponentFloat(&y), true, n, prec, rm);
            }
            polygamma_loop(&GammaTarget::BigExponentFloat(x), *sign, n, prec, rm)
        }
    }
}

// psi_n at 0 and the negative integers, where n > 0
fn polygamma_at_pole(n: &Natural) -> (BigExponentFloat, Ordering) {
    (
        if n.odd() {
            BigExponentFloat::INFINITY
        } else {
            BigExponentFloat::NAN
        },
        Equal,
    )
}

// psi_n(q) for a `Rational` q, rounded to `prec` bits with `rm`. See `polygamma_helper`.
//
// This is equivalent to `polygammaRatPrecRound` from `AzBigExpFloat/PolygammaRat.lean`, Azurite,
// except that Ziv's loop has no fuel.
pub(crate) fn polygamma_rational_helper(
    q: &Rational,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    if *n == 0u32 {
        digamma_rational_helper(q, prec, rm)
    } else if let Ok(x) = BigExponentFloat::try_from(q) {
        polygamma_helper(&x, n, prec, rm)
    } else {
        assert_ne!(rm, Exact, "Inexact polygamma function");
        polygamma_loop(&GammaTarget::Rational(q), *q > 0u32, n, prec, rm)
    }
}

impl BigExponentFloat {
    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`BigExponentFloat`] $x$, where $n$ is
    /// a [`Natural`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`BigExponentFloat`] and the [`Natural`] are both taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// The polygamma function $\psi^{(n)}(x)$ is the $n$th derivative of the digamma function
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$. If $n>0$,
    /// $$
    /// \psi^{(n)}(x) = (-1)^{n+1}n!\sum_{j=0}^\infty\frac{1}{(x+j)^{n+1}}.
    /// $$
    /// It has poles at $0, -1, -2, \ldots$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},n,p,m)=\text{NaN}$
    /// - $f(\infty,0,p,m)=\infty$, and $f(\infty,n,p,m)=0$ if $n>0$
    /// - $f(-\infty,n,p,m)=\text{NaN}$
    /// - $f(0,n,p,m)=\infty$ if $n$ is odd, and $\text{NaN}$ if $n$ is even
    /// - $f(x,n,p,m)=\infty$ if $x$ is a negative integer and $n$ is odd, and $\text{NaN}$ if $x$
    ///   is a negative integer and $n$ is even
    ///
    /// The time that this function takes depends on the number of bits of $n$, but not otherwise on
    /// how large $n$ is.
    ///
    /// The result is correctly rounded. Finding it takes $\psi^{(n)}(x)$ not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. Nothing suggests that
    /// this ever fails, but it has only been proven for some $x$, such as the positive integers and
    /// the half-integers if $n>0$; and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`BigExponentFloat::polygamma_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.clone().polygamma_prec_round(n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "-0.12");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().polygamma_prec_round(n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "-0.12268484");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_round(n, 20, Nearest);
    /// assert_eq!(y.to_string(), "-0.1226850");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_prec_round(self, n: Natural, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        polygamma_helper(&self, &n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`BigExponentFloat`] $x$, where $n$ is
    /// a [`Natural`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`BigExponentFloat`] is taken by value and the [`Natural`] by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_prec_round`] for the definition of the polygamma function
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_prec_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.clone().polygamma_prec_round_val_ref(&n, 5, Floor);
    /// assert_eq!(y.to_string(), "-0.12");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().polygamma_prec_round_val_ref(&n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "-0.12268484");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_round_val_ref(&n, 20, Nearest);
    /// assert_eq!(y.to_string(), "-0.1226850");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn polygamma_prec_round_val_ref(
        self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_helper(&self, n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`BigExponentFloat`] $x$, where $n$ is
    /// a [`Natural`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`BigExponentFloat`] is taken by reference and the [`Natural`] by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_prec_round`] for the definition of the polygamma function
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_prec_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.polygamma_prec_round_ref_val(n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "-0.12");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.polygamma_prec_round_ref_val(n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "-0.12268484");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_round_ref_val(n, 20, Nearest);
    /// assert_eq!(y.to_string(), "-0.1226850");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_prec_round_ref_val(
        &self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_helper(self, &n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`BigExponentFloat`] $x$, where $n$ is
    /// a [`Natural`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`BigExponentFloat`] and the [`Natural`] are both taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_prec_round`] for the definition of the polygamma function
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_prec_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.polygamma_prec_round_ref_ref(&n, 5, Floor);
    /// assert_eq!(y.to_string(), "-0.12");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.polygamma_prec_round_ref_ref(&n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "-0.12268484");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_round_ref_ref(&n, 20, Nearest);
    /// assert_eq!(y.to_string(), "-0.1226850");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn polygamma_prec_round_ref_ref(
        &self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_helper(self, n, prec, rm)
    }

    /// Replaces a [`BigExponentFloat`] $x$ with the polygamma function $\psi^{(n)}(x)$, where $n$
    /// is a [`Natural`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`Natural`] is taken by value. An [`Ordering`] is returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value. Although
    /// `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function sets the
    /// [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_prec_round`] for the definition of the polygamma function
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::TWO;
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_round_assign(n.clone(), 5, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.12");
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(
    ///     x.polygamma_prec_round_assign(n.clone(), 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "-0.12268484");
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_round_assign(n, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "-0.1226850");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_prec_round_assign(
        &mut self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (y, o) = polygamma_helper(self, &n, prec, rm);
        *self = y;
        o
    }

    /// Replaces a [`BigExponentFloat`] $x$ with the polygamma function $\psi^{(n)}(x)$, where $n$
    /// is a [`Natural`], rounding the result to the specified precision and with the specified
    /// rounding mode. The [`Natural`] is taken by reference. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_prec_round`] for the definition of the polygamma function
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_prec_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::TWO;
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_round_assign_ref(&n, 5, Floor), Less);
    /// assert_eq!(x.to_string(), "-0.12");
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_round_assign_ref(&n, 20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-0.12268484");
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_round_assign_ref(&n, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "-0.1226850");
    /// ```
    #[inline]
    pub fn polygamma_prec_round_assign_ref(
        &mut self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (y, o) = polygamma_helper(self, n, prec, rm);
        *self = y;
        o
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`BigExponentFloat`] $x$, where $n$ is
    /// a [`Natural`], rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] and the [`Natural`] are both taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_prec_round`] for the definition of the polygamma function
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.clone().polygamma_prec(n.clone(), 5);
    /// assert_eq!(y.to_string(), "-0.121");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec(n, 20);
    /// assert_eq!(y.to_string(), "-0.1226850");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_prec(self, n: Natural, prec: u64) -> (Self, Ordering) {
        polygamma_helper(&self, &n, prec, Nearest)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`BigExponentFloat`] $x$, where $n$ is
    /// a [`Natural`], rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] is taken by value and the [`Natural`] by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_prec_round`] for the definition of the polygamma function
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.clone().polygamma_prec_val_ref(&n, 5);
    /// assert_eq!(y.to_string(), "-0.121");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_val_ref(&n, 20);
    /// assert_eq!(y.to_string(), "-0.1226850");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn polygamma_prec_val_ref(self, n: &Natural, prec: u64) -> (Self, Ordering) {
        polygamma_helper(&self, n, prec, Nearest)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`BigExponentFloat`] $x$, where $n$ is
    /// a [`Natural`], rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] is taken by reference and the [`Natural`] by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_prec_round`] for the definition of the polygamma function
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.polygamma_prec_ref_val(n.clone(), 5);
    /// assert_eq!(y.to_string(), "-0.121");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_ref_val(n, 20);
    /// assert_eq!(y.to_string(), "-0.1226850");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_prec_ref_val(&self, n: Natural, prec: u64) -> (Self, Ordering) {
        polygamma_helper(self, &n, prec, Nearest)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`BigExponentFloat`] $x$, where $n$ is
    /// a [`Natural`], rounding the result to the nearest value of the specified precision. The
    /// [`BigExponentFloat`] and the [`Natural`] are both taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_prec_round`] for the definition of the polygamma function
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("3.3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = x.polygamma_prec_ref_ref(&n, 5);
    /// assert_eq!(y.to_string(), "-0.121");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.polygamma_prec_ref_ref(&n, 20);
    /// assert_eq!(y.to_string(), "-0.1226850");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn polygamma_prec_ref_ref(&self, n: &Natural, prec: u64) -> (Self, Ordering) {
        polygamma_helper(self, n, prec, Nearest)
    }

    /// Replaces a [`BigExponentFloat`] $x$ with the polygamma function $\psi^{(n)}(x)$, where $n$
    /// is a [`Natural`], rounding the result to the nearest value of the specified precision. The
    /// [`Natural`] is taken by value. An [`Ordering`] is returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value. Although `NaN`s are not
    /// comparable to any [`BigExponentFloat`], whenever this function sets the [`BigExponentFloat`]
    /// to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_prec_round`] for the definition of the polygamma function
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::TWO;
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_assign(n.clone(), 5), Greater);
    /// assert_eq!(x.to_string(), "-0.121");
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_assign(n, 20), Less);
    /// assert_eq!(x.to_string(), "-0.1226850");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_prec_assign(&mut self, n: Natural, prec: u64) -> Ordering {
        let (y, o) = polygamma_helper(self, &n, prec, Nearest);
        *self = y;
        o
    }

    /// Replaces a [`BigExponentFloat`] $x$ with the polygamma function $\psi^{(n)}(x)$, where $n$
    /// is a [`Natural`], rounding the result to the nearest value of the specified precision. The
    /// [`Natural`] is taken by reference. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`BigExponentFloat`], whenever this function sets the
    /// [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to
    ///   be 0.
    /// - If $\psi^{(n)}(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_prec_round`] for the definition of the polygamma function
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_prec_round_assign_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, self.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::TWO;
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_assign_ref(&n, 5), Greater);
    /// assert_eq!(x.to_string(), "-0.121");
    ///
    /// let mut x = BigExponentFloat::from_str("3.3").unwrap();
    /// assert_eq!(x.polygamma_prec_assign_ref(&n, 20), Less);
    /// assert_eq!(x.to_string(), "-0.1226850");
    /// ```
    #[inline]
    pub fn polygamma_prec_assign_ref(&mut self, n: &Natural, prec: u64) -> Ordering {
        let (y, o) = polygamma_helper(self, n, prec, Nearest);
        *self = y;
        o
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode, and returning the result as a [`BigExponentFloat`]. The [`Rational`] and the
    /// [`Natural`] are both taken by value. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// The polygamma function $\psi^{(n)}(x)$ is the $n$th derivative of the digamma function
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$. If $n>0$,
    /// $$
    /// \psi^{(n)}(x) = (-1)^{n+1}n!\sum_{j=0}^\infty\frac{1}{(x+j)^{n+1}}.
    /// $$
    /// It has poles at $0, -1, -2, \ldots$.
    ///
    /// Special cases:
    /// - $f(0,n,p,m)=\infty$ if $n$ is odd, and $\text{NaN}$ if $n$ is even
    /// - $f(x,n,p,m)=\infty$ if $x$ is a negative integer and $n$ is odd, and $\text{NaN}$ if $x$
    ///   is a negative integer and $n$ is even
    ///
    /// The time that this function takes depends on the number of bits of $n$, but not otherwise on
    /// how large $n$ is.
    ///
    /// The result is correctly rounded. Finding it takes $\psi^{(n)}(x)$ not to be a rounding
    /// boundary, which is a number with at most `prec + 1` significant bits. Nothing suggests that
    /// this ever fails, but it has only been proven for some $x$, such as the positive integers and
    /// the half-integers if $n>0$; and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) =
    ///     BigExponentFloat::polygamma_rational_prec_round(x.clone(), n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "46.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::polygamma_rational_prec_round(x.clone(), n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec_round(x, n, 20, Nearest);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_rational_prec_round(
        x: Rational,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_rational_helper(&x, &n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode, and returning the result as a [`BigExponentFloat`]. The [`Rational`] is taken by value
    /// and the [`Natural`] by reference. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_rational_prec_round`] for the definition of the polygamma
    /// function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_rational_prec_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) =
    ///     BigExponentFloat::polygamma_rational_prec_round_val_ref(x.clone(), &n, 5, Floor);
    /// assert_eq!(y.to_string(), "46.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::polygamma_rational_prec_round_val_ref(x.clone(), &n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec_round_val_ref(x, &n, 20, Nearest);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_rational_prec_round_val_ref(
        x: Rational,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_rational_helper(&x, n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode, and returning the result as a [`BigExponentFloat`]. The [`Rational`] is taken by
    /// reference and the [`Natural`] by value. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_rational_prec_round`] for the definition of the polygamma
    /// function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_rational_prec_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) =
    ///     BigExponentFloat::polygamma_rational_prec_round_ref_val(&x, n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "46.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::polygamma_rational_prec_round_ref_val(&x, n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec_round_ref_val(&x, n, 20, Nearest);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_rational_prec_round_ref_val(
        x: &Rational,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_rational_helper(x, &n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode, and returning the result as a [`BigExponentFloat`]. The [`Rational`] and the
    /// [`Natural`] are both taken by reference. An [`Ordering`] is also returned, indicating
    /// whether the rounded value is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p+1}$.
    /// - If $\psi^{(n)}(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_rational_prec_round`] for the definition of the polygamma
    /// function and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_rational_prec_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with the specified precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec_round_ref_ref(&x, &n, 5, Floor);
    /// assert_eq!(y.to_string(), "46.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec_round_ref_ref(&x, &n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec_round_ref_ref(&x, &n, 20, Nearest);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn polygamma_rational_prec_round_ref_ref(
        x: &Rational,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        polygamma_rational_helper(x, n, prec, rm)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision, and
    /// returning the result as a [`BigExponentFloat`]. The [`Rational`] and the [`Natural`] are
    /// both taken by value. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_rational_prec_round`] for the definition of the polygamma
    /// function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec(x.clone(), n.clone(), 5);
    /// assert_eq!(y.to_string(), "48.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec(x, n, 20);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_rational_prec(x: Rational, n: Natural, prec: u64) -> (Self, Ordering) {
        polygamma_rational_helper(&x, &n, prec, Nearest)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision, and
    /// returning the result as a [`BigExponentFloat`]. The [`Rational`] is taken by value and the
    /// [`Natural`] by reference. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_rational_prec_round`] for the definition of the polygamma
    /// function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_rational_prec_round_val_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec_val_ref(x.clone(), &n, 5);
    /// assert_eq!(y.to_string(), "48.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec_val_ref(x, &n, 20);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_rational_prec_val_ref(
        x: Rational,
        n: &Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        polygamma_rational_helper(&x, n, prec, Nearest)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision, and
    /// returning the result as a [`BigExponentFloat`]. The [`Rational`] is taken by reference and
    /// the [`Natural`] by value. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_rational_prec_round`] for the definition of the polygamma
    /// function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_rational_prec_round_ref_val`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec_ref_val(&x, n.clone(), 5);
    /// assert_eq!(y.to_string(), "48.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec_ref_val(&x, n, 20);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn polygamma_rational_prec_ref_val(
        x: &Rational,
        n: Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        polygamma_rational_helper(x, &n, prec, Nearest)
    }

    /// Computes the polygamma function $\psi^{(n)}(x)$ of a [`Rational`] $x$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision, and
    /// returning the result as a [`BigExponentFloat`]. The [`Rational`] and the [`Natural`] are
    /// both taken by reference. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than, equal to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = \psi^{(n)}(x)+\varepsilon.
    /// $$
    /// - If $\psi^{(n)}(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi^{(n)}(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi^{(n)}(x)|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::polygamma_rational_prec_round`] for the definition of the polygamma
    /// function and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::polygamma_rational_prec_round_ref_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `max(prec, x.significant_bits(),
    /// n.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::basic::traits::Two;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::TWO;
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec_ref_ref(&x, &n, 5);
    /// assert_eq!(y.to_string(), "48.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::polygamma_rational_prec_ref_ref(&x, &n, 20);
    /// assert_eq!(y.to_string(), "47.670349");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn polygamma_rational_prec_ref_ref(
        x: &Rational,
        n: &Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        polygamma_rational_helper(x, n, prec, Nearest)
    }
}
