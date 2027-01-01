// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::bracket::{
    BOUND_PREC, Bracket, encl_add, encl_div, encl_exact, encl_mul, encl_neg, encl_sub,
    rounding_possible, strict_bracket,
};
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::beta::{
    LARGE_EXPONENT, large_stirling_mu_encl, ln_1_plus_quotient_encl, quotient_encl,
};
use crate::big_exponent_float::gamma::gamma::{
    LnGammaState, gamma_argument_prec, gamma_exp_encl, gamma_ln_bits, ln_of_encl,
};
use crate::complex_big_exponent_float::rounding::nudged;
use core::cmp::Ordering::{self, *};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{
    AddMul, Floor as _, Parity, Pow, PowerOf2, UnsignedAbs,
};
use malachite_base::num::basic::traits::{Infinity, NaN, NegativeInfinity, One, OneHalf, Zero};
use malachite_base::num::conversion::traits::{ExactFrom, IsInteger, RoundingFrom, SaturatingFrom};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::num::number_theory::traits::Factorial;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;
use malachite_q::Rational;

// Pochhammer's symbol, or the rising factorial, is (x)_n = x(x + 1)...(x + n - 1). As in Azurite's
// `AzBigExpFloat/Pochhammer.lean`, it is computed as an exact product, if that is cheap, and
// otherwise by Ziv's loop, whose cost hardly depends on n. If k of the factors are negative,
//
// (x)_n = (-1)^k * (1 - x - k)_k * (x + k)_(n - k),
//
// where both symbols on the right have only positive factors, and for y > 0, (y)_m = Gamma(y + m) /
// Gamma(y).
//
// These things are different from Azurite:
//
// - For large arguments, the logarithms of the gamma functions are combined, so that the working
//   precision depends on the size of ln((y)_m), and not on that of ln Gamma(y).
// - If x is tiny or huge, (x)_n may be extremely close to a number with few bits. In these cases it
//   is rounded by means of its leading term and a bound for the rest.
// - Whether the exact product is cheap enough is decided again before each round of Ziv's loop.
//
// Ziv's loop always ends. A value on which it wouldn't end is a dyadic rational with at most `prec`
// + 1 bits, not counting trailing zeros. If x = N / D in lowest terms, (x)_n is the product of the
// integers N + jD, divided by D^n, in lowest terms too. So D is a power of 2. If D > 1, the
// integers are odd and different from each other, and if D = 1, their product is divisible by n!.
// In both cases the product has more than `prec` + 1 bits if n is greater than `prec` + 64. And if
// n is not greater, the exact product is used as soon as the precision is large enough.

// An exact product of factors with at most this many limbs in total takes less time than one round
// of the loop at the working precision `w`. In rough timings (2026-12-31), the two took the same
// time at about 290, 400, 460, 800, 1900, and 5500 limbs for 53, 113, 200, 500, 1000, and 2000
// bits. The quadratic term also makes sure that the exact product is used eventually.
//
// This replaces `pochExactCheap` from `AzBigExpFloat/Pochhammer.lean`, Azurite.
const fn exact_limb_bound(w: u64) -> u64 {
    w.saturating_add(250)
        .saturating_add(w.saturating_mul(w) >> 10)
}

// The number of bits of the odd integer m, and the e, such that |x| = m * 2^e. x is finite and not
// 0.
fn odd_bits_and_shift(x: &BigExponentFloat) -> (u64, Integer) {
    let m = x.significand_ref().unwrap();
    let bits = m.significant_bits() - m.trailing_zeros().unwrap();
    (bits, x.get_exponent().unwrap() - Integer::from(bits))
}

// The product of a + jd for all j with `lo` <= j < `hi`.
//
// This is equivalent to `risingInt` from `AzBigExpFloat/BetaBracket.lean`, Azurite.
fn rising_product(a: &Integer, d: &Natural, lo: u64, hi: u64) -> Integer {
    if hi - lo <= 8 {
        let d = Integer::from(d);
        let mut factor = a.add_mul(&d, &Integer::from(lo));
        let mut product = factor.clone();
        for _ in lo + 1..hi {
            factor += &d;
            product *= &factor;
        }
        product
    } else {
        let mid = lo + ((hi - lo) >> 1);
        rising_product(a, d, lo, mid) * rising_product(a, d, mid, hi)
    }
}

