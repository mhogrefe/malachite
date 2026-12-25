// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::BigExponentFloat;
use crate::complex_big_exponent_float::ComplexBigExponentFloat;
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode;

impl ComplexBigExponentFloat {
    /// Computes the argument of a [`ComplexBigExponentFloat`], in radians, rounding the result to
    /// the specified precision and with the specified rounding mode. The
    /// [`ComplexBigExponentFloat`] is taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded result is less than, equal to, or greater than the exact result.
    /// Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p+1}$.
    /// - If $\arg(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-\pi,\pi]$. The branch cut is the negative real axis. Since
    /// there is no negative zero, the values on the axis have the same argument as those just above
    /// it.
    ///
    /// Special cases:
    /// - $f(a+bi,p,m)=\text{NaN}$ if $a$ or $b$ is NaN
    /// - $f(0,p,m)=0$
    /// - $f(a,p,m)=0$ if $a>0$, and $\pi$ if $a<0$
    /// - $f(bi,p,m)=\pi/2$ if $b>0$, and $-\pi/2$ if $b<0$
    /// - $f(a\pm\infty i,p,m)=\pm\pi/2$ if $a$ is finite
    /// - $f(\infty\pm\infty i,p,m)=\pm\pi/4$ and $f(-\infty\pm\infty i,p,m)=\pm3\pi/4$
    /// - $f(\infty+bi,p,m)=0$ if $b$ is finite
    /// - $f(-\infty+bi,p,m)=\pi$ if $b$ is finite and $b\geq0$, and $-\pi$ if $b$ is finite and
    ///   $b<0$
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexBigExponentFloat::arg_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits (which is only possible if it is zero or NaN).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().arg_prec_round(5, Floor);
    /// assert_eq!(y.to_string(), "-1.5");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().arg_prec_round(5, Ceiling);
    /// assert_eq!(y.to_string(), "-1.44");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.clone().arg_prec_round(5, Nearest);
    /// assert_eq!(y.to_string(), "-1.44");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.clone().arg_prec_round(20, Floor);
    /// assert_eq!(y.to_string(), "-1.448780");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().arg_prec_round(20, Ceiling);
    /// assert_eq!(y.to_string(), "-1.4487782");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_prec_round(20, Nearest);
    /// assert_eq!(y.to_string(), "-1.4487782");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_prec_round(self, prec: u64, rm: RoundingMode) -> (BigExponentFloat, Ordering) {
        self.imaginary.atan2_prec_round(self.real, prec, rm)
    }

    /// Computes the argument of a [`ComplexBigExponentFloat`], in radians, rounding the result to
    /// the specified precision and with the specified rounding mode. The
    /// [`ComplexBigExponentFloat`] is taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded result is less than, equal to, or greater than the exact
    /// result. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p+1}$.
    /// - If $\arg(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-\pi,\pi]$. The branch cut is the negative real axis. Since
    /// there is no negative zero, the values on the axis have the same argument as those just above
    /// it.
    ///
    /// Special cases:
    /// - $f(a+bi,p,m)=\text{NaN}$ if $a$ or $b$ is NaN
    /// - $f(0,p,m)=0$
    /// - $f(a,p,m)=0$ if $a>0$, and $\pi$ if $a<0$
    /// - $f(bi,p,m)=\pi/2$ if $b>0$, and $-\pi/2$ if $b<0$
    /// - $f(a\pm\infty i,p,m)=\pm\pi/2$ if $a$ is finite
    /// - $f(\infty\pm\infty i,p,m)=\pm\pi/4$ and $f(-\infty\pm\infty i,p,m)=\pm3\pi/4$
    /// - $f(\infty+bi,p,m)=0$ if $b$ is finite
    /// - $f(-\infty+bi,p,m)=\pi$ if $b$ is finite and $b\geq0$, and $-\pi$ if $b$ is finite and
    ///   $b<0$
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexBigExponentFloat::arg_prec`]
    /// instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero, or if `rm` is `Exact` but the result cannot be represented exactly
    /// with `prec` bits (which is only possible if it is zero or NaN).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.arg_prec_round_ref(5, Floor);
    /// assert_eq!(y.to_string(), "-1.5");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_prec_round_ref(5, Ceiling);
    /// assert_eq!(y.to_string(), "-1.44");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_prec_round_ref(5, Nearest);
    /// assert_eq!(y.to_string(), "-1.44");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_prec_round_ref(20, Floor);
    /// assert_eq!(y.to_string(), "-1.448780");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_prec_round_ref(20, Ceiling);
    /// assert_eq!(y.to_string(), "-1.4487782");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_prec_round_ref(20, Nearest);
    /// assert_eq!(y.to_string(), "-1.4487782");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (BigExponentFloat, Ordering) {
        self.imaginary
            .atan2_prec_round_ref_ref(&self.real, prec, rm)
    }

    /// Computes the argument of a [`ComplexBigExponentFloat`], in radians, rounding the result to
    /// the nearest value of the specified precision. The [`ComplexBigExponentFloat`] is taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded result is less than,
    /// equal to, or greater than the exact result. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,p) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |\arg(x)|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-\pi,\pi]$. The branch cut is the negative real axis. Since
    /// there is no negative zero, the values on the axis have the same argument as those just above
    /// it.
    ///
    /// See [`ComplexBigExponentFloat::arg_prec_round`] for the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().arg_prec(5);
    /// assert_eq!(y.to_string(), "-1.44");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_prec(20);
    /// assert_eq!(y.to_string(), "-1.4487782");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_prec(self, prec: u64) -> (BigExponentFloat, Ordering) {
        self.imaginary.atan2_prec(self.real, prec)
    }

    /// Computes the argument of a [`ComplexBigExponentFloat`], in radians, rounding the result to
    /// the nearest value of the specified precision. The [`ComplexBigExponentFloat`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded result is less
    /// than, equal to, or greater than the exact result. Although `NaN`s are not comparable to any
    /// [`BigExponentFloat`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,p) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |\arg(x)|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-\pi,\pi]$. The branch cut is the negative real axis. Since
    /// there is no negative zero, the values on the axis have the same argument as those just above
    /// it.
    ///
    /// See [`ComplexBigExponentFloat::arg_prec_round`] for the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.arg_prec_ref(5);
    /// assert_eq!(y.to_string(), "-1.44");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_prec_ref(20);
    /// assert_eq!(y.to_string(), "-1.4487782");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_prec_ref(&self, prec: u64) -> (BigExponentFloat, Ordering) {
        self.imaginary.atan2_prec_ref_ref(&self.real, prec)
    }

    /// Computes the argument of a [`ComplexBigExponentFloat`], measured in $u$ths of a turn,
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`ComplexBigExponentFloat`] is taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded result is less than, equal to, or greater than the exact result.
    /// Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,p,m) = \frac{u\arg(x)}{2\pi}+\varepsilon.
    /// $$
    /// - If $u\arg(x)/(2\pi)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p+1}$.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-u/2,u/2]$. The branch cut is the negative real axis. Since
    /// there is no negative zero, the values on the axis have the same argument as those just above
    /// it.
    ///
    /// Special cases:
    /// - $f(a+bi,u,p,m)=\text{NaN}$ if $a$ or $b$ is NaN
    /// - $f(0,u,p,m)=0$
    /// - $f(a,u,p,m)=0$ if $a>0$, and $u/2$ if $a<0$
    /// - $f(bi,u,p,m)=u/4$ if $b>0$, and $-u/4$ if $b<0$
    /// - $f(a\pm\infty i,u,p,m)=\pmu/4$ if $a$ is finite
    /// - $f(\infty\pm\infty i,u,p,m)=\pmu/8$ and $f(-\infty\pm\infty i,u,p,m)=\pm3u/8$
    /// - $f(\infty+bi,u,p,m)=0$ if $b$ is finite
    /// - $f(-\infty+bi,u,p,m)=u/2$ if $b$ is finite and $b\geq0$, and $-u/2$ if $b$ is finite and
    ///   $b<0$
    /// - $f(x,0,p,m)$ is a zero if $x$ has no NaN part
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_with_period_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexBigExponentFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_with_period_prec_round(360, 10, Exact);
    /// assert_eq!(y.to_string(), "135.0");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().arg_with_period_prec_round(360, 5, Floor);
    /// assert_eq!(y.to_string(), "-84.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().arg_with_period_prec_round(360, 5, Ceiling);
    /// assert_eq!(y.to_string(), "-80.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.clone().arg_with_period_prec_round(360, 5, Nearest);
    /// assert_eq!(y.to_string(), "-84.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().arg_with_period_prec_round(360, 20, Floor);
    /// assert_eq!(y.to_string(), "-83.00903");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().arg_with_period_prec_round(360, 20, Ceiling);
    /// assert_eq!(y.to_string(), "-83.008911");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_with_period_prec_round(360, 20, Nearest);
    /// assert_eq!(y.to_string(), "-83.008911");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_with_period_prec_round(
        self,
        u: u64,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        self.imaginary
            .atan2_with_period_prec_round(self.real, u, prec, rm)
    }

    /// Computes the argument of a [`ComplexBigExponentFloat`], measured in $u$ths of a turn,
    /// rounding the result to the specified precision and with the specified rounding mode. The
    /// [`ComplexBigExponentFloat`] is taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded result is less than, equal to, or greater than the exact
    /// result. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,p,m) = \frac{u\arg(x)}{2\pi}+\varepsilon.
    /// $$
    /// - If $u\arg(x)/(2\pi)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p+1}$.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-u/2,u/2]$. The branch cut is the negative real axis. Since
    /// there is no negative zero, the values on the axis have the same argument as those just above
    /// it.
    ///
    /// Special cases:
    /// - $f(a+bi,u,p,m)=\text{NaN}$ if $a$ or $b$ is NaN
    /// - $f(0,u,p,m)=0$
    /// - $f(a,u,p,m)=0$ if $a>0$, and $u/2$ if $a<0$
    /// - $f(bi,u,p,m)=u/4$ if $b>0$, and $-u/4$ if $b<0$
    /// - $f(a\pm\infty i,u,p,m)=\pmu/4$ if $a$ is finite
    /// - $f(\infty\pm\infty i,u,p,m)=\pmu/8$ and $f(-\infty\pm\infty i,u,p,m)=\pm3u/8$
    /// - $f(\infty+bi,u,p,m)=0$ if $b$ is finite
    /// - $f(-\infty+bi,u,p,m)=u/2$ if $b$ is finite and $b\geq0$, and $-u/2$ if $b$ is finite and
    ///   $b<0$
    /// - $f(x,0,p,m)$ is a zero if $x$ has no NaN part
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_with_period_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexBigExponentFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_with_period_prec_round_ref(360, 10, Exact);
    /// assert_eq!(y.to_string(), "135.0");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.arg_with_period_prec_round_ref(360, 5, Floor);
    /// assert_eq!(y.to_string(), "-84.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_with_period_prec_round_ref(360, 5, Ceiling);
    /// assert_eq!(y.to_string(), "-80.0");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_with_period_prec_round_ref(360, 5, Nearest);
    /// assert_eq!(y.to_string(), "-84.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_with_period_prec_round_ref(360, 20, Floor);
    /// assert_eq!(y.to_string(), "-83.00903");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_with_period_prec_round_ref(360, 20, Ceiling);
    /// assert_eq!(y.to_string(), "-83.008911");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_with_period_prec_round_ref(360, 20, Nearest);
    /// assert_eq!(y.to_string(), "-83.008911");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_with_period_prec_round_ref(
        &self,
        u: u64,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        self.imaginary
            .atan2_with_period_prec_round_ref_ref(&self.real, u, prec, rm)
    }

    /// Computes the argument of a [`ComplexBigExponentFloat`], measured in $u$ths of a turn,
    /// rounding the result to the nearest value of the specified precision. The
    /// [`ComplexBigExponentFloat`] is taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded result is less than, equal to, or greater than the exact result.
    /// Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,u,p) = \frac{u\arg(x)}{2\pi}+\varepsilon.
    /// $$
    /// - If $u\arg(x)/(2\pi)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |u\arg(x)/(2\pi)|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-u/2,u/2]$. The branch cut is the negative real axis. Since
    /// there is no negative zero, the values on the axis have the same argument as those just above
    /// it.
    ///
    /// See [`ComplexBigExponentFloat::arg_with_period_prec_round`] for the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexBigExponentFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_with_period_prec(360, 10);
    /// assert_eq!(y.to_string(), "135.0");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().arg_with_period_prec(360, 5);
    /// assert_eq!(y.to_string(), "-84.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_with_period_prec(360, 20);
    /// assert_eq!(y.to_string(), "-83.008911");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_with_period_prec(self, u: u64, prec: u64) -> (BigExponentFloat, Ordering) {
        self.imaginary.atan2_with_period_prec(self.real, u, prec)
    }

    /// Computes the argument of a [`ComplexBigExponentFloat`], measured in $u$ths of a turn,
    /// rounding the result to the nearest value of the specified precision. The
    /// [`ComplexBigExponentFloat`] is taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded result is less than, equal to, or greater than the exact
    /// result. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,u,p) = \frac{u\arg(x)}{2\pi}+\varepsilon.
    /// $$
    /// - If $u\arg(x)/(2\pi)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |u\arg(x)/(2\pi)|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-u/2,u/2]$. The branch cut is the negative real axis. Since
    /// there is no negative zero, the values on the axis have the same argument as those just above
    /// it.
    ///
    /// See [`ComplexBigExponentFloat::arg_with_period_prec_round`] for the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexBigExponentFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_with_period_prec_ref(360, 10);
    /// assert_eq!(y.to_string(), "135.0");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.arg_with_period_prec_ref(360, 5);
    /// assert_eq!(y.to_string(), "-84.0");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_with_period_prec_ref(360, 20);
    /// assert_eq!(y.to_string(), "-83.008911");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_with_period_prec_ref(&self, u: u64, prec: u64) -> (BigExponentFloat, Ordering) {
        self.imaginary
            .atan2_with_period_prec_ref_ref(&self.real, u, prec)
    }

    /// Computes the argument of a [`ComplexBigExponentFloat`], divided by $\pi$; that is, measured
    /// in half-turns, rounding the result to the specified precision and with the specified
    /// rounding mode. The [`ComplexBigExponentFloat`] is taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded result is less than, equal to, or greater than the
    /// exact result. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \frac{\arg(x)}{\pi}+\varepsilon.
    /// $$
    /// - If $\arg(x)/\pi$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p+1}$.
    /// - If $\arg(x)/\pi$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-1,1]$. The branch cut is the negative real axis. Since there
    /// is no negative zero, the values on the axis have the same argument as those just above it.
    ///
    /// Special cases:
    /// - $f(a+bi,p,m)=\text{NaN}$ if $a$ or $b$ is NaN
    /// - $f(0,p,m)=0$
    /// - $f(a,p,m)=0$ if $a>0$, and $1$ if $a<0$
    /// - $f(bi,p,m)=1/2$ if $b>0$, and $-1/2$ if $b<0$
    /// - $f(a\pm\infty i,p,m)=\pm1/2$ if $a$ is finite
    /// - $f(\infty\pm\infty i,p,m)=\pm1/4$ and $f(-\infty\pm\infty i,p,m)=\pm3/4$
    /// - $f(\infty+bi,p,m)=0$ if $b$ is finite
    /// - $f(-\infty+bi,p,m)=1$ if $b$ is finite and $b\geq0$, and $-1$ if $b$ is finite and $b<0$
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_pi_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexBigExponentFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_pi_prec_round(10, Exact);
    /// assert_eq!(y.to_string(), "0.75");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().arg_pi_prec_round(5, Floor);
    /// assert_eq!(y.to_string(), "-0.469");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().arg_pi_prec_round(5, Ceiling);
    /// assert_eq!(y.to_string(), "-0.453");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.clone().arg_pi_prec_round(5, Nearest);
    /// assert_eq!(y.to_string(), "-0.469");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().arg_pi_prec_round(20, Floor);
    /// assert_eq!(y.to_string(), "-0.46116114");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().arg_pi_prec_round(20, Ceiling);
    /// assert_eq!(y.to_string(), "-0.4611607");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_pi_prec_round(20, Nearest);
    /// assert_eq!(y.to_string(), "-0.4611607");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_pi_prec_round(self, prec: u64, rm: RoundingMode) -> (BigExponentFloat, Ordering) {
        self.imaginary.atan2_pi_prec_round(self.real, prec, rm)
    }

    /// Computes the argument of a [`ComplexBigExponentFloat`], divided by $\pi$; that is, measured
    /// in half-turns, rounding the result to the specified precision and with the specified
    /// rounding mode. The [`ComplexBigExponentFloat`] is taken by reference. An [`Ordering`] is
    /// also returned, indicating whether the rounded result is less than, equal to, or greater than
    /// the exact result. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever
    /// this function returns a `NaN` it also returns `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p,m) = \frac{\arg(x)}{\pi}+\varepsilon.
    /// $$
    /// - If $\arg(x)/\pi$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p+1}$.
    /// - If $\arg(x)/\pi$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-1,1]$. The branch cut is the negative real axis. Since there
    /// is no negative zero, the values on the axis have the same argument as those just above it.
    ///
    /// Special cases:
    /// - $f(a+bi,p,m)=\text{NaN}$ if $a$ or $b$ is NaN
    /// - $f(0,p,m)=0$
    /// - $f(a,p,m)=0$ if $a>0$, and $1$ if $a<0$
    /// - $f(bi,p,m)=1/2$ if $b>0$, and $-1/2$ if $b<0$
    /// - $f(a\pm\infty i,p,m)=\pm1/2$ if $a$ is finite
    /// - $f(\infty\pm\infty i,p,m)=\pm1/4$ and $f(-\infty\pm\infty i,p,m)=\pm3/4$
    /// - $f(\infty+bi,p,m)=0$ if $b$ is finite
    /// - $f(-\infty+bi,p,m)=1$ if $b$ is finite and $b\geq0$, and $-1$ if $b$ is finite and $b<0$
    ///
    /// If you know you'll be using `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_pi_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of `self`.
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
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexBigExponentFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_pi_prec_round_ref(10, Exact);
    /// assert_eq!(y.to_string(), "0.75");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.arg_pi_prec_round_ref(5, Floor);
    /// assert_eq!(y.to_string(), "-0.469");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_pi_prec_round_ref(5, Ceiling);
    /// assert_eq!(y.to_string(), "-0.453");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_pi_prec_round_ref(5, Nearest);
    /// assert_eq!(y.to_string(), "-0.469");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_pi_prec_round_ref(20, Floor);
    /// assert_eq!(y.to_string(), "-0.46116114");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_pi_prec_round_ref(20, Ceiling);
    /// assert_eq!(y.to_string(), "-0.4611607");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_pi_prec_round_ref(20, Nearest);
    /// assert_eq!(y.to_string(), "-0.4611607");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_pi_prec_round_ref(
        &self,
        prec: u64,
        rm: RoundingMode,
    ) -> (BigExponentFloat, Ordering) {
        self.imaginary
            .atan2_pi_prec_round_ref_ref(&self.real, prec, rm)
    }

    /// Computes the argument of a [`ComplexBigExponentFloat`], divided by $\pi$; that is, measured
    /// in half-turns, rounding the result to the nearest value of the specified precision. The
    /// [`ComplexBigExponentFloat`] is taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded result is less than, equal to, or greater than the exact result.
    /// Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,p) = \frac{\arg(x)}{\pi}+\varepsilon.
    /// $$
    /// - If $\arg(x)/\pi$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\arg(x)/\pi|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-1,1]$. The branch cut is the negative real axis. Since there
    /// is no negative zero, the values on the axis have the same argument as those just above it.
    ///
    /// See [`ComplexBigExponentFloat::arg_pi_prec_round`] for the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexBigExponentFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_pi_prec(10);
    /// assert_eq!(y.to_string(), "0.75");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().arg_pi_prec(5);
    /// assert_eq!(y.to_string(), "-0.469");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_pi_prec(20);
    /// assert_eq!(y.to_string(), "-0.4611607");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_pi_prec(self, prec: u64) -> (BigExponentFloat, Ordering) {
        self.imaginary.atan2_pi_prec(self.real, prec)
    }

    /// Computes the argument of a [`ComplexBigExponentFloat`], divided by $\pi$; that is, measured
    /// in half-turns, rounding the result to the nearest value of the specified precision. The
    /// [`ComplexBigExponentFloat`] is taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded result is less than, equal to, or greater than the exact
    /// result. Although `NaN`s are not comparable to any [`BigExponentFloat`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,p) = \frac{\arg(x)}{\pi}+\varepsilon.
    /// $$
    /// - If $\arg(x)/\pi$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\arg(x)/\pi|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-1,1]$. The branch cut is the negative real axis. Since there
    /// is no negative zero, the values on the axis have the same argument as those just above it.
    ///
    /// See [`ComplexBigExponentFloat::arg_pi_prec_round`] for the special cases.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexBigExponentFloat::arg_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `prec`, and $m$ is the maximum of the
    /// numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexBigExponentFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexBigExponentFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_pi_prec_ref(10);
    /// assert_eq!(y.to_string(), "0.75");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.arg_pi_prec_ref(5);
    /// assert_eq!(y.to_string(), "-0.469");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_pi_prec_ref(20);
    /// assert_eq!(y.to_string(), "-0.4611607");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_pi_prec_ref(&self, prec: u64) -> (BigExponentFloat, Ordering) {
        self.imaginary.atan2_pi_prec_ref_ref(&self.real, prec)
    }
}
