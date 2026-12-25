// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexFloat, Float};
use core::cmp::Ordering;
use malachite_base::num::arithmetic::traits::Abs;
use malachite_base::num::trigonometric::traits::{Arg, PolarForm};
use malachite_base::rounding_modes::RoundingMode;

impl ComplexFloat {
    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument in radians, rounding each result to its own specified precision and with its own
    /// specified rounding mode. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the rounded absolute value and argument are less than, equal
    /// to, or greater than the exact values. Although `NaN`s are not comparable to any [`Float`],
    /// whenever a returned value is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_\theta,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \arg(x)+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p_r+1}$.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p_r}$.
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, and $m_\theta$ is not `Nearest`, then $|\varepsilon_\theta| <
    ///   2^{\lfloor\log_2 |\arg(x)|\rfloor-p_\theta+1}$.
    /// - If $\arg(x)$ is nonzero, and $m_\theta$ is `Nearest`, then $|\varepsilon_\theta| \leq
    ///   2^{\lfloor\log_2 |\arg(x)|\rfloor-p_\theta}$.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_prec_round`]; see those functions for the special cases, overflow, and
    /// underflow. In particular, if one part of $x$ is infinite and the other is NaN, the absolute
    /// value is $\infty$ and the argument is NaN.
    ///
    /// If you know you'll be using `Nearest` for both results, consider using
    /// [`ComplexFloat::polar_form_prec`] instead. If you know that both target precisions are the
    /// maximum precision of the parts of the input, consider using
    /// [`ComplexFloat::polar_form_round`] instead. If both of these things are true, consider using
    /// [`polar_form`](malachite_base::num::trigonometric::traits::PolarForm::polar_form) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero, if `rm_abs` is `Exact` but the absolute value
    /// cannot be represented exactly with `prec_abs` bits, or if `rm_arg` is `Exact` but the
    /// argument cannot be represented exactly with `prec_arg` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // the absolute value is exactly 5
    /// let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    /// let (r, theta, o_r, o_theta) = x.polar_form_prec_round(3, 20, Exact, Nearest);
    /// assert_eq!(r.to_string(), "5.0");
    /// assert_eq!(theta.to_string(), "0.92729568");
    /// assert_eq!(o_r, Equal);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "2.62");
    /// assert_eq!(theta.to_string(), "-1.4487782");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_prec_round(20, 5, Ceiling, Floor);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-1.50");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_prec_round(20, 20, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-1.4487782");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    /// ```
    #[inline]
    pub fn polar_form_prec_round(
        self,
        prec_abs: u64,
        prec_arg: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_prec_round_ref(prec_abs, rm_abs);
        let (arg, o_arg) = self.arg_prec_round(prec_arg, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument in radians, rounding each result to its own specified precision and with its own
    /// specified rounding mode. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are
    /// also returned, indicating whether the rounded absolute value and argument are less than,
    /// equal to, or greater than the exact values. Although `NaN`s are not comparable to any
    /// [`Float`], whenever a returned value is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_\theta,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \arg(x)+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p_r+1}$.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p_r}$.
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, and $m_\theta$ is not `Nearest`, then $|\varepsilon_\theta| <
    ///   2^{\lfloor\log_2 |\arg(x)|\rfloor-p_\theta+1}$.
    /// - If $\arg(x)$ is nonzero, and $m_\theta$ is `Nearest`, then $|\varepsilon_\theta| \leq
    ///   2^{\lfloor\log_2 |\arg(x)|\rfloor-p_\theta}$.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_prec_round`]; see those functions for the special cases, overflow, and
    /// underflow. In particular, if one part of $x$ is infinite and the other is NaN, the absolute
    /// value is $\infty$ and the argument is NaN.
    ///
    /// If you know you'll be using `Nearest` for both results, consider using
    /// [`ComplexFloat::polar_form_prec`] instead. If you know that both target precisions are the
    /// maximum precision of the parts of the input, consider using
    /// [`ComplexFloat::polar_form_round`] instead. If both of these things are true, consider using
    /// [`polar_form`](malachite_base::num::trigonometric::traits::PolarForm::polar_form) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero, if `rm_abs` is `Exact` but the absolute value
    /// cannot be represented exactly with `prec_abs` bits, or if `rm_arg` is `Exact` but the
    /// argument cannot be represented exactly with `prec_arg` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // the absolute value is exactly 5
    /// let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    /// let (r, theta, o_r, o_theta) = x.polar_form_prec_round_ref(3, 20, Exact, Nearest);
    /// assert_eq!(r.to_string(), "5.0");
    /// assert_eq!(theta.to_string(), "0.92729568");
    /// assert_eq!(o_r, Equal);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "2.62");
    /// assert_eq!(theta.to_string(), "-1.4487782");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_prec_round_ref(20, 5, Ceiling, Floor);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-1.50");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_prec_round_ref(20, 20, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-1.4487782");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    /// ```
    #[inline]
    pub fn polar_form_prec_round_ref(
        &self,
        prec_abs: u64,
        prec_arg: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_prec_round_ref(prec_abs, rm_abs);
        let (arg, o_arg) = self.arg_prec_round_ref(prec_arg, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument in radians, rounding each result to the nearest value of its own specified
    /// precision. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the rounded absolute value and argument are less than, equal to, or
    /// greater than the exact values. Although `NaN`s are not comparable to any [`Float`], whenever
    /// a returned value is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_\theta) =
    /// \left(|x|+\varepsilon_r, \arg(x)+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |x|\rfloor-p_r}$.
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, then $|\varepsilon_\theta| \leq 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p_\theta}$.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_prec_round`]; see those functions for the special cases, overflow, and
    /// underflow. In particular, if one part of $x$ is infinite and the other is NaN, the absolute
    /// value is $\infty$ and the argument is NaN.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::polar_form_prec_round`] instead. If you know that both target precisions are
    /// the maximum precision of the parts of the input, consider using
    /// [`polar_form`](malachite_base::num::trigonometric::traits::PolarForm::polar_form) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // the absolute value is exactly 5
    /// let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    /// let (r, theta, o_r, o_theta) = x.polar_form_prec(3, 20);
    /// assert_eq!(r.to_string(), "5.0");
    /// assert_eq!(theta.to_string(), "0.92729568");
    /// assert_eq!(o_r, Equal);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_prec(5, 20);
    /// assert_eq!(r.to_string(), "2.75");
    /// assert_eq!(theta.to_string(), "-1.4487782");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_prec(20, 5);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-1.44");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    /// ```
    #[inline]
    pub fn polar_form_prec(
        self,
        prec_abs: u64,
        prec_arg: u64,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_prec_ref(prec_abs);
        let (arg, o_arg) = self.arg_prec(prec_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument in radians, rounding each result to the nearest value of its own specified
    /// precision. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the rounded absolute value and argument are less than, equal to, or
    /// greater than the exact values. Although `NaN`s are not comparable to any [`Float`], whenever
    /// a returned value is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_\theta) =
    /// \left(|x|+\varepsilon_r, \arg(x)+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |x|\rfloor-p_r}$.
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, then $|\varepsilon_\theta| \leq 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p_\theta}$.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_prec_round`]; see those functions for the special cases, overflow, and
    /// underflow. In particular, if one part of $x$ is infinite and the other is NaN, the absolute
    /// value is $\infty$ and the argument is NaN.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::polar_form_prec_round`] instead. If you know that both target precisions are
    /// the maximum precision of the parts of the input, consider using
    /// [`polar_form`](malachite_base::num::trigonometric::traits::PolarForm::polar_form) instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // the absolute value is exactly 5
    /// let x = ComplexFloat::from_str("3.0+4.0i").unwrap();
    /// let (r, theta, o_r, o_theta) = x.polar_form_prec_ref(3, 20);
    /// assert_eq!(r.to_string(), "5.0");
    /// assert_eq!(theta.to_string(), "0.92729568");
    /// assert_eq!(o_r, Equal);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_prec_ref(5, 20);
    /// assert_eq!(r.to_string(), "2.75");
    /// assert_eq!(theta.to_string(), "-1.4487782");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_prec_ref(20, 5);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-1.44");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    /// ```
    #[inline]
    pub fn polar_form_prec_ref(
        &self,
        prec_abs: u64,
        prec_arg: u64,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_prec_ref(prec_abs);
        let (arg, o_arg) = self.arg_prec_ref(prec_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument in radians, rounding each result with its own specified rounding mode. The
    /// [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned, indicating whether
    /// the rounded absolute value and argument are less than, equal to, or greater than the exact
    /// values. Although `NaN`s are not comparable to any [`Float`], whenever a returned value is
    /// `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// The precision of both results is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \arg(x)+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p+1}$.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p}$.
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, and $m_\theta$ is not `Nearest`, then $|\varepsilon_\theta| <
    ///   2^{\lfloor\log_2 |\arg(x)|\rfloor-p+1}$.
    /// - If $\arg(x)$ is nonzero, and $m_\theta$ is `Nearest`, then $|\varepsilon_\theta| \leq
    ///   2^{\lfloor\log_2 |\arg(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum precision of the parts of the input.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_prec_round`]; see those functions for the special cases, overflow, and
    /// underflow. In particular, if one part of $x$ is infinite and the other is NaN, the absolute
    /// value is $\infty$ and the argument is NaN.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::polar_form_prec_round`] instead. If you know you'll be using the `Nearest`
    /// rounding mode for both results, consider using
    /// [`polar_form`](malachite_base::num::trigonometric::traits::PolarForm::polar_form) instead.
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
    /// Panics if `rm_abs` is `Exact` but the absolute value cannot be represented exactly with the
    /// maximum precision of the parts of the input, or if `rm_arg` is `Exact` but the argument
    /// cannot be.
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
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_round(Floor, Ceiling);
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-1.448779002");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_round(Ceiling, Floor);
    /// assert_eq!(r.to_string(), "2.738643318");
    /// assert_eq!(theta.to_string(), "-1.448779017");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_round(Nearest, Nearest);
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-1.448779017");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Less);
    /// ```
    #[inline]
    pub fn polar_form_round(
        self,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_round_ref(rm_abs);
        let (arg, o_arg) = self.arg_round(rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument in radians, rounding each result with its own specified rounding mode. The
    /// [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned, indicating
    /// whether the rounded absolute value and argument are less than, equal to, or greater than the
    /// exact values. Although `NaN`s are not comparable to any [`Float`], whenever a returned value
    /// is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// The precision of both results is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \arg(x)+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p+1}$.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p}$.
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, and $m_\theta$ is not `Nearest`, then $|\varepsilon_\theta| <
    ///   2^{\lfloor\log_2 |\arg(x)|\rfloor-p+1}$.
    /// - If $\arg(x)$ is nonzero, and $m_\theta$ is `Nearest`, then $|\varepsilon_\theta| \leq
    ///   2^{\lfloor\log_2 |\arg(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum precision of the parts of the input.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_prec_round`]; see those functions for the special cases, overflow, and
    /// underflow. In particular, if one part of $x$ is infinite and the other is NaN, the absolute
    /// value is $\infty$ and the argument is NaN.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::polar_form_prec_round`] instead. If you know you'll be using the `Nearest`
    /// rounding mode for both results, consider using
    /// [`polar_form`](malachite_base::num::trigonometric::traits::PolarForm::polar_form) instead.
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
    /// Panics if `rm_abs` is `Exact` but the absolute value cannot be represented exactly with the
    /// maximum precision of the parts of the input, or if `rm_arg` is `Exact` but the argument
    /// cannot be.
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
    /// let (r, theta, o_r, o_theta) = x.polar_form_round_ref(Floor, Ceiling);
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-1.448779002");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_round_ref(Ceiling, Floor);
    /// assert_eq!(r.to_string(), "2.738643318");
    /// assert_eq!(theta.to_string(), "-1.448779017");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_round_ref(Nearest, Nearest);
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-1.448779017");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Less);
    /// ```
    #[inline]
    pub fn polar_form_round_ref(
        &self,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_round_ref(rm_abs);
        let (arg, o_arg) = self.arg_round_ref(rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument measured in $u$ths of a turn, rounding each result to its own specified precision
    /// and with its own specified rounding mode. The [`ComplexFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the rounded absolute value and argument
    /// are less than, equal to, or greater than the exact values. Although `NaN`s are not
    /// comparable to any [`Float`], whenever a returned value is `NaN` the corresponding
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,p_r,p_\theta,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{u\arg(x)}{2\pi}+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p_r+1}$.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p_r}$.
    /// - If $u\arg(x)/(2\pi)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be
    ///   0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m_\theta$ is not `Nearest`, then
    ///   $|\varepsilon_\theta| < 2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p_\theta+1}$.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m_\theta$ is `Nearest`, then $|\varepsilon_\theta|
    ///   \leq 2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p_\theta}$.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_with_period_prec_round`]; see those functions for the special cases,
    /// overflow, and underflow. In particular, if one part of $x$ is infinite and the other is NaN,
    /// the absolute value is $\infty$ and the argument is NaN.
    ///
    /// If you know you'll be using `Nearest` for both results, consider using
    /// [`ComplexFloat::polar_form_with_period_prec`] instead. If you know that both target
    /// precisions are the maximum precision of the parts of the input, consider using
    /// [`ComplexFloat::polar_form_with_period_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero, if `rm_abs` is `Exact` but the absolute value
    /// cannot be represented exactly with `prec_abs` bits, or if `rm_arg` is `Exact` but the
    /// argument, in the units used here, cannot be represented exactly with `prec_arg` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // the argument is exactly three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (r, theta, o_r, o_theta) =
    ///     x.polar_form_with_period_prec_round(360, 20, 10, Nearest, Exact);
    /// assert_eq!(r.to_string(), "1.4142132");
    /// assert_eq!(theta.to_string(), "135.00");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (r, theta, o_r, o_theta) = x
    ///     .clone()
    ///     .polar_form_with_period_prec_round(360, 5, 20, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "2.62");
    /// assert_eq!(theta.to_string(), "-83.008911");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x
    ///     .clone()
    ///     .polar_form_with_period_prec_round(360, 20, 5, Ceiling, Floor);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-84.0");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    ///
    /// let (r, theta, o_r, o_theta) =
    ///     x.polar_form_with_period_prec_round(360, 20, 20, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-83.008911");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    /// ```
    #[inline]
    pub fn polar_form_with_period_prec_round(
        self,
        u: u64,
        prec_abs: u64,
        prec_arg: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_prec_round_ref(prec_abs, rm_abs);
        let (arg, o_arg) = self.arg_with_period_prec_round(u, prec_arg, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument measured in $u$ths of a turn, rounding each result to its own specified precision
    /// and with its own specified rounding mode. The [`ComplexFloat`] is taken by reference. Two
    /// [`Ordering`]s are also returned, indicating whether the rounded absolute value and argument
    /// are less than, equal to, or greater than the exact values. Although `NaN`s are not
    /// comparable to any [`Float`], whenever a returned value is `NaN` the corresponding
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,p_r,p_\theta,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{u\arg(x)}{2\pi}+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p_r+1}$.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p_r}$.
    /// - If $u\arg(x)/(2\pi)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be
    ///   0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m_\theta$ is not `Nearest`, then
    ///   $|\varepsilon_\theta| < 2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p_\theta+1}$.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m_\theta$ is `Nearest`, then $|\varepsilon_\theta|
    ///   \leq 2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p_\theta}$.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_with_period_prec_round`]; see those functions for the special cases,
    /// overflow, and underflow. In particular, if one part of $x$ is infinite and the other is NaN,
    /// the absolute value is $\infty$ and the argument is NaN.
    ///
    /// If you know you'll be using `Nearest` for both results, consider using
    /// [`ComplexFloat::polar_form_with_period_prec`] instead. If you know that both target
    /// precisions are the maximum precision of the parts of the input, consider using
    /// [`ComplexFloat::polar_form_with_period_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero, if `rm_abs` is `Exact` but the absolute value
    /// cannot be represented exactly with `prec_abs` bits, or if `rm_arg` is `Exact` but the
    /// argument, in the units used here, cannot be represented exactly with `prec_arg` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // the argument is exactly three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (r, theta, o_r, o_theta) =
    ///     x.polar_form_with_period_prec_round_ref(360, 20, 10, Nearest, Exact);
    /// assert_eq!(r.to_string(), "1.4142132");
    /// assert_eq!(theta.to_string(), "135.00");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (r, theta, o_r, o_theta) =
    ///     x.polar_form_with_period_prec_round_ref(360, 5, 20, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "2.62");
    /// assert_eq!(theta.to_string(), "-83.008911");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) =
    ///     x.polar_form_with_period_prec_round_ref(360, 20, 5, Ceiling, Floor);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-84.0");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    ///
    /// let (r, theta, o_r, o_theta) =
    ///     x.polar_form_with_period_prec_round_ref(360, 20, 20, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-83.008911");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    /// ```
    #[inline]
    pub fn polar_form_with_period_prec_round_ref(
        &self,
        u: u64,
        prec_abs: u64,
        prec_arg: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_prec_round_ref(prec_abs, rm_abs);
        let (arg, o_arg) = self.arg_with_period_prec_round_ref(u, prec_arg, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument measured in $u$ths of a turn, rounding each result to the nearest value of its own
    /// specified precision. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also
    /// returned, indicating whether the rounded absolute value and argument are less than, equal
    /// to, or greater than the exact values. Although `NaN`s are not comparable to any [`Float`],
    /// whenever a returned value is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,u,p_r,p_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{u\arg(x)}{2\pi}+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |x|\rfloor-p_r}$.
    /// - If $u\arg(x)/(2\pi)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be
    ///   0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, then $|\varepsilon_\theta| \leq 2^{\lfloor\log_2
    ///   |u\arg(x)/(2\pi)|\rfloor-p_\theta}$.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_with_period_prec_round`]; see those functions for the special cases,
    /// overflow, and underflow. In particular, if one part of $x$ is infinite and the other is NaN,
    /// the absolute value is $\infty$ and the argument is NaN.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::polar_form_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // the argument is exactly three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (r, theta, o_r, o_theta) = x.polar_form_with_period_prec(360, 20, 10);
    /// assert_eq!(r.to_string(), "1.4142132");
    /// assert_eq!(theta.to_string(), "135.00");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_with_period_prec(360, 5, 20);
    /// assert_eq!(r.to_string(), "2.75");
    /// assert_eq!(theta.to_string(), "-83.008911");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_with_period_prec(360, 20, 5);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-84.0");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    /// ```
    #[inline]
    pub fn polar_form_with_period_prec(
        self,
        u: u64,
        prec_abs: u64,
        prec_arg: u64,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_prec_ref(prec_abs);
        let (arg, o_arg) = self.arg_with_period_prec(u, prec_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument measured in $u$ths of a turn, rounding each result to the nearest value of its own
    /// specified precision. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also
    /// returned, indicating whether the rounded absolute value and argument are less than, equal
    /// to, or greater than the exact values. Although `NaN`s are not comparable to any [`Float`],
    /// whenever a returned value is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,u,p_r,p_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{u\arg(x)}{2\pi}+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |x|\rfloor-p_r}$.
    /// - If $u\arg(x)/(2\pi)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be
    ///   0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, then $|\varepsilon_\theta| \leq 2^{\lfloor\log_2
    ///   |u\arg(x)/(2\pi)|\rfloor-p_\theta}$.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_with_period_prec_round`]; see those functions for the special cases,
    /// overflow, and underflow. In particular, if one part of $x$ is infinite and the other is NaN,
    /// the absolute value is $\infty$ and the argument is NaN.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::polar_form_with_period_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // the argument is exactly three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (r, theta, o_r, o_theta) = x.polar_form_with_period_prec_ref(360, 20, 10);
    /// assert_eq!(r.to_string(), "1.4142132");
    /// assert_eq!(theta.to_string(), "135.00");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_with_period_prec_ref(360, 5, 20);
    /// assert_eq!(r.to_string(), "2.75");
    /// assert_eq!(theta.to_string(), "-83.008911");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_with_period_prec_ref(360, 20, 5);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-84.0");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    /// ```
    #[inline]
    pub fn polar_form_with_period_prec_ref(
        &self,
        u: u64,
        prec_abs: u64,
        prec_arg: u64,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_prec_ref(prec_abs);
        let (arg, o_arg) = self.arg_with_period_prec_ref(u, prec_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument measured in $u$ths of a turn, rounding each result with its own specified rounding
    /// mode. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are also returned,
    /// indicating whether the rounded absolute value and argument are less than, equal to, or
    /// greater than the exact values. Although `NaN`s are not comparable to any [`Float`], whenever
    /// a returned value is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// The precision of both results is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{u\arg(x)}{2\pi}+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p+1}$.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p}$.
    /// - If $u\arg(x)/(2\pi)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be
    ///   0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m_\theta$ is not `Nearest`, then
    ///   $|\varepsilon_\theta| < 2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p+1}$.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m_\theta$ is `Nearest`, then $|\varepsilon_\theta|
    ///   \leq 2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum precision of the parts of the input.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_with_period_prec_round`]; see those functions for the special cases,
    /// overflow, and underflow. In particular, if one part of $x$ is infinite and the other is NaN,
    /// the absolute value is $\infty$ and the argument is NaN.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::polar_form_with_period_prec_round`] instead.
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
    /// Panics if `rm_abs` is `Exact` but the absolute value cannot be represented exactly with the
    /// maximum precision of the parts of the input, or if `rm_arg` is `Exact` but the argument, in
    /// the units used here, cannot be.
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
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_with_period_round(360, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-83.00892258");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_with_period_round(360, Ceiling, Floor);
    /// assert_eq!(r.to_string(), "2.738643318");
    /// assert_eq!(theta.to_string(), "-83.00892353");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_with_period_round(360, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-83.00892258");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    /// ```
    #[inline]
    pub fn polar_form_with_period_round(
        self,
        u: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_round_ref(rm_abs);
        let (arg, o_arg) = self.arg_with_period_round(u, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument measured in $u$ths of a turn, rounding each result with its own specified rounding
    /// mode. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s are also returned,
    /// indicating whether the rounded absolute value and argument are less than, equal to, or
    /// greater than the exact values. Although `NaN`s are not comparable to any [`Float`], whenever
    /// a returned value is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// The precision of both results is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,u,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{u\arg(x)}{2\pi}+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p+1}$.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p}$.
    /// - If $u\arg(x)/(2\pi)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be
    ///   0.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m_\theta$ is not `Nearest`, then
    ///   $|\varepsilon_\theta| < 2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p+1}$.
    /// - If $u\arg(x)/(2\pi)$ is nonzero, and $m_\theta$ is `Nearest`, then $|\varepsilon_\theta|
    ///   \leq 2^{\lfloor\log_2 |u\arg(x)/(2\pi)|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum precision of the parts of the input.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_with_period_prec_round`]; see those functions for the special cases,
    /// overflow, and underflow. In particular, if one part of $x$ is infinite and the other is NaN,
    /// the absolute value is $\infty$ and the argument is NaN.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::polar_form_with_period_prec_round`] instead.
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
    /// Panics if `rm_abs` is `Exact` but the absolute value cannot be represented exactly with the
    /// maximum precision of the parts of the input, or if `rm_arg` is `Exact` but the argument, in
    /// the units used here, cannot be.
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
    /// let (r, theta, o_r, o_theta) = x.polar_form_with_period_round_ref(360, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-83.00892258");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_with_period_round_ref(360, Ceiling, Floor);
    /// assert_eq!(r.to_string(), "2.738643318");
    /// assert_eq!(theta.to_string(), "-83.00892353");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_with_period_round_ref(360, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-83.00892258");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    /// ```
    #[inline]
    pub fn polar_form_with_period_round_ref(
        &self,
        u: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_round_ref(rm_abs);
        let (arg, o_arg) = self.arg_with_period_round_ref(u, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument divided by $\pi$; that is, measured in half-turns; rounding each result to its own
    /// specified precision and with its own specified rounding mode. The [`ComplexFloat`] is taken
    /// by value. Two [`Ordering`]s are also returned, indicating whether the rounded absolute value
    /// and argument are less than, equal to, or greater than the exact values. Although `NaN`s are
    /// not comparable to any [`Float`], whenever a returned value is `NaN` the corresponding
    /// [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_\theta,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{\arg(x)}{\pi}+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p_r+1}$.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p_r}$.
    /// - If $\arg(x)/\pi$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, and $m_\theta$ is not `Nearest`, then $|\varepsilon_\theta| <
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p_\theta+1}$.
    /// - If $\arg(x)/\pi$ is nonzero, and $m_\theta$ is `Nearest`, then $|\varepsilon_\theta| \leq
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p_\theta}$.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_pi_prec_round`]; see those functions for the special cases, overflow,
    /// and underflow. In particular, if one part of $x$ is infinite and the other is NaN, the
    /// absolute value is $\infty$ and the argument is NaN.
    ///
    /// If you know you'll be using `Nearest` for both results, consider using
    /// [`ComplexFloat::polar_form_pi_prec`] instead. If you know that both target precisions are
    /// the maximum precision of the parts of the input, consider using
    /// [`ComplexFloat::polar_form_pi_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero, if `rm_abs` is `Exact` but the absolute value
    /// cannot be represented exactly with `prec_abs` bits, or if `rm_arg` is `Exact` but the
    /// argument, in the units used here, cannot be represented exactly with `prec_arg` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // the argument is exactly three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_prec_round(20, 10, Nearest, Exact);
    /// assert_eq!(r.to_string(), "1.4142132");
    /// assert_eq!(theta.to_string(), "0.75000");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_pi_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "2.62");
    /// assert_eq!(theta.to_string(), "-0.46116066");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_pi_prec_round(20, 5, Ceiling, Floor);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-0.469");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_prec_round(20, 20, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-0.46116066");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    /// ```
    #[inline]
    pub fn polar_form_pi_prec_round(
        self,
        prec_abs: u64,
        prec_arg: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_prec_round_ref(prec_abs, rm_abs);
        let (arg, o_arg) = self.arg_pi_prec_round(prec_arg, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument divided by $\pi$; that is, measured in half-turns; rounding each result to its own
    /// specified precision and with its own specified rounding mode. The [`ComplexFloat`] is taken
    /// by reference. Two [`Ordering`]s are also returned, indicating whether the rounded absolute
    /// value and argument are less than, equal to, or greater than the exact values. Although
    /// `NaN`s are not comparable to any [`Float`], whenever a returned value is `NaN` the
    /// corresponding [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,p_r,p_\theta,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{\arg(x)}{\pi}+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p_r+1}$.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p_r}$.
    /// - If $\arg(x)/\pi$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, and $m_\theta$ is not `Nearest`, then $|\varepsilon_\theta| <
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p_\theta+1}$.
    /// - If $\arg(x)/\pi$ is nonzero, and $m_\theta$ is `Nearest`, then $|\varepsilon_\theta| \leq
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p_\theta}$.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_pi_prec_round`]; see those functions for the special cases, overflow,
    /// and underflow. In particular, if one part of $x$ is infinite and the other is NaN, the
    /// absolute value is $\infty$ and the argument is NaN.
    ///
    /// If you know you'll be using `Nearest` for both results, consider using
    /// [`ComplexFloat::polar_form_pi_prec`] instead. If you know that both target precisions are
    /// the maximum precision of the parts of the input, consider using
    /// [`ComplexFloat::polar_form_pi_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero, if `rm_abs` is `Exact` but the absolute value
    /// cannot be represented exactly with `prec_abs` bits, or if `rm_arg` is `Exact` but the
    /// argument, in the units used here, cannot be represented exactly with `prec_arg` bits.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // the argument is exactly three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_prec_round_ref(20, 10, Nearest, Exact);
    /// assert_eq!(r.to_string(), "1.4142132");
    /// assert_eq!(theta.to_string(), "0.75000");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_prec_round_ref(5, 20, Floor, Ceiling);
    /// assert_eq!(r.to_string(), "2.62");
    /// assert_eq!(theta.to_string(), "-0.46116066");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_prec_round_ref(20, 5, Ceiling, Floor);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-0.469");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_prec_round_ref(20, 20, Nearest, Nearest);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-0.46116066");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    /// ```
    #[inline]
    pub fn polar_form_pi_prec_round_ref(
        &self,
        prec_abs: u64,
        prec_arg: u64,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_prec_round_ref(prec_abs, rm_abs);
        let (arg, o_arg) = self.arg_pi_prec_round_ref(prec_arg, rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument divided by $\pi$; that is, measured in half-turns; rounding each result to the
    /// nearest value of its own specified precision. The [`ComplexFloat`] is taken by value. Two
    /// [`Ordering`]s are also returned, indicating whether the rounded absolute value and argument
    /// are less than, equal to, or greater than the exact values. Although `NaN`s are not
    /// comparable to any [`Float`], whenever a returned value is `NaN` the corresponding
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{\arg(x)}{\pi}+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |x|\rfloor-p_r}$.
    /// - If $\arg(x)/\pi$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, then $|\varepsilon_\theta| \leq 2^{\lfloor\log_2
    ///   |\arg(x)/\pi|\rfloor-p_\theta}$.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_pi_prec_round`]; see those functions for the special cases, overflow,
    /// and underflow. In particular, if one part of $x$ is infinite and the other is NaN, the
    /// absolute value is $\infty$ and the argument is NaN.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::polar_form_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // the argument is exactly three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_prec(20, 10);
    /// assert_eq!(r.to_string(), "1.4142132");
    /// assert_eq!(theta.to_string(), "0.75000");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_pi_prec(5, 20);
    /// assert_eq!(r.to_string(), "2.75");
    /// assert_eq!(theta.to_string(), "-0.46116066");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_prec(20, 5);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-0.469");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    /// ```
    #[inline]
    pub fn polar_form_pi_prec(
        self,
        prec_abs: u64,
        prec_arg: u64,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_prec_ref(prec_abs);
        let (arg, o_arg) = self.arg_pi_prec(prec_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument divided by $\pi$; that is, measured in half-turns; rounding each result to the
    /// nearest value of its own specified precision. The [`ComplexFloat`] is taken by reference.
    /// Two [`Ordering`]s are also returned, indicating whether the rounded absolute value and
    /// argument are less than, equal to, or greater than the exact values. Although `NaN`s are not
    /// comparable to any [`Float`], whenever a returned value is `NaN` the corresponding
    /// [`Ordering`] is `Equal`.
    ///
    /// $$
    /// f(x,p_r,p_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{\arg(x)}{\pi}+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |x|\rfloor-p_r}$.
    /// - If $\arg(x)/\pi$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, then $|\varepsilon_\theta| \leq 2^{\lfloor\log_2
    ///   |\arg(x)/\pi|\rfloor-p_\theta}$.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_pi_prec_round`]; see those functions for the special cases, overflow,
    /// and underflow. In particular, if one part of $x$ is infinite and the other is NaN, the
    /// absolute value is $\infty$ and the argument is NaN.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::polar_form_pi_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n (\log n)^3 \log\log n + m (\log m)^2 \log\log m)$
    ///
    /// $M(n, m) = O(n \log n + m \log m)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_abs, prec_arg)`, and $m$ is
    /// the maximum of the numbers of significant bits of the parts of `self`.
    ///
    /// # Panics
    /// Panics if `prec_abs` or `prec_arg` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// // the argument is exactly three eighths of a turn
    /// let x = ComplexFloat::from_str("-1.0+1.0i").unwrap();
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_prec_ref(20, 10);
    /// assert_eq!(r.to_string(), "1.4142132");
    /// assert_eq!(theta.to_string(), "0.75000");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Equal);
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_prec_ref(5, 20);
    /// assert_eq!(r.to_string(), "2.75");
    /// assert_eq!(theta.to_string(), "-0.46116066");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_prec_ref(20, 5);
    /// assert_eq!(r.to_string(), "2.7386436");
    /// assert_eq!(theta.to_string(), "-0.469");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    /// ```
    #[inline]
    pub fn polar_form_pi_prec_ref(
        &self,
        prec_abs: u64,
        prec_arg: u64,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_prec_ref(prec_abs);
        let (arg, o_arg) = self.arg_pi_prec_ref(prec_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument divided by $\pi$; that is, measured in half-turns; rounding each result with its
    /// own specified rounding mode. The [`ComplexFloat`] is taken by value. Two [`Ordering`]s are
    /// also returned, indicating whether the rounded absolute value and argument are less than,
    /// equal to, or greater than the exact values. Although `NaN`s are not comparable to any
    /// [`Float`], whenever a returned value is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// The precision of both results is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{\arg(x)}{\pi}+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p+1}$.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p}$.
    /// - If $\arg(x)/\pi$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, and $m_\theta$ is not `Nearest`, then $|\varepsilon_\theta| <
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p+1}$.
    /// - If $\arg(x)/\pi$ is nonzero, and $m_\theta$ is `Nearest`, then $|\varepsilon_\theta| \leq
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum precision of the parts of the input.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_pi_prec_round`]; see those functions for the special cases, overflow,
    /// and underflow. In particular, if one part of $x$ is infinite and the other is NaN, the
    /// absolute value is $\infty$ and the argument is NaN.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::polar_form_pi_prec_round`] instead.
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
    /// Panics if `rm_abs` is `Exact` but the absolute value cannot be represented exactly with the
    /// maximum precision of the parts of the input, or if `rm_arg` is `Exact` but the argument, in
    /// the units used here, cannot be.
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
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_pi_round(Floor, Ceiling);
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-0.4611606821");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.clone().polar_form_pi_round(Ceiling, Floor);
    /// assert_eq!(r.to_string(), "2.738643318");
    /// assert_eq!(theta.to_string(), "-0.4611606859");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_round(Nearest, Nearest);
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-0.4611606821");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    /// ```
    #[inline]
    pub fn polar_form_pi_round(
        self,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_round_ref(rm_abs);
        let (arg, o_arg) = self.arg_pi_round(rm_arg);
        (abs, arg, o_abs, o_arg)
    }

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument divided by $\pi$; that is, measured in half-turns; rounding each result with its
    /// own specified rounding mode. The [`ComplexFloat`] is taken by reference. Two [`Ordering`]s
    /// are also returned, indicating whether the rounded absolute value and argument are less than,
    /// equal to, or greater than the exact values. Although `NaN`s are not comparable to any
    /// [`Float`], whenever a returned value is `NaN` the corresponding [`Ordering`] is `Equal`.
    ///
    /// The precision of both results is the maximum precision of the parts of the input. See
    /// [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// $$
    /// f(x,m_r,m_\theta) =
    /// \left(|x|+\varepsilon_r, \frac{\arg(x)}{\pi}+\varepsilon_\theta\right).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is not `Nearest`, then $|\varepsilon_r| <
    ///   2^{\lfloor\log_2 |x|\rfloor-p+1}$.
    /// - If $|x|$ is finite and nonzero, and $m_r$ is `Nearest`, then $|\varepsilon_r| \leq
    ///   2^{\lfloor\log_2 |x|\rfloor-p}$.
    /// - If $\arg(x)/\pi$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)/\pi$ is nonzero, and $m_\theta$ is not `Nearest`, then $|\varepsilon_\theta| <
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p+1}$.
    /// - If $\arg(x)/\pi$ is nonzero, and $m_\theta$ is `Nearest`, then $|\varepsilon_\theta| \leq
    ///   2^{\lfloor\log_2 |\arg(x)/\pi|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum precision of the parts of the input.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_pi_prec_round`]; see those functions for the special cases, overflow,
    /// and underflow. In particular, if one part of $x$ is infinite and the other is NaN, the
    /// absolute value is $\infty$ and the argument is NaN.
    ///
    /// If you want to specify the output precisions, consider using
    /// [`ComplexFloat::polar_form_pi_prec_round`] instead.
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
    /// Panics if `rm_abs` is `Exact` but the absolute value cannot be represented exactly with the
    /// maximum precision of the parts of the input, or if `rm_arg` is `Exact` but the argument, in
    /// the units used here, cannot be.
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
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_round_ref(Floor, Ceiling);
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-0.4611606821");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_round_ref(Ceiling, Floor);
    /// assert_eq!(r.to_string(), "2.738643318");
    /// assert_eq!(theta.to_string(), "-0.4611606859");
    /// assert_eq!(o_r, Greater);
    /// assert_eq!(o_theta, Less);
    ///
    /// let (r, theta, o_r, o_theta) = x.polar_form_pi_round_ref(Nearest, Nearest);
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-0.4611606821");
    /// assert_eq!(o_r, Less);
    /// assert_eq!(o_theta, Greater);
    /// ```
    #[inline]
    pub fn polar_form_pi_round_ref(
        &self,
        rm_abs: RoundingMode,
        rm_arg: RoundingMode,
    ) -> (Float, Float, Ordering, Ordering) {
        let (abs, o_abs) = self.abs_round_ref(rm_abs);
        let (arg, o_arg) = self.arg_pi_round_ref(rm_arg);
        (abs, arg, o_abs, o_arg)
    }
}

impl PolarForm for ComplexFloat {
    type Output = Float;

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument in radians, taking the [`ComplexFloat`] by value. The results are [`Float`]s. The
    /// precision of both is the maximum precision of the parts of the input, and they are rounded
    /// to the nearest values of that precision.
    ///
    /// $$
    /// f(x) = (|x|+\varepsilon_r, \arg(x)+\varepsilon_\theta).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |x|\rfloor-p}$.
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, then $|\varepsilon_\theta| \leq 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum precision of the parts of the input.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_prec_round`]; see those functions for the special cases, overflow, and
    /// underflow. In particular, if one part of $x$ is infinite and the other is NaN, the absolute
    /// value is $\infty$ and the argument is NaN.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::polar_form_round`] instead. If you want to specify the output precisions,
    /// consider using [`ComplexFloat::polar_form_prec`]. If you want both of these things, consider
    /// using [`ComplexFloat::polar_form_prec_round`].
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
    /// use malachite_base::num::trigonometric::traits::PolarForm;
    /// use malachite_float::ComplexFloat;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (r, theta) = x.polar_form();
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-1.448779017");
    ///
    /// let x = ComplexFloat::from_str("-1.5").unwrap();
    /// let (r, theta) = x.polar_form();
    /// assert_eq!(r.to_string(), "1.5");
    /// assert_eq!(theta.to_string(), "3.0");
    ///
    /// let x = ComplexFloat::from_str("-1.5-0.0i").unwrap();
    /// let (r, theta) = x.polar_form();
    /// assert_eq!(r.to_string(), "1.5");
    /// assert_eq!(theta.to_string(), "-3.0");
    /// ```
    #[inline]
    fn polar_form(self) -> (Float, Float) {
        ((&self).abs(), self.arg())
    }
}

impl PolarForm for &ComplexFloat {
    type Output = Float;

    /// Computes the polar form of a [`ComplexFloat`], its absolute value and its argument, with the
    /// argument in radians, taking the [`ComplexFloat`] by reference. The results are [`Float`]s.
    /// The precision of both is the maximum precision of the parts of the input, and they are
    /// rounded to the nearest values of that precision.
    ///
    /// $$
    /// f(x) = (|x|+\varepsilon_r, \arg(x)+\varepsilon_\theta).
    /// $$
    /// - If $|x|$ is infinite, zero, or NaN, $\varepsilon_r$ may be ignored or assumed to be 0.
    /// - If $|x|$ is finite and nonzero, then $|\varepsilon_r| \leq 2^{\lfloor\log_2
    ///   |x|\rfloor-p}$.
    /// - If $\arg(x)$ is zero or NaN, $\varepsilon_\theta$ may be ignored or assumed to be 0.
    /// - If $\arg(x)$ is nonzero, then $|\varepsilon_\theta| \leq 2^{\lfloor\log_2
    ///   |\arg(x)|\rfloor-p}$.
    ///
    /// Here $p$ is the maximum precision of the parts of the input.
    ///
    /// If $r$ is the absolute value and $\theta$ is the argument in radians, then $x=re^{i\theta}$.
    /// The results are the same as those of [`ComplexFloat::abs_prec_round`] and
    /// [`ComplexFloat::arg_prec_round`]; see those functions for the special cases, overflow, and
    /// underflow. In particular, if one part of $x$ is infinite and the other is NaN, the absolute
    /// value is $\infty$ and the argument is NaN.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::polar_form_round`] instead. If you want to specify the output precisions,
    /// consider using [`ComplexFloat::polar_form_prec`]. If you want both of these things, consider
    /// using [`ComplexFloat::polar_form_prec_round`].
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
    /// use malachite_base::num::trigonometric::traits::PolarForm;
    /// use malachite_float::ComplexFloat;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (r, theta) = (&x).polar_form();
    /// assert_eq!(r.to_string(), "2.738643289");
    /// assert_eq!(theta.to_string(), "-1.448779017");
    ///
    /// let x = ComplexFloat::from_str("-1.5").unwrap();
    /// let (r, theta) = (&x).polar_form();
    /// assert_eq!(r.to_string(), "1.5");
    /// assert_eq!(theta.to_string(), "3.0");
    ///
    /// let x = ComplexFloat::from_str("-1.5-0.0i").unwrap();
    /// let (r, theta) = (&x).polar_form();
    /// assert_eq!(r.to_string(), "1.5");
    /// assert_eq!(theta.to_string(), "-3.0");
    /// ```
    #[inline]
    fn polar_form(self) -> (Float, Float) {
        (self.abs(), self.arg())
    }
}
