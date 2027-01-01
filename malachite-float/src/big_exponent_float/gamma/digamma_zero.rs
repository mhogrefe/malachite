// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::bracket::{
    Bracket, greater, strict_bracket, ziv_loop_certified_from,
};
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::digamma::digamma_encl;
use crate::big_exponent_float::gamma::gamma::{GammaTarget, LnGammaState};
use core::cmp::{Ordering, max, min};
use malachite_base::num::arithmetic::traits::Abs;
use malachite_base::num::basic::traits::{One, OneHalf, Two};
use malachite_base::num::conversion::traits::{ExactFrom, SaturatingFrom};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

// The precision of the seeds and slopes
const SEED_PREC: u64 = 64;

// An approximation of the nth zero x of the digamma function psi, an approximation of the
// derivative of psi there, and the approximate number of correct bits of the latter.
//
// If n > 0, let u = x + n and m = n + 1/2 - u. By the reflection formula, pi * cot(pi * u) = psi(m
// + 1/2), which is about ln m + 1 / (24m^2). This is solved for u by iteration. The derivative is
// (pi / sin(pi * u))^2 - psi'(m + 1/2), which is about pi^2 + (pi * cot(pi * u))^2 - 1 / m. These
// approximations are good even if n is 1, and nothing depends on their being so.
pub(crate) fn digamma_zero_seed(n: &Natural) -> (BigExponentFloat, BigExponentFloat, u64) {
    if *n == 0u32 {
        return (
            BigExponentFloat::exact_from(1.4616321449683623f64),
            BigExponentFloat::exact_from(0.9676722454476212f64),
            50,
        );
    }
    let pi = BigExponentFloat::pi_prec(SEED_PREC).0;
    let n_float = BigExponentFloat::from(n);
    let mut cot = n_float.ln_prec_ref(SEED_PREC).0;
    let n_plus_half = &n_float + BigExponentFloat::ONE_HALF;
    let mut u = BigExponentFloat::ONE_HALF;
    let mut m = BigExponentFloat::ONE;
    for _ in 0..3 {
        u = pi.atan2_pi_prec_ref_ref(&cot, SEED_PREC).0;
        m = n_plus_half.sub_prec_ref_ref(&u, SEED_PREC).0;
        let correction = m
            .square_prec_ref(SEED_PREC)
            .0
            .mul_prec(
                const { BigExponentFloat::const_from_unsigned(24) },
                SEED_PREC,
            )
            .0
            .reciprocal_prec(SEED_PREC)
            .0;
        cot = m.ln_prec_ref(SEED_PREC).0.add_prec(correction, SEED_PREC).0;
    }
    let x = u.sub_prec(n_float, SEED_PREC + n.significant_bits()).0;
    let slope = pi
        .square_prec(SEED_PREC)
        .0
        .add_prec(cot.square_prec(SEED_PREC).0, SEED_PREC)
        .0
        .sub_prec(m.reciprocal_prec(SEED_PREC).0, SEED_PREC)
        .0;
    (x, slope, 7)
}

// The k such that 2^-k is about |x|. x is nonzero, and k is 0 if |x| is large.
fn bits_after_point(x: &BigExponentFloat) -> u64 {
    u64::saturating_from(&-x.get_exponent().unwrap())
}

