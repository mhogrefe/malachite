// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexFloat, Float};
use core::cmp::Ordering;
use malachite_base::num::trigonometric::traits::{Arg, Atan2};
use malachite_base::rounding_modes::RoundingMode;

impl ComplexFloat {
    /// Computes the argument of a [`ComplexFloat`], in radians, rounding the result to the
    /// specified precision and with the specified rounding mode. The [`ComplexFloat`] is taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded result is less than,
    /// equal to, or greater than the exact result. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// rounding, the result is in $[-\pi,\pi]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// Special cases:
    /// - $f(a+bi,p,m)=\text{NaN}$ if $a$ or $b$ is NaN
    /// - $f(a\pm0.0i,p,m)=\pm0.0$ if $a>0$ or $a=0.0$
    /// - $f(a\pm0.0i,p,m)=\pm\pi$ if $a<0$ or $a=-0.0$
    /// - $f(\pm0.0+bi,p,m)=\pi/2$ if $b>0$, and $-\pi/2$ if $b<0$
    /// - $f(a\pm\infty i,p,m)=\pm\pi/2$ if $a$ is finite
    /// - $f(\infty\pm\infty i,p,m)=\pm\pi/4$ and $f(-\infty\pm\infty i,p,m)=\pm3\pi/4$
    /// - $f(\infty+bi,p,m)=\pm0.0$ and $f(-\infty+bi,p,m)=\pm\pi$ if $b$ is finite, with the sign
    ///   of $b$
    ///
    /// Underflow is handled as in [`Float::atan2_prec_round`](crate::Float::atan2_prec_round).
    /// Overflow is not possible.
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexFloat::arg_prec`] instead. If
    /// you know that your target precision is the maximum precision of the parts of the input,
    /// consider using [`ComplexFloat::arg_round`] instead. If both of these things are true,
    /// consider using [`ComplexFloat::arg`](malachite_base::num::trigonometric::traits::Arg::arg)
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().arg_prec_round(5, Floor);
    /// assert_eq!(y.to_string(), "-1.50");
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
    /// assert_eq!(y.to_string(), "-1.4487801");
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
    pub fn arg_prec_round(self, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
        self.imaginary.atan2_prec_round(self.real, prec, rm)
    }

    /// Computes the argument of a [`ComplexFloat`], in radians, rounding the result to the
    /// specified precision and with the specified rounding mode. The [`ComplexFloat`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded result is less
    /// than, equal to, or greater than the exact result. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// rounding, the result is in $[-\pi,\pi]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// Special cases:
    /// - $f(a+bi,p,m)=\text{NaN}$ if $a$ or $b$ is NaN
    /// - $f(a\pm0.0i,p,m)=\pm0.0$ if $a>0$ or $a=0.0$
    /// - $f(a\pm0.0i,p,m)=\pm\pi$ if $a<0$ or $a=-0.0$
    /// - $f(\pm0.0+bi,p,m)=\pi/2$ if $b>0$, and $-\pi/2$ if $b<0$
    /// - $f(a\pm\infty i,p,m)=\pm\pi/2$ if $a$ is finite
    /// - $f(\infty\pm\infty i,p,m)=\pm\pi/4$ and $f(-\infty\pm\infty i,p,m)=\pm3\pi/4$
    /// - $f(\infty+bi,p,m)=\pm0.0$ and $f(-\infty+bi,p,m)=\pm\pi$ if $b$ is finite, with the sign
    ///   of $b$
    ///
    /// Underflow is handled as in [`Float::atan2_prec_round`](crate::Float::atan2_prec_round).
    /// Overflow is not possible.
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexFloat::arg_prec`] instead. If
    /// you know that your target precision is the maximum precision of the parts of the input,
    /// consider using [`ComplexFloat::arg_round`] instead. If both of these things are true,
    /// consider using [`ComplexFloat::arg`](malachite_base::num::trigonometric::traits::Arg::arg)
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.arg_prec_round_ref(5, Floor);
    /// assert_eq!(y.to_string(), "-1.50");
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
    /// assert_eq!(y.to_string(), "-1.4487801");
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
    pub fn arg_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
        self.imaginary
            .atan2_prec_round_ref_ref(&self.real, prec, rm)
    }

    /// Computes the argument of a [`ComplexFloat`], in radians, rounding the result to the nearest
    /// value of the specified precision. The [`ComplexFloat`] is taken by value. An [`Ordering`] is
    /// also returned, indicating whether the rounded result is less than, equal to, or greater than
    /// the exact result. Although `NaN`s are not comparable to any [`Float`], whenever this
    /// function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,p) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |\arg(x)|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-\pi,\pi]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::arg_prec_round`] instead. If you know that your target precision is the
    /// maximum precision of the parts of the input, consider using
    /// [`ComplexFloat::arg`](malachite_base::num::trigonometric::traits::Arg::arg) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    pub fn arg_prec(self, prec: u64) -> (Float, Ordering) {
        self.imaginary.atan2_prec(self.real, prec)
    }

    /// Computes the argument of a [`ComplexFloat`], in radians, rounding the result to the nearest
    /// value of the specified precision. The [`ComplexFloat`] is taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded result is less than, equal to,
    /// or greater than the exact result. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// $$
    /// f(x,p) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |\arg(x)|\rfloor-p}$.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-\pi,\pi]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::arg_prec_round`] instead. If you know that your target precision is the
    /// maximum precision of the parts of the input, consider using
    /// [`ComplexFloat::arg`](malachite_base::num::trigonometric::traits::Arg::arg) instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    pub fn arg_prec_ref(&self, prec: u64) -> (Float, Ordering) {
        self.imaginary.atan2_prec_ref_ref(&self.real, prec)
    }

    /// Computes the argument of a [`ComplexFloat`], in radians, rounding the result with the
    /// specified rounding mode. The [`ComplexFloat`] is taken by value. An [`Ordering`] is also
    /// returned, indicating whether the rounded result is less than, equal to, or greater than the
    /// exact result. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the result is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p+1}$, where $p$ is the maximum precision of the parts of the input.
    /// - If $\arg(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p}$, where $p$ is the maximum precision of the parts of the input.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-\pi,\pi]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_prec_round`] for the special cases and underflow.
    ///
    /// If you want to specify an output precision, consider using [`ComplexFloat::arg_prec_round`]
    /// instead. If you know you'll be using the `Nearest` rounding mode, consider using
    /// [`ComplexFloat::arg`](malachite_base::num::trigonometric::traits::Arg::arg) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the maximum
    /// precision of the parts of the input (which is only possible if it is zero or NaN).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().arg_round(Floor);
    /// assert_eq!(y.to_string(), "-1.448779017");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().arg_round(Ceiling);
    /// assert_eq!(y.to_string(), "-1.448779002");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_round(Nearest);
    /// assert_eq!(y.to_string(), "-1.448779017");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn arg_round(self, rm: RoundingMode) -> (Float, Ordering) {
        self.imaginary.atan2_round(self.real, rm)
    }

    /// Computes the argument of a [`ComplexFloat`], in radians, rounding the result with the
    /// specified rounding mode. The [`ComplexFloat`] is taken by reference. An [`Ordering`] is also
    /// returned, indicating whether the rounded result is less than, equal to, or greater than the
    /// exact result. Although `NaN`s are not comparable to any [`Float`], whenever this function
    /// returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the result is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| < 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p+1}$, where $p$ is the maximum precision of the parts of the input.
    /// - If $\arg(x)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p}$, where $p$ is the maximum precision of the parts of the input.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-\pi,\pi]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_prec_round`] for the special cases and underflow.
    ///
    /// If you want to specify an output precision, consider using [`ComplexFloat::arg_prec_round`]
    /// instead. If you know you'll be using the `Nearest` rounding mode, consider using
    /// [`ComplexFloat::arg`](malachite_base::num::trigonometric::traits::Arg::arg) instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the maximum
    /// precision of the parts of the input (which is only possible if it is zero or NaN).
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.arg_round_ref(Floor);
    /// assert_eq!(y.to_string(), "-1.448779017");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_round_ref(Ceiling);
    /// assert_eq!(y.to_string(), "-1.448779002");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_round_ref(Nearest);
    /// assert_eq!(y.to_string(), "-1.448779017");
    /// assert_eq!(o, Less);
    /// ```
    #[inline]
    pub fn arg_round_ref(&self, rm: RoundingMode) -> (Float, Ordering) {
        self.imaginary.atan2_round_ref_ref(&self.real, rm)
    }

    /// Computes the argument of a [`ComplexFloat`], measured in $u$ths of a turn, rounding the
    /// result to the specified precision and with the specified rounding mode. The [`ComplexFloat`]
    /// is taken by value. An [`Ordering`] is also returned, indicating whether the rounded result
    /// is less than, equal to, or greater than the exact result. Although `NaN`s are not comparable
    /// to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// rounding, the result is in $[-u/2,u/2]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// Special cases:
    /// - $f(a+bi,u,p,m)=\text{NaN}$ if $a$ or $b$ is NaN
    /// - $f(a\pm0.0i,u,p,m)=\pm0.0$ if $a>0$ or $a=0.0$
    /// - $f(a\pm0.0i,u,p,m)=\pmu/2$ if $a<0$ or $a=-0.0$
    /// - $f(\pm0.0+bi,u,p,m)=u/4$ if $b>0$, and $-u/4$ if $b<0$
    /// - $f(a\pm\infty i,u,p,m)=\pmu/4$ if $a$ is finite
    /// - $f(\infty\pm\infty i,u,p,m)=\pmu/8$ and $f(-\infty\pm\infty i,u,p,m)=\pm3u/8$
    /// - $f(\infty+bi,u,p,m)=\pm0.0$ and $f(-\infty+bi,u,p,m)=\pmu/2$ if $b$ is finite, with the
    ///   sign of $b$
    /// - $f(x,0,p,m)$ is a zero if $x$ has no NaN part
    ///
    /// Underflow is handled as in
    /// [`Float::atan2_with_period_prec_round`](crate::Float::atan2_with_period_prec_round).
    /// Overflow is not possible.
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexFloat::arg_with_period_prec`]
    /// instead. If you know that your target precision is the maximum precision of the parts of the
    /// input, consider using [`ComplexFloat::arg_with_period_round`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_with_period_prec_round(360, 10, Exact);
    /// assert_eq!(y.to_string(), "135.00");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    /// assert_eq!(y.to_string(), "-83.009033");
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
    ) -> (Float, Ordering) {
        self.imaginary
            .atan2_with_period_prec_round(self.real, u, prec, rm)
    }

    /// Computes the argument of a [`ComplexFloat`], measured in $u$ths of a turn, rounding the
    /// result to the specified precision and with the specified rounding mode. The [`ComplexFloat`]
    /// is taken by reference. An [`Ordering`] is also returned, indicating whether the rounded
    /// result is less than, equal to, or greater than the exact result. Although `NaN`s are not
    /// comparable to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// rounding, the result is in $[-u/2,u/2]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// Special cases:
    /// - $f(a+bi,u,p,m)=\text{NaN}$ if $a$ or $b$ is NaN
    /// - $f(a\pm0.0i,u,p,m)=\pm0.0$ if $a>0$ or $a=0.0$
    /// - $f(a\pm0.0i,u,p,m)=\pmu/2$ if $a<0$ or $a=-0.0$
    /// - $f(\pm0.0+bi,u,p,m)=u/4$ if $b>0$, and $-u/4$ if $b<0$
    /// - $f(a\pm\infty i,u,p,m)=\pmu/4$ if $a$ is finite
    /// - $f(\infty\pm\infty i,u,p,m)=\pmu/8$ and $f(-\infty\pm\infty i,u,p,m)=\pm3u/8$
    /// - $f(\infty+bi,u,p,m)=\pm0.0$ and $f(-\infty+bi,u,p,m)=\pmu/2$ if $b$ is finite, with the
    ///   sign of $b$
    /// - $f(x,0,p,m)$ is a zero if $x$ has no NaN part
    ///
    /// Underflow is handled as in
    /// [`Float::atan2_with_period_prec_round`](crate::Float::atan2_with_period_prec_round).
    /// Overflow is not possible.
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexFloat::arg_with_period_prec`]
    /// instead. If you know that your target precision is the maximum precision of the parts of the
    /// input, consider using [`ComplexFloat::arg_with_period_round`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_with_period_prec_round_ref(360, 10, Exact);
    /// assert_eq!(y.to_string(), "135.00");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    /// assert_eq!(y.to_string(), "-83.009033");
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
    ) -> (Float, Ordering) {
        self.imaginary
            .atan2_with_period_prec_round_ref_ref(&self.real, u, prec, rm)
    }

    /// Computes the argument of a [`ComplexFloat`], measured in $u$ths of a turn, rounding the
    /// result to the nearest value of the specified precision. The [`ComplexFloat`] is taken by
    /// value. An [`Ordering`] is also returned, indicating whether the rounded result is less than,
    /// equal to, or greater than the exact result. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// rounding, the result is in $[-u/2,u/2]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_with_period_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::arg_with_period_prec_round`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_with_period_prec(360, 10);
    /// assert_eq!(y.to_string(), "135.00");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    pub fn arg_with_period_prec(self, u: u64, prec: u64) -> (Float, Ordering) {
        self.imaginary.atan2_with_period_prec(self.real, u, prec)
    }

    /// Computes the argument of a [`ComplexFloat`], measured in $u$ths of a turn, rounding the
    /// result to the nearest value of the specified precision. The [`ComplexFloat`] is taken by
    /// reference. An [`Ordering`] is also returned, indicating whether the rounded result is less
    /// than, equal to, or greater than the exact result. Although `NaN`s are not comparable to any
    /// [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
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
    /// rounding, the result is in $[-u/2,u/2]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_with_period_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::arg_with_period_prec_round`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_with_period_prec_ref(360, 10);
    /// assert_eq!(y.to_string(), "135.00");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    pub fn arg_with_period_prec_ref(&self, u: u64, prec: u64) -> (Float, Ordering) {
        self.imaginary
            .atan2_with_period_prec_ref_ref(&self.real, u, prec)
    }

    /// Computes the argument of a [`ComplexFloat`], measured in $u$ths of a turn, rounding the
    /// result with the specified rounding mode. The [`ComplexFloat`] is taken by value. An
    /// [`Ordering`] is also returned, indicating whether the rounded result is less than, equal to,
    /// or greater than the exact result. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the result is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,m) = \frac{u\arg(x)}{2\pi}+\varepsilon.
    /// $$
    /// - If $u\arg(x)/(2\pi)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p+1}$, where $p$ is the maximum precision of the
    ///   parts of the input.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p}$, where $p$ is the maximum precision of the
    ///   parts of the input.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-u/2,u/2]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_with_period_prec_round`] for the special cases and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`ComplexFloat::arg_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the maximum
    /// precision of the parts of the input.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().arg_with_period_round(360, Floor);
    /// assert_eq!(y.to_string(), "-83.00892353");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().arg_with_period_round(360, Ceiling);
    /// assert_eq!(y.to_string(), "-83.00892258");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_with_period_round(360, Nearest);
    /// assert_eq!(y.to_string(), "-83.00892258");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_with_period_round(self, u: u64, rm: RoundingMode) -> (Float, Ordering) {
        self.imaginary.atan2_with_period_round(self.real, u, rm)
    }

    /// Computes the argument of a [`ComplexFloat`], measured in $u$ths of a turn, rounding the
    /// result with the specified rounding mode. The [`ComplexFloat`] is taken by reference. An
    /// [`Ordering`] is also returned, indicating whether the rounded result is less than, equal to,
    /// or greater than the exact result. Although `NaN`s are not comparable to any [`Float`],
    /// whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the result is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,m) = \frac{u\arg(x)}{2\pi}+\varepsilon.
    /// $$
    /// - If $u\arg(x)/(2\pi)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p+1}$, where $p$ is the maximum precision of the
    ///   parts of the input.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p}$, where $p$ is the maximum precision of the
    ///   parts of the input.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-u/2,u/2]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_with_period_prec_round`] for the special cases and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`ComplexFloat::arg_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the maximum
    /// precision of the parts of the input.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.arg_with_period_round_ref(360, Floor);
    /// assert_eq!(y.to_string(), "-83.00892353");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_with_period_round_ref(360, Ceiling);
    /// assert_eq!(y.to_string(), "-83.00892258");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_with_period_round_ref(360, Nearest);
    /// assert_eq!(y.to_string(), "-83.00892258");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_with_period_round_ref(&self, u: u64, rm: RoundingMode) -> (Float, Ordering) {
        self.imaginary
            .atan2_with_period_round_ref_ref(&self.real, u, rm)
    }

    /// Computes the argument of a [`ComplexFloat`], divided by $\pi$; that is, measured in
    /// half-turns, rounding the result to the specified precision and with the specified rounding
    /// mode. The [`ComplexFloat`] is taken by value. An [`Ordering`] is also returned, indicating
    /// whether the rounded result is less than, equal to, or greater than the exact result.
    /// Although `NaN`s are not comparable to any [`Float`], whenever this function returns a `NaN`
    /// it also returns `Equal`.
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
    /// rounding, the result is in $[-1,1]$. The branch cut is the negative real axis: values just
    /// above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// Special cases:
    /// - $f(a+bi,p,m)=\text{NaN}$ if $a$ or $b$ is NaN
    /// - $f(a\pm0.0i,p,m)=\pm0.0$ if $a>0$ or $a=0.0$
    /// - $f(a\pm0.0i,p,m)=\pm1$ if $a<0$ or $a=-0.0$
    /// - $f(\pm0.0+bi,p,m)=1/2$ if $b>0$, and $-1/2$ if $b<0$
    /// - $f(a\pm\infty i,p,m)=\pm1/2$ if $a$ is finite
    /// - $f(\infty\pm\infty i,p,m)=\pm1/4$ and $f(-\infty\pm\infty i,p,m)=\pm3/4$
    /// - $f(\infty+bi,p,m)=\pm0.0$ and $f(-\infty+bi,p,m)=\pm1$ if $b$ is finite, with the sign of
    ///   $b$
    ///
    /// Underflow is handled as in
    /// [`Float::atan2_pi_prec_round`](crate::Float::atan2_pi_prec_round). Overflow is not possible.
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexFloat::arg_pi_prec`] instead.
    /// If you know that your target precision is the maximum precision of the parts of the input,
    /// consider using [`ComplexFloat::arg_pi_round`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_pi_prec_round(10, Exact);
    /// assert_eq!(y.to_string(), "0.75000");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    /// assert_eq!(y.to_string(), "-0.46116066");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_pi_prec_round(20, Nearest);
    /// assert_eq!(y.to_string(), "-0.46116066");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_pi_prec_round(self, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
        self.imaginary.atan2_pi_prec_round(self.real, prec, rm)
    }

    /// Computes the argument of a [`ComplexFloat`], divided by $\pi$; that is, measured in
    /// half-turns, rounding the result to the specified precision and with the specified rounding
    /// mode. The [`ComplexFloat`] is taken by reference. An [`Ordering`] is also returned,
    /// indicating whether the rounded result is less than, equal to, or greater than the exact
    /// result. Although `NaN`s are not comparable to any [`Float`], whenever this function returns
    /// a `NaN` it also returns `Equal`.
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
    /// rounding, the result is in $[-1,1]$. The branch cut is the negative real axis: values just
    /// above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// Special cases:
    /// - $f(a+bi,p,m)=\text{NaN}$ if $a$ or $b$ is NaN
    /// - $f(a\pm0.0i,p,m)=\pm0.0$ if $a>0$ or $a=0.0$
    /// - $f(a\pm0.0i,p,m)=\pm1$ if $a<0$ or $a=-0.0$
    /// - $f(\pm0.0+bi,p,m)=1/2$ if $b>0$, and $-1/2$ if $b<0$
    /// - $f(a\pm\infty i,p,m)=\pm1/2$ if $a$ is finite
    /// - $f(\infty\pm\infty i,p,m)=\pm1/4$ and $f(-\infty\pm\infty i,p,m)=\pm3/4$
    /// - $f(\infty+bi,p,m)=\pm0.0$ and $f(-\infty+bi,p,m)=\pm1$ if $b$ is finite, with the sign of
    ///   $b$
    ///
    /// Underflow is handled as in
    /// [`Float::atan2_pi_prec_round`](crate::Float::atan2_pi_prec_round). Overflow is not possible.
    ///
    /// If you know you'll be using `Nearest`, consider using [`ComplexFloat::arg_pi_prec`] instead.
    /// If you know that your target precision is the maximum precision of the parts of the input,
    /// consider using [`ComplexFloat::arg_pi_round`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_pi_prec_round_ref(10, Exact);
    /// assert_eq!(y.to_string(), "0.75000");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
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
    /// assert_eq!(y.to_string(), "-0.46116066");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_pi_prec_round_ref(20, Nearest);
    /// assert_eq!(y.to_string(), "-0.46116066");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_pi_prec_round_ref(&self, prec: u64, rm: RoundingMode) -> (Float, Ordering) {
        self.imaginary
            .atan2_pi_prec_round_ref_ref(&self.real, prec, rm)
    }

    /// Computes the argument of a [`ComplexFloat`], divided by $\pi$; that is, measured in
    /// half-turns, rounding the result to the nearest value of the specified precision. The
    /// [`ComplexFloat`] is taken by value. An [`Ordering`] is also returned, indicating whether the
    /// rounded result is less than, equal to, or greater than the exact result. Although `NaN`s are
    /// not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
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
    /// rounding, the result is in $[-1,1]$. The branch cut is the negative real axis: values just
    /// above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_pi_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::arg_pi_prec_round`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_pi_prec(10);
    /// assert_eq!(y.to_string(), "0.75000");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().arg_pi_prec(5);
    /// assert_eq!(y.to_string(), "-0.469");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_pi_prec(20);
    /// assert_eq!(y.to_string(), "-0.46116066");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_pi_prec(self, prec: u64) -> (Float, Ordering) {
        self.imaginary.atan2_pi_prec(self.real, prec)
    }

    /// Computes the argument of a [`ComplexFloat`], divided by $\pi$; that is, measured in
    /// half-turns, rounding the result to the nearest value of the specified precision. The
    /// [`ComplexFloat`] is taken by reference. An [`Ordering`] is also returned, indicating whether
    /// the rounded result is less than, equal to, or greater than the exact result. Although `NaN`s
    /// are not comparable to any [`Float`], whenever this function returns a `NaN` it also returns
    /// `Equal`.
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
    /// rounding, the result is in $[-1,1]$. The branch cut is the negative real axis: values just
    /// above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_pi_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::arg_pi_prec_round`] instead.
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
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (y, o) = x.arg_pi_prec_ref(10);
    /// assert_eq!(y.to_string(), "0.75000");
    /// assert_eq!(o, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.arg_pi_prec_ref(5);
    /// assert_eq!(y.to_string(), "-0.469");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_pi_prec_ref(20);
    /// assert_eq!(y.to_string(), "-0.46116066");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_pi_prec_ref(&self, prec: u64) -> (Float, Ordering) {
        self.imaginary.atan2_pi_prec_ref_ref(&self.real, prec)
    }

    /// Computes the argument of a [`ComplexFloat`], divided by $\pi$; that is, measured in
    /// half-turns, rounding the result with the specified rounding mode. The [`ComplexFloat`] is
    /// taken by value. An [`Ordering`] is also returned, indicating whether the rounded result is
    /// less than, equal to, or greater than the exact result. Although `NaN`s are not comparable to
    /// any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the result is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = \frac{\arg(x)}{\pi}+\varepsilon.
    /// $$
    /// - If $\arg(x)/\pi$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p+1}$, where $p$ is the maximum precision of the
    ///   parts of the input.
    /// - If $\arg(x)/\pi$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p}$, where $p$ is the maximum precision of the parts
    ///   of the input.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-1,1]$. The branch cut is the negative real axis: values just
    /// above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_pi_prec_round`] for the special cases and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`ComplexFloat::arg_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the maximum
    /// precision of the parts of the input.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.clone().arg_pi_round(Floor);
    /// assert_eq!(y.to_string(), "-0.4611606859");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.clone().arg_pi_round(Ceiling);
    /// assert_eq!(y.to_string(), "-0.4611606821");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_pi_round(Nearest);
    /// assert_eq!(y.to_string(), "-0.4611606821");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_pi_round(self, rm: RoundingMode) -> (Float, Ordering) {
        self.imaginary.atan2_pi_round(self.real, rm)
    }

    /// Computes the argument of a [`ComplexFloat`], divided by $\pi$; that is, measured in
    /// half-turns, rounding the result with the specified rounding mode. The [`ComplexFloat`] is
    /// taken by reference. An [`Ordering`] is also returned, indicating whether the rounded result
    /// is less than, equal to, or greater than the exact result. Although `NaN`s are not comparable
    /// to any [`Float`], whenever this function returns a `NaN` it also returns `Equal`.
    ///
    /// The precision of the result is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m) = \frac{\arg(x)}{\pi}+\varepsilon.
    /// $$
    /// - If $\arg(x)/\pi$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, and $m$ is not `Nearest`, then $|\varepsilon| <
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p+1}$, where $p$ is the maximum precision of the
    ///   parts of the input.
    /// - If $\arg(x)/\pi$ is nonzero, and $m$ is `Nearest`, then $|\varepsilon| \leq
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p}$, where $p$ is the maximum precision of the parts
    ///   of the input.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-1,1]$. The branch cut is the negative real axis: values just
    /// above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_pi_prec_round`] for the special cases and underflow.
    ///
    /// If you want to specify an output precision, consider using
    /// [`ComplexFloat::arg_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `rm` is `Exact` but the result cannot be represented exactly with the maximum
    /// precision of the parts of the input.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (y, o) = x.arg_pi_round_ref(Floor);
    /// assert_eq!(y.to_string(), "-0.4611606859");
    /// assert_eq!(o, Less);
    ///
    /// let (y, o) = x.arg_pi_round_ref(Ceiling);
    /// assert_eq!(y.to_string(), "-0.4611606821");
    /// assert_eq!(o, Greater);
    ///
    /// let (y, o) = x.arg_pi_round_ref(Nearest);
    /// assert_eq!(y.to_string(), "-0.4611606821");
    /// assert_eq!(o, Greater);
    /// ```
    #[inline]
    pub fn arg_pi_round_ref(&self, rm: RoundingMode) -> (Float, Ordering) {
        self.imaginary.atan2_pi_round_ref_ref(&self.real, rm)
    }
}