// Enclosures of an S and a P such that Gamma(x) = e^S * sqrt(2 pi) / P, where x is positive and
// less than 2^e, and is given by the sum of the terms, divided by d. There is no P if it is 1. The
// error of S is about 2^-`w_ln`, and the relative one of P about 2^-w.
pub(crate) fn stirling_quotient_encl(
    d: Option<&BigExponentFloat>,
    x: &[&BigExponentFloat],
    e: &Integer,
    w_ln: u64,
    w: u64,
    state: &LnGammaState,
) -> Option<(Bracket, Option<Bracket>)> {
    let prec = gamma_argument_prec(w_ln) + u64::saturating_from(e);
    state.stirling_enclosures(&quotient_encl(x, d, prec), e, w_ln, w + 16)
}

// An e such that 0 < x < 2^e, where x is given by the sum of the terms, divided by d
pub(crate) fn quotient_exponent(d: Option<&BigExponentFloat>, x: &[&BigExponentFloat]) -> Integer {
    quotient_encl(x, d, BOUND_PREC)
        .1
        .get_exponent()
        .unwrap()
        .clone()
}

// Enclosures of a t and a q such that Gamma(y + m) / Gamma(y) = q * e^t, where y, m, and s = y + m
// are given by the sums of the terms, divided by d, and y and m are positive. There is no q if it
// is 1. The error of t is about 2^-w.
//
// If y is large, by Stirling's formula,
//
// ln Gamma(s) - ln Gamma(y) = m ln s + (y - 1/2) ln(1 + m / y) - m + mu(s) - mu(y).
//
// This is equivalent to `lnGammaDiff` from `AzBigExpFloat/Pochhammer.lean`, Azurite, if y is not
// large.
pub(crate) fn rising_encl(
    d: Option<&BigExponentFloat>,
    y: &[&BigExponentFloat],
    s: &[&BigExponentFloat],
    m: &[&BigExponentFloat],
    w: u64,
    state: &LnGammaState,
) -> Option<(Bracket, Option<Bracket>)> {
    let [e_y, e_s] = [y, s].map(|x| quotient_exponent(d, x));
    if e_y <= LARGE_EXPONENT {
        let bits = max(gamma_ln_bits(&e_y), gamma_ln_bits(&e_s));
        let w_ln = w + bits + 4;
        let (t_y, p_y) = stirling_quotient_encl(d, y, &e_y, w_ln, w, state)?;
        let (t_s, p_s) = stirling_quotient_encl(d, s, &e_s, w_ln, w, state)?;
        let one = encl_exact(BigExponentFloat::ONE);
        return Some((
            encl_sub(w_ln + bits, &t_s, &t_y),
            match (p_y, p_s) {
                (p_y, Some(p_s)) => Some(encl_div(w + 16, &p_y.unwrap_or(one), &p_s)),
                (p_y, None) => p_y,
            },
        ));
    }
    // No term is much greater than m ln s.
    let prec = w + 32 + u64::saturating_from(&quotient_exponent(d, m)) + e_s.significant_bits();
    let [y, s, m] = [y, s, m].map(|x| quotient_encl(x, d, prec));
    let half = encl_exact(BigExponentFloat::ONE_HALF);
    let sum = encl_add(
        prec,
        &encl_add(
            prec,
            &encl_mul(prec, &m, &ln_of_encl(&s, prec)),
            &encl_mul(
                prec,
                &encl_sub(prec, &y, &half),
                &ln_1_plus_quotient_encl(prec, &m, &y),
            ),
        ),
        &large_stirling_mu_encl(&s, &e_s, w, prec),
    );
    let minus_sum = encl_add(prec, &m, &large_stirling_mu_encl(&y, &e_y, w, prec));
    Some((encl_sub(prec, &sum, &minus_sum), None))
}

// The arguments x / d and n of Pochhammer's symbol. x is finite and not 0, d is positive, and n is
// not 0. `d` is `None` if it is 1, which it is whenever x / d is a `BigExponentFloat`, and
// otherwise x and d are integers.
pub(crate) struct PochhammerArguments<'a> {
    x: BigExponentFloat,
    d: Option<BigExponentFloat>,
    n: &'a Natural,
    // The number of negative factors, if none of them is 0, and otherwise `None`
    k: Option<Natural>,
}

impl<'a> PochhammerArguments<'a> {
    pub(crate) fn from_float(x: BigExponentFloat, n: &'a Natural) -> Self {
        // This is equivalent to `pochHasZero` and `pochSplit` from `AzBigExpFloat/Pochhammer.lean`,
        // Azurite.
        let k = if x > 0u32 {
            Some(Natural::ZERO)
        } else if x <= -BigExponentFloat::from(n) {
            Some(n.clone())
        } else if x.is_integer() {
            None
        } else {
            Some(Integer::rounding_from(&x, Floor).0.unsigned_abs())
        };
        Self { x, d: None, n, k }
    }

