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
use crate::big_exponent_float::bracket::{
    Bracket, ZIV_GUARD_BITS, cos_sin_encl, encl_add, encl_div, encl_exact, encl_mul, encl_round,
    encl_sub, greater, next_term_prec, pi_encl, strict_bracket, ziv_loop_certified_from,
};
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::gamma::{
    GammaTarget, LnGammaState, digamma_shift_threshold, gamma_rational_is_tiny,
    gamma_rational_tiny, gamma_tiny, ln_gamma_terms, ln_of_encl,
};
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use core::mem::swap;
use malachite_base::num::arithmetic::traits::{Parity, SaturatingAddAssign};
use malachite_base::num::basic::traits::{
    Infinity as InfinityTrait, NaN as NaNTrait, One, Zero as ZeroTrait,
};
use malachite_base::num::conversion::traits::{IsInteger, RoundingFrom, SaturatingFrom};
use malachite_base::num::exponential::traits::CeilingLogBase2;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_q::Rational;

// Whether the derivative of the gamma function at x, which is finite, nonzero, and not a negative
// integer, is negative.
//
// The derivative is Gamma(x)psi(x), where psi is the digamma function, which has a single positive
// zero, close to 1.46.
//
// It isn't known whether psi(x) can be 0 if x is a `BigExponentFloat`. If there were such an x,
// this would not terminate.
pub(crate) fn is_gamma_decreasing(x: &BigExponentFloat) -> bool {
    let is_positive = *x > 0u32;
    if is_positive {
        if *x < 1.4375f64 {
            return true;
        } else if *x > 1.5f64 {
            return false;
        }
    }
    let target = GammaTarget::BigExponentFloat(x);
    let state = LnGammaState::new(false);
    let gamma_is_negative = !is_positive && Integer::rounding_from(x, Floor).0.odd();
    let mut w = 32;
    loop {
        let sign = digamma_encl(&target, is_positive, w, &state).and_then(|(lo, hi)| {
            if lo > 0u32 {
                Some(Greater)
            } else if hi < 0u32 {
                Some(Less)
            } else {
                None
            }
        });
        if let Some(o) = sign {
            return (o == Less) != gamma_is_negative;
        }
        w <<= 1;
    }
}

// The enclosure of psi(y) for y > 0 from an enclosure `y` of y with a positive lower end, using at
// most `terms` terms of the series
//
// psi(y) = ln y - 1 / (2y) - c_1 / y^2 + c_2 / y^4 - c_3 / y^6 + ...,
//
// where c_k = (2k - 1) * a_k, and the a_k are the coefficients of Stirling's series, of which this
// is the derivative. The remainder is between 0 and the first term that is left out. The series is
// ended by a term that is at most 2^-(`w` + 16), or by the last one.
//
// This is equivalent to `psiTermEncl`, `psiSumLoop`, and `digammaStirlingEncl` from
// `AzBigExpFloat/DigammaBracket.lean`, Azurite.
fn digamma_stirling_encl(
    prec: u64,
    w: u64,
    terms: u64,
    y: &Bracket,
    state: &LnGammaState,
) -> Bracket {
    let inverse = encl_div(prec, &encl_exact(BigExponentFloat::ONE), y);
    let inverse_square = encl_mul(prec, &inverse, &inverse);
    let tolerance = power_of_2_integer(-Integer::from(w + 16));
    // The sum of the series, without the first two terms and with the opposite signs
    let mut sum = (BigExponentFloat::ZERO, BigExponentFloat::ZERO);
    let mut power = inverse_square.clone();
    let mut term_prec = prec;
    let mut k = 1u64;
    loop {
        let odd = encl_exact(BigExponentFloat::from((k << 1) - 1));
        let c = encl_mul(term_prec, &state.stirling_coefficient(k, term_prec), &odd);
        let term = encl_mul(term_prec, &c, &power);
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
        term_prec = next_term_prec(prec, &term.1);
        power = encl_mul(term_prec, &power, &encl_round(term_prec, &inverse_square));
        k += 1;
    }
    let half_inverse = (inverse.0 >> 1u32, inverse.1 >> 1u32);
    encl_sub(
        prec,
        &encl_sub(prec, &ln_of_encl(y, prec), &half_inverse),
        &sum,
    )
}