// A number x that is close to the nth zero of the digamma function psi, and in the same interval
// (see below), and an r <= 2^-`w` such that |psi(x)| <= r and x is at most r away from the zero.
//
// The zero with n = 0 is between 1 and 2, and for n > 0 the nth zero is between -n and 1 - n. psi
// is increasing on each of these intervals. If c is in the interval, the zero is at most |psi(c)|
// away from it, or at most 4|psi(c)| if n = 0. So an enclosure of psi(c) that is close to 0 gives
// an enclosure of the zero, no matter how c was found. c is found by the secant method, starting
// with one step of Newton's method, and the precision increases with the number of correct bits.
//
// To make sure that this terminates, the signs of psi are used to keep an interval that contains
// the zero. Whenever a step doesn't at least halve the smallest |psi(c)| so far, or leaves the
// interval, it is replaced by the midpoint of the interval. So either |psi(c)| or the length of the
// interval tends to 0, and in the second case |psi(c)| does too.
//
// The bounds are proven in `Theory/Transcendental/PsiZero.lean`, Azurite. This replaces
// `psiZeroFast` and `psiZeroFallback` from `AzBigExpFloat/PsiZero.lean`, Azurite, where the
// bisection is separate.
pub(crate) fn digamma_zero_approximation(
    n: &Natural,
    (mut x, mut slope, mut slope_bits): (BigExponentFloat, BigExponentFloat, u64),
    w: u64,
    state: &LnGammaState,
) -> (BigExponentFloat, BigExponentFloat) {
    let n_bits = n.significant_bits();
    let is_first = *n == 0u32;
    let (mut lo, mut hi) = if is_first {
        (BigExponentFloat::ONE, BigExponentFloat::TWO)
    } else {
        let lo = -BigExponentFloat::from(n);
        let hi = &lo + BigExponentFloat::ONE;
        (lo, hi)
    };
    let tolerance = power_of_2_integer(-Integer::from(w));
    // The precision at which psi has to be known in the end, and that of numbers in the interval
    let target = w + 24;
    let prec = n_bits + target + 32;
    let mut previous: Option<(BigExponentFloat, BigExponentFloat)> = None;
    let mut best: Option<BigExponentFloat> = None;
    // The precision of psi(x): about twice the number of bits that x is expected to have
    let precision = |bits: u64| min(max((bits << 1) + 16, SEED_PREC), target);
    let mut v = precision(if is_first { SEED_PREC } else { 0 });
    loop {
        // There would only be no enclosure if that of the cotangent's argument were wider than 1.
        let (d_lo, d_hi) =
            digamma_encl(&GammaTarget::BigExponentFloat(&x), is_first, v, state).unwrap();
        let mut radius = greater(-&d_lo, d_hi.clone());
        if is_first {
            radius <<= 2u32;
        }
        if radius <= tolerance {
            return (x, radius);
        }
        if d_lo > 0u32 {
            hi = x.clone();
        } else if d_hi < 0u32 {
            lo = x.clone();
        } else {
            // x is so close to the zero that psi(x) has to be known more precisely.
            v <<= 1;
            continue;
        }
        let f = d_lo.add_prec(d_hi, v).0 >> 1u32;
        let bits = bits_after_point(&f);
        if let Some((x_0, f_0)) = previous {
            let numerator = f.sub_prec_ref_ref(&f_0, v).0;
            slope = numerator.div_prec(x.sub_prec_ref_ref(&x_0, v).0, v).0;
            slope_bits = bits_after_point(&f_0);
        }
        let abs = (&f).abs();
        let next = x.sub_prec_ref_val(f.div_prec_ref_ref(&slope, v).0, prec).0;
        let is_better = best.as_ref().is_none_or(|b| &abs << 1u32 <= *b);
        let next = if is_better && next > lo && next < hi {
            next
        } else {
            (&lo + &hi) >> 1u32
        };
        if is_better {
            best = Some(abs);
        }
        v = precision(min(bits + slope_bits, v));
        previous = Some((x, f));
        x = next;
    }
}

// An enclosure of the nth zero of the digamma function, found from `seed`. Its ends are at most
// about 2^(1 - `w`) apart.
fn digamma_zero_encl(
    n: &Natural,
    seed: (BigExponentFloat, BigExponentFloat, u64),
    w: u64,
    state: &LnGammaState,
) -> Bracket {
    let (x, radius) = digamma_zero_approximation(n, seed, w, state);
    let prec = n.significant_bits() + w + 64;
    (
        x.sub_prec_round_ref_ref(&radius, prec, Floor).0,
        x.add_prec_round(radius, prec, Ceiling).0,
    )
}

crate_test_fn! {
    // An enclosure of the nth zero, found from any number in its interval and any approximation of
    // the derivative
    digamma_zero_bracket(
        n: &Natural,
        x: BigExponentFloat,
        slope: BigExponentFloat,
        w: u64,
    ) -> Bracket {
        digamma_zero_encl(n, (x, slope, 7), w, &LnGammaState::new(false))
    }
}

