// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexFloat, Float};
use core::cmp::Ordering;
use malachite_base::rounding_modes::RoundingMode;

impl ComplexFloat {
    /// Sets the precisions of the parts of a [`ComplexFloat`], rounding the parts with the
    /// specified rounding modes if necessary. Two [`Ordering`]s are returned, indicating whether
    /// the rounded real and imaginary parts are less than, equal to, or greater than the original
    /// ones. Whenever a part is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part is rounded as by [`Float::set_prec_round`](crate::Float::set_prec_round). A part
    /// that is NaN, infinite, or zero is unchanged, and still has no precision. A part may
    /// overflow, but not underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::set_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the input.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the given precision.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::rounding_modes::RoundingMode::*;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut z = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = z.set_prec_round(5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.328-2.7182808i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut z = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = z.set_prec_round(20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.33333349-2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    pub fn set_prec_round(
        &mut self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Ordering, Ordering) {
        (
            self.real.set_prec_round(prec_re, rm_re),
            self.imaginary.set_prec_round(prec_im, rm_im),
        )
    }

    /// Sets the precisions of the parts of a [`ComplexFloat`], rounding the parts to the nearest
    /// values if necessary. Two [`Ordering`]s are returned, indicating whether the rounded real and
    /// imaginary parts are less than, equal to, or greater than the original ones. Whenever a part
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Each part is rounded as by [`Float::set_prec_round`](crate::Float::set_prec_round). A part
    /// that is NaN, infinite, or zero is unchanged, and still has no precision. A part may
    /// overflow, but not underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::set_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the input.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let mut z = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = z.set_prec(5, 20);
    /// assert_eq!(z.to_string(), "0.328-2.7182808i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let mut z = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    /// let (o_re, o_im) = z.set_prec(20, 5);
    /// assert_eq!(z.to_string(), "0.33333349-2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn set_prec(&mut self, prec_re: u64, prec_im: u64) -> (Ordering, Ordering) {
        (
            self.real.set_prec(prec_re),
            self.imaginary.set_prec(prec_im),
        )
    }

    /// Creates a [`ComplexFloat`] from another [`ComplexFloat`], with parts that may have different
    /// precisions, rounding the parts with the specified rounding modes if necessary. The input is
    /// taken by value. Two [`Ordering`]s are also returned, indicating whether the rounded real and
    /// imaginary parts are less than, equal to, or greater than the original ones. Whenever a part
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part is rounded as by
    /// [`Float::from_float_prec_round`](crate::Float::from_float_prec_round). A part that is NaN,
    /// infinite, or zero is unchanged, and still has no precision. A part may overflow, but not
    /// underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_complex_float_prec`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the input.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_complex_float_prec_round(x.clone(), 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.328-2.7182808i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_complex_float_prec_round(x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.33333349-2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn from_complex_float_prec_round(
        x: Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_float_prec_round(x.real, prec_re, rm_re);
        let (imaginary, o_im) = Float::from_float_prec_round(x.imaginary, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Creates a [`ComplexFloat`] from another [`ComplexFloat`], with parts that may have different
    /// precisions, rounding the parts with the specified rounding modes if necessary. The input is
    /// taken by reference. Two [`Ordering`]s are also returned, indicating whether the rounded real
    /// and imaginary parts are less than, equal to, or greater than the original ones. Whenever a
    /// part is NaN, its [`Ordering`] is `Equal`.
    ///
    /// See [`RoundingMode`] for a description of the possible rounding modes.
    ///
    /// Each part is rounded as by
    /// [`Float::from_float_prec_round`](crate::Float::from_float_prec_round). A part that is NaN,
    /// infinite, or zero is unchanged, and still has no precision. A part may overflow, but not
    /// underflow.
    ///
    /// If you know you'll be using `Nearest` for both parts, consider using
    /// [`ComplexFloat::from_complex_float_prec_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the input.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero, or if a rounding mode is `Exact` but the
    /// corresponding part cannot be represented exactly with the given precision.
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
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_complex_float_prec_round_ref(&x, 5, 20, Floor, Ceiling);
    /// assert_eq!(z.to_string(), "0.328-2.7182808i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) =
    ///     ComplexFloat::from_complex_float_prec_round_ref(&x, 20, 5, Nearest, Nearest);
    /// assert_eq!(z.to_string(), "0.33333349-2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn from_complex_float_prec_round_ref(
        x: &Self,
        prec_re: u64,
        prec_im: u64,
        rm_re: RoundingMode,
        rm_im: RoundingMode,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_float_prec_round_ref(&x.real, prec_re, rm_re);
        let (imaginary, o_im) = Float::from_float_prec_round_ref(&x.imaginary, prec_im, rm_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Creates a [`ComplexFloat`] from another [`ComplexFloat`], with parts that may have different
    /// precisions, rounding the parts to the nearest values if necessary. The input is taken by
    /// value. Two [`Ordering`]s are also returned, indicating whether the rounded real and
    /// imaginary parts are less than, equal to, or greater than the original ones. Whenever a part
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Each part is rounded as by
    /// [`Float::from_float_prec_round`](crate::Float::from_float_prec_round). A part that is NaN,
    /// infinite, or zero is unchanged, and still has no precision. A part may overflow, but not
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_complex_float_prec_round`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the input.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_complex_float_prec(x.clone(), 5, 20);
    /// assert_eq!(z.to_string(), "0.328-2.7182808i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_complex_float_prec(x, 20, 5);
    /// assert_eq!(z.to_string(), "0.33333349-2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn from_complex_float_prec(
        x: Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_float_prec(x.real, prec_re);
        let (imaginary, o_im) = Float::from_float_prec(x.imaginary, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }

    /// Creates a [`ComplexFloat`] from another [`ComplexFloat`], with parts that may have different
    /// precisions, rounding the parts to the nearest values if necessary. The input is taken by
    /// reference. Two [`Ordering`]s are also returned, indicating whether the rounded real and
    /// imaginary parts are less than, equal to, or greater than the original ones. Whenever a part
    /// is NaN, its [`Ordering`] is `Equal`.
    ///
    /// Each part is rounded as by
    /// [`Float::from_float_prec_round`](crate::Float::from_float_prec_round). A part that is NaN,
    /// infinite, or zero is unchanged, and still has no precision. A part may overflow, but not
    /// underflow.
    ///
    /// If you want to use rounding modes other than `Nearest`, consider using
    /// [`ComplexFloat::from_complex_float_prec_round_ref`] instead.
    ///
    /// # Worst-case complexity
    /// $T(n, m) = O(n + m)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, $n$ is `max(prec_re, prec_im)`, and $m$ is the
    /// maximum of the numbers of significant bits of the parts of the input.
    ///
    /// # Panics
    /// Panics if `prec_re` or `prec_im` is zero.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_float::ComplexFloat;
    /// use std::cmp::Ordering::*;
    ///
    /// let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_complex_float_prec_ref(&x, 5, 20);
    /// assert_eq!(z.to_string(), "0.328-2.7182808i");
    /// assert_eq!(o_re, Less);
    /// assert_eq!(o_im, Greater);
    ///
    /// let (z, o_re, o_im) = ComplexFloat::from_complex_float_prec_ref(&x, 20, 5);
    /// assert_eq!(z.to_string(), "0.33333349-2.75i");
    /// assert_eq!(o_re, Greater);
    /// assert_eq!(o_im, Less);
    /// ```
    #[inline]
    pub fn from_complex_float_prec_ref(
        x: &Self,
        prec_re: u64,
        prec_im: u64,
    ) -> (Self, Ordering, Ordering) {
        let (real, o_re) = Float::from_float_prec_ref(&x.real, prec_re);
        let (imaginary, o_im) = Float::from_float_prec_ref(&x.imaginary, prec_im);
        (Self { real, imaginary }, o_re, o_im)
    }
}