// The enclosure of 1 / x + 1 / (x + 1) + ... + 1 / (x + n - 1) from an enclosure `x` = [a, b] of x
// > 0, with a > 0. Every quotient is only computed once, rounded down, for the upper end b. Two
// consecutive terms need one division: 1 / y + 1 / (y + 1) = (2y + 1) / (y(y + 1)). Every quotient
// is a lower bound for its terms, and they are at most (b / a) * ((1 + u) / (1 - u))^3 times as
// large, where u = 2^(1 - `prec`). So the upper end is the sum of the quotients, rounded up, times
// an upper bound for (b / a) * (1 + 2^(6 - `prec`)).
//
// This is equivalent to `harmonicLoop` and `harmonicEncl` from `AzBigExpFloat/DigammaBracket.lean`,
// Azurite.
fn harmonic_encl(prec: u64, (a, b): &Bracket, n: u64) -> Bracket {
    let mut lo = BigExponentFloat::ZERO;
    let mut hi = BigExponentFloat::ZERO;
    for i in (0..n).step_by(2) {
        let y = b
            .add_prec_round_ref_val(BigExponentFloat::from(i), prec, Ceiling)
            .0;
        let q = if i + 1 == n {
            y.reciprocal_prec_round(prec, Floor).0
        } else {
            let numerator = y
                .add_prec_round_ref_val(BigExponentFloat::ONE, prec, Floor)
                .0
                .add_prec_round_val_ref(&y, prec, Floor)
                .0;
            let denominator = y
                .add_prec_round_ref_val(BigExponentFloat::ONE, prec, Ceiling)
                .0
                .mul_prec_round(y, prec, Ceiling)
                .0;
            numerator.div_prec_round(denominator, prec, Floor).0
        };
        lo.add_prec_round_assign_ref(&q, prec, Floor);
        hi.add_prec_round_assign(q, prec, Ceiling);
    }
    let factor = BigExponentFloat::ONE
        .add_prec_round(
            power_of_2_integer(const { Integer::const_from_unsigned(6) } - Integer::from(prec)),
            prec,
            Ceiling,
        )
        .0
        .mul_prec_round(b.div_prec_round_ref_ref(a, prec, Ceiling).0, prec, Ceiling)
        .0;
    hi.mul_prec_round_assign(factor, prec, Ceiling);
    (lo, hi)
}

// The enclosure of psi(x) at Ziv level `w` from an enclosure `x` of x > 0, with a positive lower
// end: psi(x) = psi(x + n) - (1 / x + 1 / (x + 1) + ... + 1 / (x + n - 1)), where n is so large
// that the series for psi(x + n) converges fast.
//
// This is equivalent to `digammaPosEncl` from `AzBigExpFloat/DigammaBracket.lean`, Azurite, except
// that the threshold need not be a power of 2.
fn digamma_positive_encl(x: &Bracket, w: u64, state: &LnGammaState) -> Bracket {
    let threshold = digamma_shift_threshold(w);
    let prec = w + (threshold.ceiling_log_base_2() << 1) + (u64::from(w.ilog2()) << 1) + 8;
    // x < 2^e
    let e = u64::saturating_from(x.1.get_exponent().unwrap());
    let terms = ln_gamma_terms(w, max(threshold.significant_bits(), e));
    if x.0 >= threshold {
        return digamma_stirling_encl(prec, w, terms, x, state);
    }
    let shift = threshold - u64::rounding_from(&x.0, Floor).0;
    let y = encl_add(prec, x, &encl_exact(BigExponentFloat::from(shift)));
    encl_sub(
        prec,
        &digamma_stirling_encl(prec, w, terms, &y, state),
        &harmonic_encl(prec, x, shift),
    )
}