    pub(crate) fn from_rational(x: &Rational, n: &'a Natural) -> Self {
        if let Ok(x) = BigExponentFloat::try_from(x) {
            return Self::from_float(x, n);
        }
        // Now x is not an integer. This is equivalent to `pochRatSplit` from
        // `AzBigExpFloat/PochhammerRatBracket.lean`, Azurite.
        let k = if *x > 0u32 {
            Natural::ZERO
        } else {
            x.floor().unsigned_abs().min(n.clone())
        };
        Self {
            x: BigExponentFloat::from(Integer::from_sign_and_abs_ref(*x > 0u32, x.numerator_ref())),
            d: Some(BigExponentFloat::from(x.denominator_ref())),
            n,
            k: Some(k),
        }
    }

    // (x)_n, if the exact product takes less time than the loop at the working precision `w`.
    //
    // This is equivalent to `pochExact?` and `pochIntQuot` from `AzBigExpFloat/Pochhammer.lean` and
    // `pochRatExact?` from `AzBigExpFloat/PochhammerRatBracket.lean`, Azurite, with a different
    // bound.
    fn exact_value(
        &self,
        w: u64,
        prec: u64,
        rm: RoundingMode,
    ) -> Option<(BigExponentFloat, Ordering)> {
        let bound = exact_limb_bound(w);
        let n = u64::try_from(self.n).ok().filter(|&n| n <= bound)?;
        let e = self.x.get_exponent().unwrap();
        // x times 2^shift is an integer.
        let shift = u64::saturating_from(&-odd_bits_and_shift(&self.x).1);
        let d_bits = self
            .d
            .as_ref()
            .map_or(0, |d| u64::exact_from(d.get_exponent().unwrap()));
        let bits = u64::saturating_from(e)
            .saturating_add(shift)
            .saturating_add(d_bits)
            .saturating_add(n.significant_bits());
        if n.saturating_mul((bits >> 6) + 1) > bound {
            return None;
        }
        Some(if let Some(d) = &self.d {
            let d = Natural::exact_from(d);
            BigExponentFloat::from(rising_product(&Integer::exact_from(&self.x), &d, 0, n))
                .div_prec_round(BigExponentFloat::from(d.pow(n)), prec, rm)
        } else {
            let product = rising_product(
                &Integer::exact_from(&self.x << shift),
                &Natural::power_of_2(shift),
                0,
                n,
            );
            let (y, o) = BigExponentFloat::from_integer_prec_round(product, prec, rm);
            (
                y * power_of_2_integer(-Integer::from(shift) * Integer::from(n)),
                o,
            )
        })
    }

    // (x)_n, not yet rounded, if x is so small that the first of these factors determines how the
    // result is rounded:
    //
    // (x)_n = x(n - 1)! * P, where P is the product of the 1 + x / j for 0 < j < n.
    //
    // P is greater than 1 if x is positive, and less than 1 if x is negative. If H is the sum of
    // the 1 / j, and |x|H <= 1/2, |P - 1| <= 2|x|H, and H < 1 + ln n.
    //
    // This is only for `BigExponentFloat`s: a `Rational` can only be extremely small if it has many
    // bits. n is greater than 1.
    fn unrounded_if_tiny(&self, prec: u64) -> Option<BigExponentFloat> {
        let e = self.x.get_exponent().unwrap();
        if self.d.is_some() || *e > -Integer::from(prec) {
            return None;
        }
        // Otherwise (n - 1)! has more than `prec` + 1 bits, not counting trailing zeros, and the
        // result is only close to a number with few bits by accident.
        let n = u64::try_from(self.n).ok().filter(|&n| n <= prec + 64)?;
        let y = &self.x * BigExponentFloat::from(Natural::factorial(n - 1));
        nudged(
            y,
            self.x < 0u32,
            &(e + Integer::from(n.significant_bits().significant_bits() + 2)),
            prec,
        )
    }

