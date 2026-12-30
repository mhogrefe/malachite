// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::big_exponent_float::bracket::{Bracket, ziv_loop_certified_from};
use crate::big_exponent_float::exponential::exp::power_of_2_integer;
use crate::big_exponent_float::gamma::digamma_zero::{
    digamma_zero_approximation, digamma_zero_seed,
};
use crate::big_exponent_float::gamma::gamma::{LnGammaState, gamma_helper};
use core::cmp::{Ordering, max};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

// An enclosure of Gamma(x), where x is the nth zero of the digamma function psi, found from `seed`.
// Its ends are at most 2^(2 - `w`) times the value apart, and the value is strictly between them.
//
// Let c be a number in the same interval between two poles of the gamma function as x, such that |c
// - x| <= r and |psi(c)| <= r. The derivative of ln|Gamma| is psi, which is increasing and 0 at x.
// So ln|Gamma| is least at x, and between c and x its derivative is at most |psi(c)| in absolute
// value, so that 0 <= ln|Gamma(c)| - ln|Gamma(x)| <= r^2. If r^2 <= 2^-`w`, |Gamma(x)| is at most
// |Gamma(c)|, and at least (1 - 2^-`w`)|Gamma(c)|. This means that the zero only has to be known to
// half the precision, and Gamma is only computed at a number that is known exactly.
//
// This replaces `gammaExtremumCore` from `AzBigExpFloat/GammaExtremumBracket.lean`, Azurite, which
// computes Gamma from an enclosure of x.
fn gamma_extremum_encl(
    n: &Natural,
    seed: (BigExponentFloat, BigExponentFloat, u64),
    w: u64,
    state: &LnGammaState,
) -> Bracket {
    let c = digamma_zero_approximation(n, seed, w.div_ceil(2), state).0;
    let y = gamma_helper(false, &c, w, Down).0;
    let ulp = power_of_2_integer(y.get_exponent().unwrap() - Integer::from(w));
    (
        y.sub_prec_round_ref_ref(&ulp, w + 1, Floor).0,
        y.add_prec_round(ulp, w + 1, Ceiling).0,
    )
}

crate_test_fn! {
    // An enclosure of the nth local extremum of the gamma function
    gamma_extremum_bracket(n: &Natural, w: u64) -> Bracket {
        gamma_extremum_encl(n, digamma_zero_seed(n), w, &LnGammaState::new(false))
    }
}

// The nth local extremum of the gamma function, rounded to `prec` bits with `rm`.
//
// It isn't known whether an extremum can be a number with few bits. If there were such an extremum,
// this would not terminate.
//
// This is equivalent to `gammaExtremumPrecRound` from `AzBigExpFloat/GammaExtremum.lean`, Azurite,
// except that Ziv's loop has no fuel.
pub(crate) fn gamma_extremum_helper(
    n: &Natural,
    prec: u64,
    rm: RoundingMode,
) -> (BigExponentFloat, Ordering) {
    assert_ne!(prec, 0);
    assert_ne!(rm, Exact, "Inexact gamma_extremum");
    let state = LnGammaState::new(false);
    let seed = digamma_zero_seed(n);
    ziv_loop_certified_from(
        &|w| gamma_extremum_encl(n, seed.clone(), w, &state),
        prec,
        rm,
        max(prec + 16, 32),
    )
}