// The enclosure of pi * cot(pi * r) from an enclosure `r` of r, where 0 < r <= 1/2, with a positive
// lower end. `None` if the enclosure is too wide.
//
// This is equivalent to `digammaCot` from `AzBigExpFloat/DigammaBracket.lean`, Azurite, except that
// the error is relative.
fn pi_cot_pi_encl(prec: u64, r: &Bracket) -> Option<Bracket> {
    let pi = pi_encl(prec);
    let y = encl_mul(prec, r, &pi);
    let [c, s] = if y.1 <= 1u32 {
        cos_sin_encl(prec, &y)?
    } else {
        // cos y = sin(pi / 2 - y)
        let half_pi = (&pi.0 >> 1u32, &pi.1 >> 1u32);
        let [s, c] = cos_sin_encl(prec, &encl_sub(prec, &half_pi, &y))?;
        [c, s]
    };
    // The cosine isn't negative.
    let c = (greater(c.0, BigExponentFloat::ZERO), c.1);
    Some(encl_div(prec, &encl_mul(prec, &c, &pi), &s))
}

// The enclosure of psi(x) at Ziv level `w`, where x is positive (if `pos` is set), or negative and
// not an integer. `None` if there is no enclosure at this level.
//
// If x < 0, let k be an integer nearest to x, and r = x - k. By the reflection formula, psi(x) =
// psi(1 - x) - pi * cot(pi * x), and cot(pi * x) = cot(pi * r).
//
// This is equivalent to `digammaReflect`, `digammaNegEncl`, and `digammaEncl` from
// `AzBigExpFloat/DigammaBracket.lean` and `digammaRatFrac` and `digammaRatEncl` from
// `AzBigExpFloat/DigammaRat.lean`, Azurite.
pub(crate) fn digamma_encl(
    target: &GammaTarget,
    pos: bool,
    w: u64,
    state: &LnGammaState,
) -> Option<Bracket> {
    let y = digamma_positive_encl(&target.shifted_encl(pos, w), w, state);
    if pos {
        return Some(y);
    }
    let prec = w + 16;
    let (is_negative, _, r) = target.fractional_encl(prec);
    let cot = pi_cot_pi_encl(prec, &r)?;
    Some(if is_negative {
        encl_add(prec, &y, &cot)
    } else {
        encl_sub(prec, &y, &cot)
    })
}

crate_test_fn! {
    // The enclosure of psi(x) at Ziv level `w`, where x is not 0 or a negative integer.
    digamma_bracket(x: &BigExponentFloat, w: u64) -> Option<Bracket> {
        let state = LnGammaState::new(false);
        digamma_encl(&GammaTarget::BigExponentFloat(x), *x > 0u32, w, &state)
    }
}

crate_test_fn! {
    // The enclosure of psi(q) at Ziv level `w`, where q is not 0 or a negative integer.
    digamma_rational_bracket(q: &Rational, w: u64) -> Option<Bracket> {
        let state = LnGammaState::new(false);
        digamma_encl(&GammaTarget::Rational(q), *q > 0u32, w, &state)
    }
}

// psi(x), rounded to `prec` bits with `rm`, by Ziv's loop, whose first level is `start`
fn digamma_loop(
    target: &GammaTarget,
    pos: bool,
    prec: u64,
    rm: RoundingMode,
    start: u64,
) -> (BigExponentFloat, Ordering) {
    let state = LnGammaState::new(false);
    ziv_loop_certified_from(
        &|w| strict_bracket(digamma_encl(target, pos, w, &state), w),
        prec,
        rm,
        start,
    )
}

// psi(x), rounded to `prec` bits with `rm`.
//
// If x is tiny, -psi(x) is in (1 / x, 1 / x + 2). This is the same interval that `gamma_tiny` uses
// for -Gamma(-x).
//
// This is equivalent to `digammaPrecRound` from `AzBigExpFloat/Digamma.lean` and `digammaTiny?`
// from `AzBigExpFloat/DigammaBracket.lean`, Azurite, except that Ziv's loop has no fuel.
pub(crate) fn digamma_helper(
    x: &BigExponentFloat,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    match x {
        BigExponentFloat(Infinity { sign: true }) => (BigExponentFloat::INFINITY, Equal),
        BigExponentFloat(NaN | Infinity { sign: false } | Zero) => (BigExponentFloat::NAN, Equal),
        BigExponentFloat(Finite {
            sign,
            exponent,
            significand,
        }) => {
            if !sign && x.is_integer() {
                return (BigExponentFloat::NAN, Equal);
            }
            assert_ne!(rm, Exact, "Inexact digamma function");
            if *exponent <= -Integer::from(prec + ZIV_GUARD_BITS + 8)
                && let Some(r) = gamma_tiny(&-x, significand_prec(significand), prec, rm)
            {
                return r;
            }
            digamma_loop(
                &GammaTarget::BigExponentFloat(x),
                *sign,
                prec,
                rm,
                max(64, prec + 32),
            )
        }
    }
}

