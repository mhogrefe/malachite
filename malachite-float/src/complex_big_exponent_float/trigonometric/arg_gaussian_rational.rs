// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode;
use malachite_q::gaussian_rational::GaussianRational;

impl ComplexBigExponentFloat {
    /// Computes the argument of a [`GaussianRational`], in radians, rounding the result to the
    /// specified precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. The [`GaussianRational`] is taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded result is less than, equal to, or greater than the
    /// exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p+1}$.
    /// - If $\arg(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. See
    /// [`ComplexBigExponentFloat::arg_prec_round`] for a description of the argument. The argument
    /// of 0 is 0, and that of a negative real number is half a turn; a [`GaussianRational`] has no
    /// negative zeros, so that numbers on the branch cut have the same argument as those just above
    /// it.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_round(x.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::arg_gaussian_rational_prec_round(x.clone(), 5, Ceiling);
    /// assert_eq!(y.to_string(), "-0.75");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_round(x, 20, Nearest);
    /// assert_eq!(y.to_string(), "-0.7610130");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn arg_gaussian_rational_prec_round(
        x: GaussianRational,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::atan2_rational_prec_round(x.imaginary(), x.real(), prec, rm)
    }

    /// Computes the argument of a [`GaussianRational`], in radians, rounding the result to the
    /// specified precision and with the specified rounding mode, and returning the result as a
    /// [`BigExponentFloat`]. The [`GaussianRational`] is taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded result is less than, equal to, or greater than
    /// the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p+1}$.
    /// - If $\arg(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. See
    /// [`ComplexBigExponentFloat::arg_prec_round`] for a description of the argument. The argument
    /// of 0 is 0, and that of a negative real number is half a turn; a [`GaussianRational`] has no
    /// negative zeros, so that numbers on the branch cut have the same argument as those just above
    /// it.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&x, 5, Floor);
    /// assert_eq!(y.to_string(), "-0.781");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&x, 5, Ceiling);
    /// assert_eq!(y.to_string(), "-0.75");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&x, 20, Nearest);
    /// assert_eq!(y.to_string(), "-0.7610130");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn arg_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::atan2_rational_prec_round(x.imaginary(), x.real(), prec, rm)
    }

    /// Computes the argument of a [`GaussianRational`], in radians, rounding the result to the
    /// nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The [`GaussianRational`] is taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded result is less than, equal to, or greater than the
    /// exact result.
    ///
    /// $$
    /// f(x,p) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |\arg(x)|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. See
    /// [`ComplexBigExponentFloat::arg_prec_round`] for a description of the argument. The argument
    /// of 0 is 0, and that of a negative real number is half a turn; a [`GaussianRational`] has no
    /// negative zeros, so that numbers on the branch cut have the same argument as those just above
    /// it.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec(x.clone(), 5);
    /// assert_eq!(y.to_string(), "-0.75");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec(x, 20);
    /// assert_eq!(y.to_string(), "-0.7610130");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn arg_gaussian_rational_prec(
        x: GaussianRational,
        prec: u64,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::atan2_rational_prec(x.imaginary(), x.real(), prec)
    }

    /// Computes the argument of a [`GaussianRational`], in radians, rounding the result to the
    /// nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The [`GaussianRational`] is taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded result is less than, equal to, or greater than
    /// the exact result.
    ///
    /// $$
    /// f(x,p) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |\arg(x)|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. See
    /// [`ComplexBigExponentFloat::arg_prec_round`] for a description of the argument. The argument
    /// of 0 is 0, and that of a negative real number is half a turn; a [`GaussianRational`] has no
    /// negative zeros, so that numbers on the branch cut have the same argument as those just above
    /// it.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_ref(&x, 5);
    /// assert_eq!(y.to_string(), "-0.75");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_ref(&x, 20);
    /// assert_eq!(y.to_string(), "-0.7610130");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn arg_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec: u64,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::atan2_rational_prec(x.imaginary(), x.real(), prec)
    }

    /// Computes the argument of a [`GaussianRational`], measured in $u$ths of a turn, rounding the
    /// result to the specified precision and with the specified rounding mode, and returning the
    /// result as a [`BigExponentFloat`]. The [`GaussianRational`] is taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded result is less than, equal to,
    /// or greater than the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,p,m) = \frac{u\arg(x)}{2\pi}+\varepsilon.
    /// $$
    /// - If $u\arg(x)/(2\pi)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p+1}$.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. See
    /// [`ComplexBigExponentFloat::arg_with_period_prec_round`] for a description of the argument.
    /// The argument of 0 is 0, and that of a negative real number is half a turn; a
    /// [`GaussianRational`] has no negative zeros, so that numbers on the branch cut have the same
    /// argument as those just above it.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (y, o) =
    ///     ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(x, 360, 8, Exact);
    /// assert_eq!(y.to_string(), "135.0");
    /// assert_eq!(o, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     360,
    ///     5,
    ///     Floor,
    /// );
    /// assert_eq!(y.to_string(), "-44.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(
    ///     x.clone(),
    ///     360,
    ///     5,
    ///     Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "-42.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(
    ///     x, 360, 20, Nearest,
    /// );
    /// assert_eq!(y.to_string(), "-43.602844");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn arg_with_period_gaussian_rational_prec_round(
        x: GaussianRational,
        u: u64,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::atan2_with_period_rational_prec_round(
            x.imaginary(),
            x.real(),
            u,
            prec,
            rm,
        )
    }

    /// Computes the argument of a [`GaussianRational`], measured in $u$ths of a turn, rounding the
    /// result to the specified precision and with the specified rounding mode, and returning the
    /// result as a [`BigExponentFloat`]. The [`GaussianRational`] is taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded result is less than, equal to,
    /// or greater than the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,p,m) = \frac{u\arg(x)}{2\pi}+\varepsilon.
    /// $$
    /// - If $u\arg(x)/(2\pi)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p+1}$.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. See
    /// [`ComplexBigExponentFloat::arg_with_period_prec_round`] for a description of the argument.
    /// The argument of 0 is 0, and that of a negative real number is half a turn; a
    /// [`GaussianRational`] has no negative zeros, so that numbers on the branch cut have the same
    /// argument as those just above it.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
    ///     &x, 360, 8, Exact,
    /// );
    /// assert_eq!(y.to_string(), "135.0");
    /// assert_eq!(o, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
    ///     &x, 360, 5, Floor,
    /// );
    /// assert_eq!(y.to_string(), "-44.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
    ///     &x, 360, 5, Ceiling,
    /// );
    /// assert_eq!(y.to_string(), "-42.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
    ///     &x, 360, 20, Nearest,
    /// );
    /// assert_eq!(y.to_string(), "-43.602844");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn arg_with_period_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        u: u64,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::atan2_with_period_rational_prec_round(
            x.imaginary(),
            x.real(),
            u,
            prec,
            rm,
        )
    }

    /// Computes the argument of a [`GaussianRational`], measured in $u$ths of a turn, rounding the
    /// result to the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The [`GaussianRational`] is taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded result is less than, equal to, or greater than the
    /// exact result.
    ///
    /// $$
    /// f(x,u,p) = \frac{u\arg(x)}{2\pi}+\varepsilon.
    /// $$
    /// - If $u\arg(x)/(2\pi)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |u\arg(x)/(2\pi)|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. See
    /// [`ComplexBigExponentFloat::arg_with_period_prec_round`] for a description of the argument.
    /// The argument of 0 is 0, and that of a negative real number is half a turn; a
    /// [`GaussianRational`] has no negative zeros, so that numbers on the branch cut have the same
    /// argument as those just above it.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec(x, 360, 8);
    /// assert_eq!(y.to_string(), "135.0");
    /// assert_eq!(o, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec(x.clone(), 360, 5);
    /// assert_eq!(y.to_string(), "-44.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec(x, 360, 20);
    /// assert_eq!(y.to_string(), "-43.602844");
    /// assert_eq!(o, Less);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn arg_with_period_gaussian_rational_prec(
        x: GaussianRational,
        u: u64,
        prec: u64,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::atan2_with_period_rational_prec(x.imaginary(), x.real(), u, prec)
    }

    /// Computes the argument of a [`GaussianRational`], measured in $u$ths of a turn, rounding the
    /// result to the nearest value of the specified precision, and returning the result as a
    /// [`BigExponentFloat`]. The [`GaussianRational`] is taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded result is less than, equal to, or greater than
    /// the exact result.
    ///
    /// $$
    /// f(x,u,p) = \frac{u\arg(x)}{2\pi}+\varepsilon.
    /// $$
    /// - If $u\arg(x)/(2\pi)$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |u\arg(x)/(2\pi)|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. See
    /// [`ComplexBigExponentFloat::arg_with_period_prec_round`] for a description of the argument.
    /// The argument of 0 is 0, and that of a negative real number is half a turn; a
    /// [`GaussianRational`] has no negative zeros, so that numbers on the branch cut have the same
    /// argument as those just above it.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (y, o) =
    ///     ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(&x, 360, 8);
    /// assert_eq!(y.to_string(), "135.0");
    /// assert_eq!(o, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(&x, 360, 5);
    /// assert_eq!(y.to_string(), "-44.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(&x, 360, 20);
    /// assert_eq!(y.to_string(), "-43.602844");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn arg_with_period_gaussian_rational_prec_ref(
        x: &GaussianRational,
        u: u64,
        prec: u64,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::atan2_with_period_rational_prec(x.imaginary(), x.real(), u, prec)
    }

    /// Computes the argument of a [`GaussianRational`], measured in half-turns (multiples of
    /// $\pi$), rounding the result to the specified precision and with the specified rounding mode,
    /// and returning the result as a [`BigExponentFloat`]. The [`GaussianRational`] is taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded result is less than,
    /// equal to, or greater than the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \frac{\arg(x)}{\pi}+\varepsilon.
    /// $$
    /// - If $\arg(x)/\pi$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p+1}$.
    /// - If $\arg(x)/\pi$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. See
    /// [`ComplexBigExponentFloat::arg_pi_prec_round`] for a description of the argument. The
    /// argument of 0 is 0, and that of a negative real number is half a turn; a
    /// [`GaussianRational`] has no negative zeros, so that numbers on the branch cut have the same
    /// argument as those just above it.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_pi_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(x, 2, Exact);
    /// assert_eq!(y.to_string(), "0.75");
    /// assert_eq!(o, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(x.clone(), 5, Floor);
    /// assert_eq!(y.to_string(), "-0.25");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(x.clone(), 5, Ceiling);
    /// assert_eq!(y.to_string(), "-0.242");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(x, 20, Nearest);
    /// assert_eq!(y.to_string(), "-0.24223781");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn arg_pi_gaussian_rational_prec_round(
        x: GaussianRational,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::atan2_pi_rational_prec_round(x.imaginary(), x.real(), prec, rm)
    }

    /// Computes the argument of a [`GaussianRational`], measured in half-turns (multiples of
    /// $\pi$), rounding the result to the specified precision and with the specified rounding mode,
    /// and returning the result as a [`BigExponentFloat`]. The [`GaussianRational`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded result is less
    /// than, equal to, or greater than the exact result.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \frac{\arg(x)}{\pi}+\varepsilon.
    /// $$
    /// - If $\arg(x)/\pi$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p+1}$.
    /// - If $\arg(x)/\pi$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. See
    /// [`ComplexBigExponentFloat::arg_pi_prec_round`] for a description of the argument. The
    /// argument of 0 is 0, and that of a negative real number is half a turn; a
    /// [`GaussianRational`] has no negative zeros, so that numbers on the branch cut have the same
    /// argument as those just above it.
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_pi_gaussian_rational_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&x, 2, Exact);
    /// assert_eq!(y.to_string(), "0.75");
    /// assert_eq!(o, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&x, 5, Floor);
    /// assert_eq!(y.to_string(), "-0.25");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&x, 5, Ceiling);
    /// assert_eq!(y.to_string(), "-0.242");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) =
    ///     ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&x, 20, Nearest);
    /// assert_eq!(y.to_string(), "-0.24223781");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_pi_gaussian_rational_prec_round_ref(
        x: &GaussianRational,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::atan2_pi_rational_prec_round(x.imaginary(), x.real(), prec, rm)
    }

    /// Computes the argument of a [`GaussianRational`], measured in half-turns (multiples of
    /// $\pi$), rounding the result to the nearest value of the specified precision, and returning
    /// the result as a [`BigExponentFloat`]. The [`GaussianRational`] is taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded result is less than, equal to,
    /// or greater than the exact result.
    ///
    /// $$
    /// f(x,p) = \frac{\arg(x)}{\pi}+\varepsilon.
    /// $$
    /// - If $\arg(x)/\pi$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\arg(x)/\pi|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. See
    /// [`ComplexBigExponentFloat::arg_pi_prec_round`] for a description of the argument. The
    /// argument of 0 is 0, and that of a negative real number is half a turn; a
    /// [`GaussianRational`] has no negative zeros, so that numbers on the branch cut have the same
    /// argument as those just above it.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec(x, 2);
    /// assert_eq!(y.to_string(), "0.75");
    /// assert_eq!(o, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec(x.clone(), 5);
    /// assert_eq!(y.to_string(), "-0.242");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec(x, 20);
    /// assert_eq!(y.to_string(), "-0.24223781");
    /// assert_eq!(o, Greater);
    /// ```
    #[allow(clippy::needless_pass_by_value)]
    #[inline]
    pub fn arg_pi_gaussian_rational_prec(
        x: GaussianRational,
        prec: u64,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::atan2_pi_rational_prec(x.imaginary(), x.real(), prec)
    }

    /// Computes the argument of a [`GaussianRational`], measured in half-turns (multiples of
    /// $\pi$), rounding the result to the nearest value of the specified precision, and returning
    /// the result as a [`BigExponentFloat`]. The [`GaussianRational`] is taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded result is less than, equal to,
    /// or greater than the exact result.
    ///
    /// $$
    /// f(x,p) = \frac{\arg(x)}{\pi}+\varepsilon.
    /// $$
    /// - If $\arg(x)/\pi$ is zero, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\arg(x)/\pi|\rfloor-p}$.
    ///
    /// The [`GaussianRational`] is not rounded first, so the result is rounded only once. See
    /// [`ComplexBigExponentFloat::arg_pi_prec_round`] for a description of the argument. The
    /// argument of 0 is 0, and that of a negative real number is half a turn; a
    /// [`GaussianRational`] has no negative zeros, so that numbers on the branch cut have the same
    /// argument as those just above it.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the numerators and the denominator of `x`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use malachite_q::gaussian_rational::GaussianRational;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = GaussianRational::from_str("-1/3+i/3").unwrap();
    /// let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(&x, 2);
    /// assert_eq!(y.to_string(), "0.75");
    /// assert_eq!(o, Equal);
    ///
    /// let x = GaussianRational::from_str("3/5-4i/7").unwrap();
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(&x, 5);
    /// assert_eq!(y.to_string(), "-0.242");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(&x, 20);
    /// assert_eq!(y.to_string(), "-0.24223781");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_pi_gaussian_rational_prec_ref(
        x: &GaussianRational,
        prec: u64,
    ) -> (BigExponentFloat, Ordering) {
        BigExponentFloat::atan2_pi_rational_prec(x.imaginary(), x.real(), prec)
    }
}