    // (x)_n, not yet rounded, if x is so large that the first of these factors determines how the
    // result is rounded:
    //
    // (x)_n = x^n * P, where P is the product of the 1 + j / x for j < n.
    //
    // P is greater than 1 if x is positive, and less than 1 if x < -n. If S = n(n - 1) / 2 and S <=
    // |x| / 2, |P - 1| <= 2S / |x|.
    //
    // This is only for `BigExponentFloat`s: a `Rational` can only be extremely large if it has many
    // bits. n is greater than 1.
    fn unrounded_if_huge(&self, prec: u64) -> Option<BigExponentFloat> {
        let g =
            Integer::from((self.n.significant_bits() << 1) + 1) - self.x.get_exponent().unwrap();
        if self.d.is_some() || g > -Integer::from(prec) {
            return None;
        }
        // x = m * 2^low, where m is odd
        let (bits, low) = odd_bits_and_shift(&self.x);
        let power = if bits == 1 {
            Natural::ONE
        } else {
            // Otherwise m^n has more than `prec` + 1 bits, and the result is only close to a number
            // with few bits by accident.
            let n = u64::try_from(self.n)
                .ok()
                .filter(|n| n.saturating_mul(bits - 1) <= prec + 64)?;
            let m = self.x.significand_ref().unwrap();
            (m >> (m.significant_bits() - bits)).pow(n)
        };
        let is_negative = self.x < 0u32;
        let y = BigExponentFloat::from(Integer::from_sign_and_abs(
            !is_negative || self.n.even(),
            power,
        )) * power_of_2_integer(low * Integer::from(self.n));
        nudged(y, is_negative, &g, prec)
    }

    // An enclosure of (x)_n at the Ziv level `w`, or `None` if the enclosures are too wide.
    //
    // This is equivalent to `pochCoreOf` from `AzBigExpFloat/Pochhammer.lean`, Azurite.
    fn encl(&self, k: &Natural, w: u64, state: &LnGammaState) -> Option<Bracket> {
        let one = BigExponentFloat::ONE;
        let d = self.d.as_ref().unwrap_or(&one);
        let minus_x = -&self.x;
        let k_d = BigExponentFloat::from(k) * d;
        let n_d = BigExponentFloat::from(self.n) * d;
        let negative = if *k == 0u32 {
            None
        } else {
            let minus_k_d = -&k_d;
            Some(rising_encl(
                self.d.as_ref(),
                &[d, &minus_x, &minus_k_d],
                &[d, &minus_x],
                &[&k_d],
                w,
                state,
            )?)
        };
        let positive = if k == self.n {
            None
        } else {
            let m_d = &n_d - &k_d;
            Some(rising_encl(
                self.d.as_ref(),
                &[&self.x, &k_d],
                &[&self.x, &n_d],
                &[&m_d],
                w,
                state,
            )?)
        };
        let (t, q) = match (negative, positive) {
            (Some((t_0, q_0)), Some((t_1, q_1))) => {
                let bits = |t: &Bracket| t.1.get_exponent().map_or(0, u64::saturating_from);
                let prec = w + 32 + max(bits(&t_0), bits(&t_1));
                (
                    encl_add(prec, &t_0, &t_1),
                    match (q_0, q_1) {
                        (Some(q_0), Some(q_1)) => Some(encl_mul(w + 16, &q_0, &q_1)),
                        (q_0, q_1) => q_0.or(q_1),
                    },
                )
            }
            (a, b) => a.or(b).unwrap(),
        };
        let mut y = gamma_exp_encl(false, t, w)?;
        if let Some(q) = q {
            y = encl_mul(w + 16, &y, &q);
        }
        Some(if k.odd() { encl_neg(&y) } else { y })
    }

    // (x / d)_n, rounded to `prec` bits with `rm`. If `for_float` is set, and the result is far out
    // of the range of `Float`, it is replaced by another number that is also out of range, on the
    // same side.
    //
    // This is equivalent to `pochRealFuel` from `AzBigExpFloat/Pochhammer.lean` and
    // `pochhammerRatPrecRoundFuel` from `AzBigExpFloat/PochhammerRat.lean`, Azurite, except that
    // Ziv's loop has no fuel.
    pub(crate) fn pochhammer(
        &self,
        prec: u64,
        rm: RoundingMode,
        for_float: bool,
    ) -> (BigExponentFloat, Ordering) {
        let Some(k) = &self.k else {
            return (BigExponentFloat::ZERO, Equal);
        };
        if rm == Exact {
            let (y, o) = self.pochhammer(prec, Nearest, for_float);
            assert_eq!(o, Equal, "Inexact pochhammer");
            return (y, o);
        }
        if *self.n == 1u32 {
            return if let Some(d) = &self.d {
                self.x.div_prec_round_ref_ref(d, prec, rm)
            } else {
                self.x.round_to_prec_round_ref(prec, rm)
            };
        }
        if let Some(y) = self
            .unrounded_if_tiny(prec)
            .or_else(|| self.unrounded_if_huge(prec))
        {
            return y.round_to_prec_round(prec, rm);
        }
        // If m of the factors have the same sign, their product is at least (m - 1)! times the one
        // with the least absolute value. Here m is at least 2^35, so (m - 1)! is greater than
        // 2^(2^40), which outweighs the least two factors.
        if for_float && self.n.significant_bits() > 36 {
            let y = BigExponentFloat::power_of_2(1i64 << 31);
            return if k.odd() { -y } else { y }.round_to_prec_round(prec, rm);
        }
        let state = LnGammaState::new(false);
        let mut w = prec;
        if let Some(result) = self.exact_value(w, prec, rm) {
            return result;
        }
        w = max(64, w + 32);
        loop {
            let (lo, hi) = strict_bracket(self.encl(k, w, &state), w);
            if let Some(result) = rounding_possible(
                &|p, rm| lo.round_to_prec_round_ref(p, rm),
                &|p, rm| hi.round_to_prec_round_ref(p, rm),
                prec,
                rm,
            ) {
                return result;
            }
            w <<= 1;
            if let Some(result) = self.exact_value(w, prec, rm) {
                return result;
            }
        }
    }
}