// psi(q) for a `Rational` q, rounded to `prec` bits with `rm`. See `digamma_helper`.
//
// This is equivalent to `digammaRatPrecRound`, `digammaRatTiny?`, and `digammaRatStart` from
// `AzBigExpFloat/DigammaRat.lean`, Azurite, except that Ziv's loop has no fuel.
pub(crate) fn digamma_rational_helper(
    q: &Rational,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    let pos = *q > 0u32;
    if !pos && q.is_integer() {
        return (BigExponentFloat::NAN, Equal);
    }
    assert_ne!(rm, Exact, "Inexact digamma function");
    let e = Integer::from(q.floor_log_base_2_abs()) + Integer::ONE;
    let mut start = max(64, prec + 32);
    if gamma_rational_is_tiny(&e, prec) {
        if let Some(r) = gamma_rational_tiny(false, &-q, prec, rm) {
            return r;
        }
        // The value has to be known to about |e| bits beyond the precision.
        start.saturating_add_assign(u64::saturating_from(&-e));
    }
    digamma_loop(&GammaTarget::Rational(q), pos, prec, rm, start)
}

impl BigExponentFloat {
    /// Computes $\psi(x)$, the digamma function, of a [`BigExponentFloat`], rounding the result to
    /// the specified precision and with the specified rounding mode. The [`BigExponentFloat`] is
    /// taken by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than, equal to, or greater than the exact value. Although `NaN`s are not comparable to
    /// any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p,m)=\text{NaN}$
    /// - $f(\infty,p,m)=\infty$
    /// - $f(-\infty,p,m)=\text{NaN}$
    /// - $f(x,p,m)=\text{NaN}$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::digamma_prec_round), this function never
    /// overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`BigExponentFloat::digamma_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is  `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_round(5, Floor);
    /// assert_eq!(y.to_string(), "-2.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_round(5, Ceiling);
    /// assert_eq!(y.to_string(), "-1.94");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_round(5, Nearest);
    /// assert_eq!(y.to_string(), "-1.94");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_round(20, Floor);
    /// assert_eq!(y.to_string(), "-1.9635105");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_round(20, Ceiling);
    /// assert_eq!(y.to_string(), "-1.963509");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_round(20, Nearest);
    /// assert_eq!(y.to_string(), "-1.9635105");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_prec_round(self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        digamma_helper(&self, prec, rm)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`BigExponentFloat`], rounding the result to
    /// the specified precision and with the specified rounding mode. The [`BigExponentFloat`] is
    /// taken by reference. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value. Although `NaN`s are not comparable
    /// to any [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p,m)=\text{NaN}$
    /// - $f(\infty,p,m)=\infty$
    /// - $f(-\infty,p,m)=\text{NaN}$
    /// - $f(x,p,m)=\text{NaN}$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::digamma_prec_round), this function never
    /// overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`BigExponentFloat::digamma_prec_ref`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is  `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_round_ref(5, Floor);
    /// assert_eq!(y.to_string(), "-2.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_round_ref(5, Ceiling);
    /// assert_eq!(y.to_string(), "-1.94");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_round_ref(5, Nearest);
    /// assert_eq!(y.to_string(), "-1.94");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_round_ref(20, Floor);
    /// assert_eq!(y.to_string(), "-1.9635105");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_round_ref(20, Ceiling);
    /// assert_eq!(y.to_string(), "-1.963509");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_round_ref(20, Nearest);
    /// assert_eq!(y.to_string(), "-1.9635105");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        digamma_helper(self, prec, rm)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`BigExponentFloat`] in place, rounding the
    /// result to the specified precision and with the specified rounding mode. An [`Ordering`] is
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$.
    ///
    /// See the [`BigExponentFloat::digamma_prec_round`] documentation for information on special
    /// cases, running time, and termination.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::digamma_prec_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is  `max(prec,
    /// self.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::OneHalf;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.digamma_prec_round_assign(5, Floor), Less);
    /// assert_eq!(x.to_string(), "-2.0");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.digamma_prec_round_assign(5, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-1.94");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.digamma_prec_round_assign(5, Nearest), Greater);
    /// assert_eq!(x.to_string(), "-1.94");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.digamma_prec_round_assign(20, Floor), Less);
    /// assert_eq!(x.to_string(), "-1.9635105");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.digamma_prec_round_assign(20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "-1.963509");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.digamma_prec_round_assign(20, Nearest), Less);
    /// assert_eq!(x.to_string(), "-1.9635105");
    /// ```
    #[inline]
    pub fn digamma_prec_round_assign(&mut self, prec: u64, rm: RoundingMode) -> Ordering {
        let (mut g, o) = digamma_helper(self, prec, rm);
        swap(self, &mut g);
        o
    }

