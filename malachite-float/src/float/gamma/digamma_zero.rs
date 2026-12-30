// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::conversion::float_from_big_exponent_float::*;
use crate::big_exponent_float::gamma::digamma_zero::digamma_zero_helper;
use crate::{Float, emulate_constant_to_float_fn};
use core::cmp::Ordering;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_nz::natural::Natural;

impl Float {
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
    /// The output has precision `prec`.
    ///
    /// Overflow:
    /// - If $f(n,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Floor`, `Up`, or `Nearest`, $-\infty$ is
    ///   returned instead.
    /// - If $f(n,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Ceiling` or `Down`, $-(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead, where $p$ is `prec`.
    ///
    /// Finding the result takes $x_n$ not to be a rounding boundary, which is a number with at most
    /// `prec + 1` significant bits. Nothing suggests that this ever fails, but it is not even known
    /// whether $x_n$ is irrational, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::digamma_zero_prec`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = Float::digamma_zero_prec_round(Natural::ZERO, 100, Floor);
    /// assert_eq!(x.to_string(), "1.4616321449683623412626595423252");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::digamma_zero_prec_round(Natural::ZERO, 100, Ceiling);
    /// assert_eq!(x.to_string(), "1.4616321449683623412626595423268");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = Float::digamma_zero_prec_round(Natural::ONE, 100, Floor);
    /// assert_eq!(x.to_string(), "-0.50408300826445540925826930453332");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::digamma_zero_prec_round(Natural::from(1000u32), 100, Nearest);
    /// assert_eq!(x.to_string(), "-999.86414150894356586566899762749");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn digamma_zero_prec_round(n: Natural, prec: u64, rm: RoundingMode) -> (Self, Ordering) {
        let (x, o) = digamma_zero_helper(&n, prec, rm);
        float_from_rounded_big_exponent_float(x, o, prec, rm)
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
    /// The output has precision `prec`.
    ///
    /// Overflow:
    /// - If $f(n,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Floor`, `Up`, or `Nearest`, $-\infty$ is
    ///   returned instead.
    /// - If $f(n,p,m)\leq -2^{2^{30}-1}$ and $m$ is `Ceiling` or `Down`, $-(1-(1/2)^p)2^{2^{30}-1}$
    ///   is returned instead, where $p$ is `prec`.
    ///
    /// Finding the result takes $x_n$ not to be a rounding boundary, which is a number with at most
    /// `prec + 1` significant bits. Nothing suggests that this ever fails, but it is not even known
    /// whether $x_n$ is irrational, and this function would not terminate if it did fail.
    ///
    /// If you know you'll be using `Nearest`, consider using [`Float::digamma_zero_prec_ref`]
    /// instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = Float::digamma_zero_prec_round_ref(&Natural::ZERO, 100, Floor);
    /// assert_eq!(x.to_string(), "1.4616321449683623412626595423252");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::digamma_zero_prec_round_ref(&Natural::ZERO, 100, Ceiling);
    /// assert_eq!(x.to_string(), "1.4616321449683623412626595423268");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = Float::digamma_zero_prec_round_ref(&Natural::ONE, 100, Floor);
    /// assert_eq!(x.to_string(), "-0.50408300826445540925826930453332");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::digamma_zero_prec_round_ref(&Natural::from(1000u32), 100, Nearest);
    /// assert_eq!(x.to_string(), "-999.86414150894356586566899762749");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_zero_prec_round_ref(
        n: &Natural,
        prec: u64,
        rm: RoundingMode,
    ) -> (Self, Ordering) {
        let (x, o) = digamma_zero_helper(n, prec, rm);
        float_from_rounded_big_exponent_float(x, o, prec, rm)
    }

    /// Returns an approximation of $x_n$, the $n$th zero of the digamma function, with the given
    /// precision and rounded to the nearest [`Float`] of that precision. The [`Natural`] is taken
    /// by value. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than or greater than the exact value of the zero.
    ///
    /// See [`Float::digamma_zero_prec_round`] for the definition of $x_n$ and for overflow.
    ///
    /// $$
    /// f(n,p) = x_n+\varepsilon,
    /// $$
    /// where $|\varepsilon| < 2^{\lfloor\log_2 |x_n|\rfloor-p}$.
    ///
    /// The output has precision `prec`.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::digamma_zero_prec_round`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = Float::digamma_zero_prec(Natural::ZERO, 100);
    /// assert_eq!(x.to_string(), "1.4616321449683623412626595423252");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::digamma_zero_prec(Natural::ONE, 100);
    /// assert_eq!(x.to_string(), "-0.50408300826445540925826930453332");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::digamma_zero_prec(Natural::TWO, 100);
    /// assert_eq!(x.to_string(), "-1.5734984731623904587782860436897");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = Float::digamma_zero_prec(Natural::from(1000u32), 20);
    /// assert_eq!(x.to_string(), "-999.86426");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_zero_prec(n: Natural, prec: u64) -> (Self, Ordering) {
        Self::digamma_zero_prec_round(n, prec, Nearest)
    }

    /// Returns an approximation of $x_n$, the $n$th zero of the digamma function, with the given
    /// precision and rounded to the nearest [`Float`] of that precision. The [`Natural`] is taken
    /// by reference. An [`Ordering`] is also returned, indicating whether the rounded value is less
    /// than or greater than the exact value of the zero.
    ///
    /// See [`Float::digamma_zero_prec_round`] for the definition of $x_n$ and for overflow.
    ///
    /// $$
    /// f(n,p) = x_n+\varepsilon,
    /// $$
    /// where $|\varepsilon| < 2^{\lfloor\log_2 |x_n|\rfloor-p}$.
    ///
    /// The output has precision `prec`.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`Float::digamma_zero_prec_round_ref`] instead.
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
    /// use malachite_float::Float;
    /// use malachite_nz::natural::Natural;
    /// use std::cmp::Ordering::*;
    ///
    /// let (x, o) = Float::digamma_zero_prec_ref(&Natural::ZERO, 100);
    /// assert_eq!(x.to_string(), "1.4616321449683623412626595423252");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::digamma_zero_prec_ref(&Natural::ONE, 100);
    /// assert_eq!(x.to_string(), "-0.50408300826445540925826930453332");
    /// assert_eq!(o, Less);
    ///
    /// let (x, o) = Float::digamma_zero_prec_ref(&Natural::TWO, 100);
    /// assert_eq!(x.to_string(), "-1.5734984731623904587782860436897");
    /// assert_eq!(o, Greater);
    ///
    /// let (x, o) = Float::digamma_zero_prec_ref(&Natural::from(1000u32), 20);
    /// assert_eq!(x.to_string(), "-999.86426");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn digamma_zero_prec_ref(n: &Natural, prec: u64) -> (Self, Ordering) {
        Self::digamma_zero_prec_round_ref(n, prec, Nearest)
    }
}