// The nth zero of the digamma function, rounded to `prec` bits with `rm`.
//
// It isn't known whether a zero can be a number with few bits. If there were such a zero, this
// would not terminate.
//
// This is equivalent to `psiZeroPrecRound` from `AzBigExpFloat/PsiZero.lean`, Azurite, except that
// Ziv's loop has no fuel.
pub(crate) fn digamma_zero_helper(
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    assert_ne!(rm, Exact, "Inexact digamma_zero");
    let state = LnGammaState::new(false);
    let seed = digamma_zero_seed(n);
    let n_bits = n.significant_bits();
    // The levels only count the bits after the point. The bits before it needn't be known to be
    // correct, but the margin that `strict_bracket` adds is relative.
    let start = max((prec + 32).saturating_sub(n_bits), 32);
    ziv_loop_certified_from(
        &|w| {
            strict_bracket(
                Some(digamma_zero_encl(n, seed.clone(), w, &state)),
                w + n_bits,
            )
        },
        prec,
        rm,
        start,
    )
}

impl BigExponentFloat {
    /// Returns an approximation of $x_n$, the $n$th zero of the digamma function, with the given
    /// precision and rounded using the given [`RoundingMode`]. The [`Natural`] is taken by value.
    /// An [`Ordering`] is also returned, indicating whether the rounded value is less than or
    /// greater than the exact value of the zero.
    ///
    /// The digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$ has infinitely many zeros, all of them
    /// real. $x_0 = 1.4616\ldots$ is the only positive one; the gamma function has its minimum on
    /// the positive real numbers there. For $n > 0$, $x_n$ is the only zero between $-n$ and $1-n$,
    /// and the gamma function has a local extremum there. $x_1 = -0.5040\ldots$, $x_2 =
    /// -1.5734\ldots$, and $x_n+n$ is close to $\frac{1}{\pi}\arctan\frac{\pi}{\ln n}$ if $n$ is
    /// large.
    ///
    /// $$
    /// f(n,p,m) = x_n+\varepsilon.
    /// $$
    /// - If $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2 |x_n|\rfloor-p+1}$.
    /// - If $m$ is `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2 |x_n|\rfloor-p}$.
    ///
    /// Finding the result takes $x_n$ not to be a rounding boundary, which is a number with at most
    /// `prec + 1` significant bits. Nothing suggests that this ever fails, but it is not even known
    /// whether $x_n$ is irrational, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::digamma_zero_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `prec + n.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{One, Zero};
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec_round(Natural::ZERO, 100, Floor);
    /// assert_eq!(x.to_string(), "1.46163214496836234126265954233");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec_round(Natural::ZERO, 100, Ceiling);
    /// assert_eq!(x.to_string(), "1.4616321449683623412626595423268");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec_round(Natural::ONE, 100, Floor);
    /// assert_eq!(x.to_string(), "-0.504083008264455409258269304533");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) =
    ///     BigExponentFloat::digamma_zero_prec_round(Natural::from(1000u32), 100, Nearest);
    /// assert_eq!(x.to_string(), "-999.86414150894356586566899762749");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn digamma_zero_prec_round(n: Natural, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        digamma_zero_helper(&n, prec, rm)
    }

    /// Returns an approximation of $x_n$, the $n$th zero of the digamma function, with the given
    /// precision and rounded using the given [`RoundingMode`]. The [`Natural`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than or greater than the exact value of the zero.
    ///
    /// The digamma function $\psi(x) = \Gamma'(x)/\Gamma(x)$ has infinitely many zeros, all of them
    /// real. $x_0 = 1.4616\ldots$ is the only positive one; the gamma function has its minimum on
    /// the positive real numbers there. For $n > 0$, $x_n$ is the only zero between $-n$ and $1-n$,
    /// and the gamma function has a local extremum there. $x_1 = -0.5040\ldots$, $x_2 =
    /// -1.5734\ldots$, and $x_n+n$ is close to $\frac{1}{\pi}\arctan\frac{\pi}{\ln n}$ if $n$ is
    /// large.
    ///
    /// $$
    /// f(n,p,m) = x_n+\varepsilon.
    /// $$
    /// - If $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2 |x_n|\rfloor-p+1}$.
    /// - If $m$ is `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2 |x_n|\rfloor-p}$.
    ///
    /// Finding the result takes $x_n$ not to be a rounding boundary, which is a number with at most
    /// `prec + 1` significant bits. Nothing suggests that this ever fails, but it is not even known
    /// whether $x_n$ is irrational, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::digamma_zero_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `prec + n.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{One, Zero};
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec_round_ref(&Natural::ZERO, 100, Floor);
    /// assert_eq!(x.to_string(), "1.46163214496836234126265954233");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec_round_ref(&Natural::ZERO, 100, Ceiling);
    /// assert_eq!(x.to_string(), "1.4616321449683623412626595423268");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec_round_ref(&Natural::ONE, 100, Floor);
    /// assert_eq!(x.to_string(), "-0.504083008264455409258269304533");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) =
    ///     BigExponentFloat::digamma_zero_prec_round_ref(&Natural::from(1000u32), 100, Nearest);
    /// assert_eq!(x.to_string(), "-999.86414150894356586566899762749");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_zero_prec_round_ref(
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        digamma_zero_helper(n, prec, rm)
    }

    /// Returns an approximation of $x_n$, the $n$th zero of the digamma function, with the given
    /// precision and rounded to the nearest [`BigExponentFloat`] of that precision. The [`Natural`]
    /// is taken by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than or greater than the exact value of the zero.
    ///
    /// See [`BigExponentFloat::digamma_zero_prec_round`] for the definition of $x_n$.
    ///
    /// $$
    /// f(n,p) = x_n+\varepsilon,
    /// $$
    /// where $|\varepsilon| < 2^{\lfloor\log_2 |x_n|\rfloor-p}$.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::digamma_zero_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `prec + n.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{One, Two, Zero};
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec(Natural::ZERO, 100);
    /// assert_eq!(x.to_string(), "1.46163214496836234126265954233");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec(Natural::ONE, 100);
    /// assert_eq!(x.to_string(), "-0.504083008264455409258269304533");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec(Natural::TWO, 100);
    /// assert_eq!(x.to_string(), "-1.573498473162390458778286043690");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec(Natural::from(1000u32), 20);
    /// assert_eq!(x.to_string(), "-999.86426");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn digamma_zero_prec(n: Natural, prec: u64) -> (Self, Ordering) {
        digamma_zero_helper(&n, prec, Nearest)
    }

    /// Returns an approximation of $x_n$, the $n$th zero of the digamma function, with the given
    /// precision and rounded to the nearest [`BigExponentFloat`] of that precision. The [`Natural`]
    /// is taken by reference. An [`Ordering`] is also returned, indicating whether the rounded
    /// value is less than or greater than the exact value of the zero.
    ///
    /// See [`BigExponentFloat::digamma_zero_prec_round`] for the definition of $x_n$.
    ///
    /// $$
    /// f(n,p) = x_n+\varepsilon,
    /// $$
    /// where $|\varepsilon| < 2^{\lfloor\log_2 |x_n|\rfloor-p}$.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::digamma_zero_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(m) = O(m^3 \log m)$
    ///
    /// $M(m) = O(m^2 \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $m$ is `prec + n.significant_bits()`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::{One, Two, Zero};
    /// use malachite_float::BigExponentFloat;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec_ref(&Natural::ZERO, 100);
    /// assert_eq!(x.to_string(), "1.46163214496836234126265954233");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec_ref(&Natural::ONE, 100);
    /// assert_eq!(x.to_string(), "-0.504083008264455409258269304533");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec_ref(&Natural::TWO, 100);
    /// assert_eq!(x.to_string(), "-1.573498473162390458778286043690");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = BigExponentFloat::digamma_zero_prec_ref(&Natural::from(1000u32), 20);
    /// assert_eq!(x.to_string(), "-999.86426");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_zero_prec_ref(n: &Natural, prec: u64) -> (Self, Ordering) {
        digamma_zero_helper(n, prec, Nearest)
    }
}