impl Arg for ComplexFloat {
    type Output = Float;

    /// Computes the argument of a [`ComplexFloat`], in radians, taking it by value. The result is a
    /// [`Float`]. Its precision is the maximum precision of the parts of the input, and it is
    /// rounded to the nearest value of that precision.
    ///
    /// $$
    /// f(x) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |\arg(x)|\rfloor-p}$,
    ///   where $p$ is the maximum precision of the parts of the input.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-\pi,\pi]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::arg_round`] instead. If you want to specify the output precision, consider
    /// using [`ComplexFloat::arg_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::arg_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::Arg;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.33333333-2.7182818i")
    ///         .unwrap()
    ///         .arg()
    ///         .to_string(),
    ///     "-1.448779017"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-1.5").unwrap().arg().to_string(),
    ///     "3.0"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("-1.5-0.0i")
    ///         .unwrap()
    ///         .arg()
    ///         .to_string(),
    ///     "-3.0"
    /// );
    /// ```
    #[inline]
    fn arg(self) -> Float {
        self.imaginary.atan2(self.real)
    }
}

impl Arg for &ComplexFloat {
    type Output = Float;

    /// Computes the argument of a [`ComplexFloat`], in radians, taking it by reference. The result
    /// is a [`Float`]. Its precision is the maximum precision of the parts of the input, and it is
    /// rounded to the nearest value of that precision.
    ///
    /// $$
    /// f(x) = \arg(x)+\varepsilon.
    /// $$
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, then $|\varepsilon| \leq 2^{\lfloor\log_2 |\arg(x)|\rfloor-p}$,
    ///   where $p$ is the maximum precision of the parts of the input.
    ///
    /// The argument is the angle of the point that represents $x$ in the complex plane, measured
    /// from the positive real axis. If $x=a+bi$, it is $\operatorname{atan2}(b,a)$. Before
    /// rounding, the result is in $[-\pi,\pi]$. The branch cut is the negative real axis: values
    /// just above it, and those with imaginary part $0.0$, have positive arguments, and values just
    /// below it, and those with imaginary part $-0.0$, have negative ones.
    ///
    /// See [`ComplexFloat::arg_prec_round`] for the special cases and underflow.
    ///
    /// If you want to use a rounding mode other than `Nearest`, consider using
    /// [`ComplexFloat::arg_round`] instead. If you want to specify the output precision, consider
    /// using [`ComplexFloat::arg_prec`]. If you want both of these things, consider using
    /// [`ComplexFloat::arg_prec_round`].
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n (\log n)^3 \log\log n)$
    ///
    /// $M(n) = O(n \log n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum of the numbers of
    /// significant bits of the parts of `self`.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::trigonometric::traits::Arg;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.33333333-2.7182818i").unwrap())
    ///         .arg()
    ///         .to_string(),
    ///     "-1.448779017"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-1.5").unwrap()).arg().to_string(),
    ///     "3.0"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("-1.5-0.0i").unwrap())
    ///         .arg()
    ///         .to_string(),
    ///     "-3.0"
    /// );
    /// ```
    #[inline]
    fn arg(self) -> Float {
        (&self.imaginary).atan2(&self.real)
    }
}