crate_test_fn! {
    // An enclosure of (x)_n at the Ziv level `w`. No factor is 0.
    pochhammer_bracket(x: &Rational, n: &Natural, w: u64) -> Option<Bracket> {
        let x = PochhammerArguments::from_rational(x, n);
        x.encl(x.k.as_ref().unwrap(), w, &LnGammaState::new(false))
    }
}

// This is equivalent to `pochhammerPrecRound` from `AzBigExpFloat/Pochhammer.lean`, Azurite, except
// that it has no fuel.
pub(crate) fn pochhammer_prec_round_helper(
    x: &BigExponentFloat,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    if x.is_nan() {
        (BigExponentFloat::NAN, Equal)
    } else if *n == 0u32 {
        (BigExponentFloat::ONE, Equal)
    } else if !x.is_finite() {
        (
            if *x > 0u32 || n.even() {
                BigExponentFloat::INFINITY
            } else {
                BigExponentFloat::NEGATIVE_INFINITY
            },
            Equal,
        )
    } else if *x == 0u32 {
        (BigExponentFloat::ZERO, Equal)
    } else {
        PochhammerArguments::from_float(x.clone(), n).pochhammer(prec, rm, false)
    }
}

// This is equivalent to `pochhammerRatPrecRound` from `AzBigExpFloat/PochhammerRat.lean`, Azurite,
// except that it has no fuel.
pub(crate) fn pochhammer_rational_prec_round_helper(
    x: &Rational,
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    if *n == 0u32 {
        (BigExponentFloat::ONE, Equal)
    } else if *x == 0u32 {
        (BigExponentFloat::ZERO, Equal)
    } else {
        PochhammerArguments::from_rational(x, n).pochhammer(prec, rm, false)
    }
}