impl BigExponentFloat {
    /// Returns an approximation of $\Gamma(x_n)$, the $n$th local extremum of the gamma function,
    /// with the given precision and rounded using the given [`RoundingMode`]. The [`Natural`] is
    /// taken by value. An [`Ordering`] is also returned, indicating whether the rounded value is
    /// less than or greater than the exact value of the extremum.
    ///
    /// $x_n$ is the $n$th zero of the digamma function, as defined in
    /// [`BigExponentFloat::digamma_zero_prec_round`]. $\Gamma(x_0) = 0.8856\ldots$ is the minimum
    /// of the gamma function on the positive real numbers. For $n > 0$, $\Gamma(x_n)$ is its only
    /// local extremum between $-n$ and $1-n$: a negative local maximum if $n$ is odd, and a
    /// positive local minimum if $n$ is even. $\Gamma(x_1) = -3.5446\ldots$, $\Gamma(x_2) =
    /// 2.3024\ldots$, and $|\Gamma(x_n)|$ is of the order of $1/n!$.
    ///
    /// $$
    /// f(n,p,m) = \Gamma(x_n)+\varepsilon.
    /// $$
    /// - If $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |\Gamma(x_n)|\rfloor-p+1}$.
    /// - If $m$ is `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2 |\Gamma(x_n)|\rfloor-p}$.
    ///
    /// Warning: $\ln|\Gamma(x_n)|$ is about $-n \ln n$, so an $n$ with $b$ bits takes about $b$
    /// bits of working precision beyond `prec`, and gives a result whose exponent has about $b$
    /// bits.
    ///
    /// Finding the result takes $\Gamma(x_n)$ not to be a rounding boundary, which is a number with
    /// at most `prec + 1` significant bits. Nothing suggests that this ever fails, but it is not
    /// even known whether $\Gamma(x_n)$ is irrational, and this function would not terminate if it
    /// did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::gamma_extremum_prec`] instead.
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
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec_round(Natural::ZERO, 100, Floor);
    /// assert_eq!(x.to_string(), "0.885603194410888700278815900582");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec_round(Natural::ZERO, 100, Ceiling);
    /// assert_eq!(x.to_string(), "0.88560319441088870027881590058300");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec_round(Natural::ONE, 100, Floor);
    /// assert_eq!(x.to_string(), "-3.5446436111550050891219639932782");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) =
    ///     BigExponentFloat::gamma_extremum_prec_round(Natural::from(1000u32), 100, Nearest);
    /// assert_eq!(x.to_string(), "4.820995856313731884232865486812e-2567");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gamma_extremum_prec_round(n: Natural, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        gamma_extremum_helper(&n, prec, rm)
    }

    /// Returns an approximation of $\Gamma(x_n)$, the $n$th local extremum of the gamma function,
    /// with the given precision and rounded using the given [`RoundingMode`]. The [`Natural`] is
    /// taken by reference. An [`Ordering`] is also returned, indicating whether the rounded value
    /// is less than or greater than the exact value of the extremum.
    ///
    /// $x_n$ is the $n$th zero of the digamma function, as defined in
    /// [`BigExponentFloat::digamma_zero_prec_round`]. $\Gamma(x_0) = 0.8856\ldots$ is the minimum
    /// of the gamma function on the positive real numbers. For $n > 0$, $\Gamma(x_n)$ is its only
    /// local extremum between $-n$ and $1-n$: a negative local maximum if $n$ is odd, and a
    /// positive local minimum if $n$ is even. $\Gamma(x_1) = -3.5446\ldots$, $\Gamma(x_2) =
    /// 2.3024\ldots$, and $|\Gamma(x_n)|$ is of the order of $1/n!$.
    ///
    /// $$
    /// f(n,p,m) = \Gamma(x_n)+\varepsilon.
    /// $$
    /// - If $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |\Gamma(x_n)|\rfloor-p+1}$.
    /// - If $m$ is `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2 |\Gamma(x_n)|\rfloor-p}$.
    ///
    /// Warning: $\ln|\Gamma(x_n)|$ is about $-n \ln n$, so an $n$ with $b$ bits takes about $b$
    /// bits of working precision beyond `prec`, and gives a result whose exponent has about $b$
    /// bits.
    ///
    /// Finding the result takes $\Gamma(x_n)$ not to be a rounding boundary, which is a number with
    /// at most `prec + 1` significant bits. Nothing suggests that this ever fails, but it is not
    /// even known whether $\Gamma(x_n)$ is irrational, and this function would not terminate if it
    /// did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`BigExponentFloat::gamma_extremum_prec_ref`] instead.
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
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec_round_ref(&Natural::ZERO, 100, Floor);
    /// assert_eq!(x.to_string(), "0.885603194410888700278815900582");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec_round_ref(&Natural::ZERO, 100, Ceiling);
    /// assert_eq!(x.to_string(), "0.88560319441088870027881590058300");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec_round_ref(&Natural::ONE, 100, Floor);
    /// assert_eq!(x.to_string(), "-3.5446436111550050891219639932782");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) =
    ///     BigExponentFloat::gamma_extremum_prec_round_ref(&Natural::from(1000u32), 100, Nearest);
    /// assert_eq!(x.to_string(), "4.820995856313731884232865486812e-2567");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn gamma_extremum_prec_round_ref(
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        gamma_extremum_helper(n, prec, rm)
    }

    /// Returns an approximation of $\Gamma(x_n)$, the $n$th local extremum of the gamma function,
    /// with the given precision and rounded to the nearest [`BigExponentFloat`] of that precision.
    /// The [`Natural`] is taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded value is less than or greater than the exact value of the extremum.
    ///
    /// See [`BigExponentFloat::gamma_extremum_prec_round`] for the definition of $x_n$.
    ///
    /// $$
    /// f(n,p) = \Gamma(x_n)+\varepsilon,
    /// $$
    /// where $|\varepsilon| < 2^{\lfloor\log_2 |\Gamma(x_n)|\rfloor-p}$.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::gamma_extremum_prec_round`] instead.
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
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec(Natural::ZERO, 100);
    /// assert_eq!(x.to_string(), "0.885603194410888700278815900582");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec(Natural::ONE, 100);
    /// assert_eq!(x.to_string(), "-3.544643611155005089121963993275");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec(Natural::TWO, 100);
    /// assert_eq!(x.to_string(), "2.3024072583396801358235820396244");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec(Natural::from(1000u32), 20);
    /// assert_eq!(x.to_string(), "4.820998e-2567");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn gamma_extremum_prec(n: Natural, prec: u64) -> (Self, Ordering) {
        gamma_extremum_helper(&n, prec, Nearest)
    }

    /// Returns an approximation of $\Gamma(x_n)$, the $n$th local extremum of the gamma function,
    /// with the given precision and rounded to the nearest [`BigExponentFloat`] of that precision.
    /// The [`Natural`] is taken by reference. An [`Ordering`] is also returned, indicating whether
    /// the rounded value is less than or greater than the exact value of the extremum.
    ///
    /// See [`BigExponentFloat::gamma_extremum_prec_round`] for the definition of $x_n$.
    ///
    /// $$
    /// f(n,p) = \Gamma(x_n)+\varepsilon,
    /// $$
    /// where $|\varepsilon| < 2^{\lfloor\log_2 |\Gamma(x_n)|\rfloor-p}$.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`BigExponentFloat::gamma_extremum_prec_round_ref`] instead.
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
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec_ref(&Natural::ZERO, 100);
    /// assert_eq!(x.to_string(), "0.885603194410888700278815900582");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec_ref(&Natural::ONE, 100);
    /// assert_eq!(x.to_string(), "-3.544643611155005089121963993275");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec_ref(&Natural::TWO, 100);
    /// assert_eq!(x.to_string(), "2.3024072583396801358235820396244");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = BigExponentFloat::gamma_extremum_prec_ref(&Natural::from(1000u32), 20);
    /// assert_eq!(x.to_string(), "4.820998e-2567");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn gamma_extremum_prec_ref(n: &Natural, prec: u64) -> (Self, Ordering) {
        gamma_extremum_helper(n, prec, Nearest)
    }
}