/// Computes $x_n$, the $n$th zero of the digamma function, returning a primitive float. The
/// [`Natural`] is taken by reference.
///
/// $x_0 = 1.4616\ldots$ is the only positive zero, and for $n > 0$, $x_n$ is the only zero between
/// $-n$ and $1-n$. See [`Float::digamma_zero_prec_round`] for details.
///
/// $$
/// f(n) = x_n+\varepsilon,
/// $$
/// where $|\varepsilon| < 2^{\lfloor\log_2 |x_n|\rfloor-p}$ and $p$ is the precision of the output
/// (24 if `T` is a [`f32`] and 53 if `T` is a [`f64`]).
///
/// The result is $-\infty$ if $n$ is so large that it overflows.
///
/// # Worst-case complexity
/// $T(m) = O(m)$
///
/// $M(m) = O(m)$
///
/// where $T$ is time, $M$ is additional memory, and $m$ is `n.significant_bits()`.
///
/// # Examples
/// ```
/// use malachite_base::num::basic::traits::{One, Zero};
/// use malachite_base::num::float::NiceFloat;
/// use malachite_float::float::gamma::digamma_zero::primitive_float_digamma_zero;
/// use malachite_nz::natural::Natural;
///
/// assert_eq!(
///     NiceFloat(primitive_float_digamma_zero::<f32>(&Natural::ZERO)),
///     NiceFloat(1.4616321)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_digamma_zero::<f64>(&Natural::ZERO)),
///     NiceFloat(1.4616321449683622)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_digamma_zero::<f64>(&Natural::ONE)),
///     NiceFloat(-0.5040830082644554)
/// );
/// assert_eq!(
///     NiceFloat(primitive_float_digamma_zero::<f64>(&Natural::from(1000u32))),
///     NiceFloat(-999.8641415089436)
/// );
/// ```
#[inline]
#[allow(clippy::type_repetition_in_bounds)]
pub fn primitive_float_digamma_zero<T: PrimitiveFloat>(n: &Natural) -> T
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    emulate_constant_to_float_fn(|prec| Float::digamma_zero_prec_ref(n, prec))
}