impl BigExponentFloat {
    /// Computes Pochhammer's symbol $(x)_n$ of a [`BigExponentFloat`] $x$ and a [`Natural`] $n$,
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`BigExponentFloat`] and the [`Natural`] are both taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded value is less than, equal to, or greater than the
    /// exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// Pochhammer's symbol, also called the rising factorial, is
    /// $$
    /// (x)_n = \prod_{j=0}^{n-1}(x+j) = x(x+1)\cdots(x+n-1),
    /// $$
    /// which is $\Gamma(x+n)/\Gamma(x)$ if $x$ is not a nonpositive integer. The result is rounded
    /// only once.
    ///
    /// Special cases:
    /// - $f(\text{NaN},n,p,m)=\text{NaN}$
    /// - $f(x,0,p,m)=1$ if $x$ is not `NaN`
    /// - $f(\infty,n,p,m)=\infty$ if $n>0$
    /// - $f(-\infty,n,p,m)=\infty$ if $n$ is even and $n>0$, and $-\infty$ if $n$ is odd
    /// - $f(x,n,p,m)=0$ if $x$ is an integer and $-n<x\leq 0$
    ///
    /// The time that this function takes depends on the number of bits of $n$, but not otherwise on
    /// how large $n$ is. The result is correctly rounded, and this function always terminates: the
    /// cases where the result has few bits are found exactly.
    ///
    /// If you know you'll be using `Nearest`, consider using [`BigExponentFloat::pochhammer_prec`]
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
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().pochhammer_prec_round(n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().pochhammer_prec_round(n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "963.04590");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.pochhammer_prec_round(n, 20, Nearest);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_prec_round(
        self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_prec_round_helper(&self, &n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`BigExponentFloat`] $x$ and a [`Natural`] $n$,
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`BigExponentFloat`] is taken by value and the [`Natural`] by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_prec_round`] for the definition of Pochhammer's symbol
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_prec_val_ref`] instead.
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
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().pochhammer_prec_round_val_ref(&n, 5, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().pochhammer_prec_round_val_ref(&n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "963.04590");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.pochhammer_prec_round_val_ref(&n, 20, Nearest);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn pochhammer_prec_round_val_ref(
        self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_prec_round_helper(&self, n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`BigExponentFloat`] $x$ and a [`Natural`] $n$,
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`BigExponentFloat`] is taken by reference and the [`Natural`] by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_prec_round`] for the definition of Pochhammer's symbol
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_prec_ref_val`] instead.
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
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.pochhammer_prec_round_ref_val(n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_prec_round_ref_val(n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "963.04590");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.pochhammer_prec_round_ref_val(n, 20, Nearest);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_prec_round_ref_val(
        &self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_prec_round_helper(self, &n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`BigExponentFloat`] $x$ and a [`Natural`] $n$,
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`BigExponentFloat`] and the [`Natural`] are both taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded value is less than, equal to, or greater than
    /// the exact value. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_prec_round`] for the definition of Pochhammer's symbol
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_prec_ref_ref`] instead.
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
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.pochhammer_prec_round_ref_ref(&n, 5, Floor);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_prec_round_ref_ref(&n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "963.04590");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.pochhammer_prec_round_ref_ref(&n, 20, Nearest);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn pochhammer_prec_round_ref_ref(
        &self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_prec_round_helper(self, n, prec, rm)
    }

    /// Replaces a [`BigExponentFloat`] $x$ with Pochhammer's symbol $(x)_n$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Natural`] is taken by value. An [`Ordering`] is returned, indicating whether the
    /// rounded value is less than, equal to, or greater than the exact value. Although `NaN`s are
    /// not comparable to any [`BigExponentFloat`], whenever this function sets the
    /// [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_prec_round`] for the definition of Pochhammer's symbol
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_prec_assign`] instead.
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
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = BigExponentFloat::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_round_assign(n.clone(), 5, Floor), Less);
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = BigExponentFloat::from_str("-3.3").unwrap();
    /// assert_eq!(
    ///     x.pochhammer_prec_round_assign(n.clone(), 20, Ceiling),
    ///     Greater
    /// );
    /// assert_eq!(x.to_string(), "963.04590");
    ///
    /// let mut x = BigExponentFloat::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_round_assign(n, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "963.0449");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_prec_round_assign(
        &mut self,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (y, o) = pochhammer_prec_round_helper(self, &n, prec, rm);
        *self = y;
        o
    }

    /// Replaces a [`BigExponentFloat`] $x$ with Pochhammer's symbol $(x)_n$, where $n$ is a
    /// [`Natural`], rounding the result to the specified precision and with the specified rounding
    /// mode. The [`Natural`] is taken by reference. An [`Ordering`] is returned, indicating whether
    /// the rounded value is less than, equal to, or greater than the exact value. Although `NaN`s
    /// are not comparable to any [`BigExponentFloat`], whenever this function sets the
    /// [`BigExponentFloat`] to `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// x \gets (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is finite and nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_prec_round`] for the definition of Pochhammer's symbol
    /// and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_prec_assign_ref`] instead.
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
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = BigExponentFloat::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_round_assign_ref(&n, 5, Floor), Less);
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = BigExponentFloat::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_round_assign_ref(&n, 20, Ceiling), Greater);
    /// assert_eq!(x.to_string(), "963.04590");
    ///
    /// let mut x = BigExponentFloat::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_round_assign_ref(&n, 20, Nearest), Less);
    /// assert_eq!(x.to_string(), "963.0449");
    /// ```
    #[inline]
    pub fn pochhammer_prec_round_assign_ref(
        &mut self,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> Ordering {
        let (y, o) = pochhammer_prec_round_helper(self, n, prec, rm);
        *self = y;
        o
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`BigExponentFloat`] $x$ and a [`Natural`] $n$,
    /// rounding the result to the nearest value of the specified precision. The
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
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_prec_round`] for the definition of Pochhammer's symbol
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_prec_round`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().pochhammer_prec(n.clone(), 5);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_prec(n, 20);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_prec(self, n: Natural, prec: u64) -> (Self, Ordering) {
        pochhammer_prec_round_helper(&self, &n, prec, Nearest)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`BigExponentFloat`] $x$ and a [`Natural`] $n$,
    /// rounding the result to the nearest value of the specified precision. The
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
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_prec_round`] for the definition of Pochhammer's symbol
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_prec_round_val_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.clone().pochhammer_prec_val_ref(&n, 5);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_prec_val_ref(&n, 20);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn pochhammer_prec_val_ref(self, n: &Natural, prec: u64) -> (Self, Ordering) {
        pochhammer_prec_round_helper(&self, n, prec, Nearest)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`BigExponentFloat`] $x$ and a [`Natural`] $n$,
    /// rounding the result to the nearest value of the specified precision. The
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
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_prec_round`] for the definition of Pochhammer's symbol
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_prec_round_ref_val`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.pochhammer_prec_ref_val(n.clone(), 5);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_prec_ref_val(n, 20);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_prec_ref_val(&self, n: Natural, prec: u64) -> (Self, Ordering) {
        pochhammer_prec_round_helper(self, &n, prec, Nearest)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`BigExponentFloat`] $x$ and a [`Natural`] $n$,
    /// rounding the result to the nearest value of the specified precision. The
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
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_prec_round`] for the definition of Pochhammer's symbol
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_prec_round_ref_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = BigExponentFloat::from_str("-3.3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = x.pochhammer_prec_ref_ref(&n, 5);
    /// assert_eq!(y.to_string(), "960.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.pochhammer_prec_ref_ref(&n, 20);
    /// assert_eq!(y.to_string(), "963.0449");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn pochhammer_prec_ref_ref(&self, n: &Natural, prec: u64) -> (Self, Ordering) {
        pochhammer_prec_round_helper(self, n, prec, Nearest)
    }

    /// Replaces a [`BigExponentFloat`] $x$ with Pochhammer's symbol $(x)_n$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision. The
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
    /// x \gets (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_prec_round`] for the definition of Pochhammer's symbol
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_prec_round_assign`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = BigExponentFloat::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_assign(n.clone(), 5), Less);
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = BigExponentFloat::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_assign(n, 20), Less);
    /// assert_eq!(x.to_string(), "963.0449");
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_prec_assign(&mut self, n: Natural, prec: u64) -> Ordering {
        let (y, o) = pochhammer_prec_round_helper(self, &n, prec, Nearest);
        *self = y;
        o
    }

    /// Replaces a [`BigExponentFloat`] $x$ with Pochhammer's symbol $(x)_n$, where $n$ is a
    /// [`Natural`], rounding the result to the nearest value of the specified precision. The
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
    /// x \gets (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is infinite, zero, or `NaN`, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is finite and nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_prec_round`] for the definition of Pochhammer's symbol
    /// and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_prec_round_assign_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let n = Natural::from(10u32);
    ///
    /// let mut x = BigExponentFloat::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_assign_ref(&n, 5), Less);
    /// assert_eq!(x.to_string(), "960.0");
    ///
    /// let mut x = BigExponentFloat::from_str("-3.3").unwrap();
    /// assert_eq!(x.pochhammer_prec_assign_ref(&n, 20), Less);
    /// assert_eq!(x.to_string(), "963.0449");
    /// ```
    #[inline]
    pub fn pochhammer_prec_assign_ref(&mut self, n: &Natural, prec: u64) -> Ordering {
        let (y, o) = pochhammer_prec_round_helper(self, n, prec, Nearest);
        *self = y;
        o
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the specified precision and with the specified rounding mode, and returning
    /// the result as a [`BigExponentFloat`]. The [`Rational`] and the [`Natural`] are both taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded value is less than,
    /// equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// Pochhammer's symbol, also called the rising factorial, is
    /// $$
    /// (x)_n = \prod_{j=0}^{n-1}(x+j) = x(x+1)\cdots(x+n-1),
    /// $$
    /// which is $\Gamma(x+n)/\Gamma(x)$ if $x$ is not a nonpositive integer. The result is rounded
    /// only once.
    ///
    /// Special cases:
    /// - $f(x,0,p,m)=1$
    /// - $f(x,n,p,m)=0$ if $x$ is an integer and $-n<x\leq 0$
    ///
    /// The time that this function takes depends on the number of bits of $n$, but not otherwise on
    /// how large $n$ is. The result is correctly rounded, and this function always terminates: the
    /// cases where the result has few bits are found exactly.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_rational_prec`] instead.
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
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::pochhammer_rational_prec_round(x.clone(), n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::pochhammer_rational_prec_round(x.clone(), n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec_round(x, n, 20, Nearest);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_rational_prec_round(
        x: Rational,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(&x, &n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the specified precision and with the specified rounding mode, and returning
    /// the result as a [`BigExponentFloat`]. The [`Rational`] is taken by value and the [`Natural`]
    /// by reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_rational_prec_round`] for the definition of Pochhammer's
    /// symbol and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_rational_prec_val_ref`] instead.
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
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::pochhammer_rational_prec_round_val_ref(x.clone(), &n, 5, Floor);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::pochhammer_rational_prec_round_val_ref(x.clone(), &n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec_round_val_ref(x, &n, 20, Nearest);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_rational_prec_round_val_ref(
        x: Rational,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(&x, n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the specified precision and with the specified rounding mode, and returning
    /// the result as a [`BigExponentFloat`]. The [`Rational`] is taken by reference and the
    /// [`Natural`] by value. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_rational_prec_round`] for the definition of Pochhammer's
    /// symbol and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_rational_prec_ref_val`] instead.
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
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::pochhammer_rational_prec_round_ref_val(&x, n.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     BigExponentFloat::pochhammer_rational_prec_round_ref_val(&x, n.clone(), 20, Ceiling);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec_round_ref_val(&x, n, 20, Nearest);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_rational_prec_round_ref_val(
        x: &Rational,
        n: Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(x, &n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the specified precision and with the specified rounding mode, and returning
    /// the result as a [`BigExponentFloat`]. The [`Rational`] and the [`Natural`] are both taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than, equal to, or greater than the exact value.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,n,p,m) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p+1}$.
    /// - If $(x)_n$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_rational_prec_round`] for the definition of Pochhammer's
    /// symbol and the special cases.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_rational_prec_ref_ref`] instead.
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
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec_round_ref_ref(&x, &n, 5, Floor);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec_round_ref_ref(&x, &n, 20, Ceiling);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec_round_ref_ref(&x, &n, 20, Nearest);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn pochhammer_rational_prec_round_ref_ref(
        x: &Rational,
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(x, n, prec, rm)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] and the [`Natural`] are both taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_rational_prec_round`] for the definition of Pochhammer's
    /// symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_rational_prec_round`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec(x.clone(), n.clone(), 5);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec(x, n, 20);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_rational_prec(x: Rational, n: Natural, prec: u64) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(&x, &n, prec, Nearest)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] is taken by value and the [`Natural`] by reference.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_rational_prec_round`] for the definition of Pochhammer's
    /// symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_rational_prec_round_val_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec_val_ref(x.clone(), &n, 5);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec_val_ref(x, &n, 20);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_rational_prec_val_ref(
        x: Rational,
        n: &Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(&x, n, prec, Nearest)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] is taken by reference and the [`Natural`] by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than, equal
    /// to, or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_rational_prec_round`] for the definition of Pochhammer's
    /// symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_rational_prec_round_ref_val`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec_ref_val(&x, n.clone(), 5);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec_ref_val(&x, n, 20);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn pochhammer_rational_prec_ref_val(
        x: &Rational,
        n: Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(x, &n, prec, Nearest)
    }

    /// Computes Pochhammer's symbol $(x)_n$ of a [`Rational`] $x$ and a [`Natural`] $n$, rounding
    /// the result to the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The [`Rational`] and the [`Natural`] are both taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded value is less than, equal to,
    /// or greater than the exact value.
    ///
    /// If the exact value is equidistant from two values with the specified precision, the one with
    /// fewer 1s in its binary expansion is chosen. See [`RoundingMode`] for a description of the
    /// `Nearest` rounding mode.
    ///
    /// $$
    /// f(x,n,p) = (x)_n+\varepsilon.
    /// $$
    /// - If $(x)_n$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $(x)_n$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |(x)_n|\rfloor-p}$.
    ///
    /// See [`BigExponentFloat::pochhammer_rational_prec_round`] for the definition of Pochhammer's
    /// symbol and the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::pochhammer_rational_prec_round_ref_ref`] instead.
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
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use malachite_q::Rational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = Rational::from_str("-10/3").unwrap();
    /// let n = Natural::from(10u32);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec_ref_ref(&x, &n, 5);
    /// assert_eq!(y.to_string(), "992.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = BigExponentFloat::pochhammer_rational_prec_ref_ref(&x, &n, 20);
    /// assert_eq!(y.to_string(), "993.12793");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn pochhammer_rational_prec_ref_ref(
        x: &Rational,
        n: &Natural,
        prec: u64,
    ) -> (Self, Ordering) {
        pochhammer_rational_prec_round_helper(x, n, prec, Nearest)
    }
}