    /// Computes $\psi(x)$, the digamma function, of a [`BigExponentFloat`], rounding the result to
    /// the nearest value of the specified precision. The [`BigExponentFloat`] is taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p)=\text{NaN}$
    /// - $f(\infty,p)=\infty$
    /// - $f(-\infty,p)=\text{NaN}$
    /// - $f(x,p)=\text{NaN}$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::digamma_prec_round), this function never
    /// overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::digamma_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is  `max(prec,
    /// self.significant_bits())`.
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
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec(5);
    /// assert_eq!(y.to_string(), "-1.94");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec(20);
    /// assert_eq!(y.to_string(), "-1.9635105");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::from(1.0e9).digamma_prec(20);
    /// assert_eq!(y.to_string(), "20.72327");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn digamma_prec(self, prec: u64) -> (Self, Ordering) {
        self.digamma_prec_round(prec, Nearest)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`BigExponentFloat`], rounding the result to
    /// the nearest value of the specified precision. The [`BigExponentFloat`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(\text{NaN},p)=\text{NaN}$
    /// - $f(\infty,p)=\infty$
    /// - $f(-\infty,p)=\text{NaN}$
    /// - $f(x,p)=\text{NaN}$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::digamma_prec_round), this function never
    /// overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::digamma_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is  `max(prec,
    /// self.significant_bits())`.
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
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_ref(5);
    /// assert_eq!(y.to_string(), "-1.94");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::ONE_HALF.digamma_prec_ref(20);
    /// assert_eq!(y.to_string(), "-1.9635105");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::from(1.0e9).digamma_prec_ref(20);
    /// assert_eq!(y.to_string(), "20.72327");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn digamma_prec_ref(&self, prec: u64) -> (Self, Ordering) {
        self.digamma_prec_round_ref(prec, Nearest)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`BigExponentFloat`] in place, rounding the
    /// result to the nearest value of the specified precision. An [`Ordering`] is returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function sets the [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// x \gets \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$.
    ///
    /// See the [`BigExponentFloat::digamma_prec_round`] documentation for information on special
    /// cases, running time, and termination.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::digamma_prec_round_assign`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is  `max(prec,
    /// self.significant_bits())`.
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
    /// assert_eq!(x.digamma_prec_assign(5), Greater);
    /// assert_eq!(x.to_string(), "-1.94");
    ///
    /// let mut x = BigExponentFloat::ONE_HALF;
    /// assert_eq!(x.digamma_prec_assign(20), Less);
    /// assert_eq!(x.to_string(), "-1.9635105");
    ///
    /// let mut x = BigExponentFloat::from(1.0e9);
    /// assert_eq!(x.digamma_prec_assign(20), Greater);
    /// assert_eq!(x.to_string(), "20.72327");
    /// ```
    #[inline]
    pub fn digamma_prec_assign(&mut self, prec: u64) -> Ordering {
        self.digamma_prec_round_assign(prec, Nearest)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Rational`], rounding the result to the
    /// specified precision and with the specified rounding mode and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] is taken by value. An [`Ordering`] is also returned,
    /// indicating whether the rounded value is less than, equal to, or greater than the exact
    /// value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(x,p,m)=\text{NaN}$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::digamma_rational_prec_round), this function
    /// never overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::digamma_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Floor,
    /// );
    /// assert_eq!(y.to_string(), "-3.25");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "-3.12");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Nearest,
    /// );
    /// assert_eq!(y.to_string(), "-3.12");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(y.to_string(), "-3.132034");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "-3.1320305");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec_round(
    ///     Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(y.to_string(), "-3.132034");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn digamma_rational_prec_round(
        x: Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        digamma_rational_helper(&x, prec, rm)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Rational`], rounding the result to the
    /// specified precision and with the specified rounding mode and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] is taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p+1}$.
    /// - If $\psi(x)$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\psi(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(x,p,m)=\text{NaN}$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::digamma_rational_prec_round), this function
    /// never overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::digamma_rational_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n^3 \log n)$
    ///
    /// $M(n) = O(n^2 \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is `max(prec, x.significant_bits())`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` and the result is finite.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Floor,
    /// );
    /// assert_eq!(y.to_string(), "-3.25");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "-3.12");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     5,
    ///     Nearest,
    /// );
    /// assert_eq!(y.to_string(), "-3.12");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Floor,
    /// );
    /// assert_eq!(y.to_string(), "-3.132034");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "-3.1320305");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec_round_ref(
    ///     &Rational::from_unsigneds(1u8, 3),
    ///     20,
    ///     Nearest,
    /// );
    /// assert_eq!(y.to_string(), "-3.132034");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_rational_prec_round_ref(
        x: &Rational,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        digamma_rational_helper(x, prec, rm)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Rational`], rounding the result to the
    /// nearest value of the specified precision and returning the result as a [`BigExponentFloat`].
    /// The [`Rational`] is taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it also
    /// returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(x,p)=\text{NaN}$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::digamma_rational_prec_round), this function
    /// never overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::digamma_rational_prec_round`] instead.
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
    /// let (y, o) = BigExponentFloat::digamma_rational_prec(Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(y.to_string(), "-3.12");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::digamma_rational_prec(Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(y.to_string(), "-3.132034");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_rational_prec(x: Rational, prec: u64) -> (Self, Ordering) {
        Self::digamma_rational_prec_round(x, prec, Nearest)
    }

    /// Computes $\psi(x)$, the digamma function, of a [`Rational`], rounding the result to the
    /// nearest value of the specified precision and returning the result as a [`BigExponentFloat`].
    /// The [`Rational`] is taken by reference. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`BigExponentFloat`], whenever this function returns a `NaN` it
    /// also returns `Equal`.
    ///
    /// $\psi(x) = \Gamma'(x)/\Gamma(x)$ is the derivative of $\ln |\Gamma(x)|$. It has poles at $0,
    /// -1, -2, \ldots$, and $\psi(x+1) = \psi(x)+1/x$. It has one positive zero, close to 1.46, and
    /// one zero between any two consecutive poles.
    ///
    /// If the value is equidistant from two [`BigExponentFloat`]s with the specified precision, the
    /// [`BigExponentFloat`] with fewer 1s in its binary expansion is chosen. See [`RoundingMode`]
    /// for a description of the `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,p) = \psi(x)+\varepsilon.
    /// $$
    /// - If $\psi(x)$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\psi(x)$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\psi(x)|\rfloor-p}$.
    ///
    /// Special cases:
    /// - $f(x,p)=\text{NaN}$ if $x$ is 0 or a negative integer
    ///
    /// Unlike [its `Float` counterpart](crate::Float::digamma_rational_prec_round), this function
    /// never overflows or underflows.
    ///
    /// The result is correctly rounded. Finding it takes $\psi(x)$ not to be a rounding boundary,
    /// which is a number with at most `prec + 1` significant bits. Nothing suggests that this ever
    /// fails, but it has not been proven in general (it is not even known whether $\psi(1)$, the
    /// negative of Euler's constant, is irrational), and this function would not terminate if it
    /// did fail.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::digamma_rational_prec_round_ref`] instead.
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
    /// let (y, o) =
    ///     BigExponentFloat::digamma_rational_prec_ref(&Rational::from_unsigneds(1u8, 3), 5);
    /// assert_eq!(y.to_string(), "-3.12");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::digamma_rational_prec_ref(&Rational::from_unsigneds(1u8, 3), 20);
    /// assert_eq!(y.to_string(), "-3.132034");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_rational_prec_ref(x: &Rational, prec: u64) -> (Self, Ordering) {
        Self::digamma_rational_prec_round_ref(x, prec, Nearest)
    }
}
