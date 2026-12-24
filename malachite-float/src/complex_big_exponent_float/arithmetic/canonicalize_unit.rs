// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::comparison::cmp_abs::{abs_is_infinite, abs_is_nan};
use crate::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_base::num::arithmetic::traits::{CanonicalizeUnit, CanonicalizeUnitAssign, IsUnit};
use malachite_base::num::basic::traits::{Infinity, NaN, One, Zero};

impl CanonicalizeUnit for ComplexBigExponentFloat {
    type Output = Self;

    /// Brings a [`ComplexBigExponentFloat`] into canonical unit form, taking it by value. A finite
    /// nonzero [`ComplexBigExponentFloat`] is a unit, since it has a multiplicative inverse, so its
    /// canonical form is 1. The other values are not units, and their canonical form is their
    /// absolute value: zero becomes $0.0$, a value with an infinite part becomes $\infty$, even if
    /// its other part is NaN, and any other value with a NaN part becomes NaN. The imaginary part
    /// of the result is always zero.
    ///
    /// $$
    /// f(z) = 1 \text{ if $z$ is finite and nonzero, and } |z| \text{ otherwise}.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::CanonicalizeUnit;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "1.0"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("0.0")
    ///         .unwrap()
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "0.0"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("NaN-Infinity*i")
    ///         .unwrap()
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "Infinity"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.5+NaN*i")
    ///         .unwrap()
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "NaN"
    /// );
    /// ```
    #[inline]
    fn canonicalize_unit(self) -> Self {
        (&self).canonicalize_unit()
    }
}

impl CanonicalizeUnit for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Brings a [`ComplexBigExponentFloat`] into canonical unit form, taking it by reference. A
    /// finite nonzero [`ComplexBigExponentFloat`] is a unit, since it has a multiplicative inverse,
    /// so its canonical form is 1. The other values are not units, and their canonical form is
    /// their absolute value: zero becomes $0.0$, a value with an infinite part becomes $\infty$,
    /// even if its other part is NaN, and any other value with a NaN part becomes NaN. The
    /// imaginary part of the result is always zero.
    ///
    /// $$
    /// f(z) = 1 \text{ if $z$ is finite and nonzero, and } |z| \text{ otherwise}.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::CanonicalizeUnit;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap())
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "1.0"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("0.0").unwrap())
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "0.0"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("NaN-Infinity*i").unwrap())
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "Infinity"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.5+NaN*i").unwrap())
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "NaN"
    /// );
    /// ```
    fn canonicalize_unit(self) -> ComplexBigExponentFloat {
        ComplexBigExponentFloat {
            real: if self.is_unit() {
                BigExponentFloat::ONE
            } else if abs_is_infinite(&self.real, &self.imaginary) {
                BigExponentFloat::INFINITY
            } else if abs_is_nan(&self.real, &self.imaginary) {
                BigExponentFloat::NAN
            } else {
                BigExponentFloat::ZERO
            },
            imaginary: BigExponentFloat::ZERO,
        }
    }
}

impl CanonicalizeUnitAssign for ComplexBigExponentFloat {
    /// Brings a [`ComplexBigExponentFloat`] into canonical unit form in place. A finite nonzero
    /// [`ComplexBigExponentFloat`] is a unit, since it has a multiplicative inverse, so its
    /// canonical form is 1. The other values are not units, and their canonical form is their
    /// absolute value: zero becomes $0.0$, a value with an infinite part becomes $\infty$, even if
    /// its other part is NaN, and any other value with a NaN part becomes NaN. The imaginary part
    /// of the result is always zero.
    ///
    /// $$
    /// z \gets 1 \text{ if $z$ is finite and nonzero, and } |z| \text{ otherwise}.
    /// $$
    ///
    /// # Worst-case complexity
    /// Constant time and additional memory.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::CanonicalizeUnitAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5-2.0i").unwrap();
    /// x.canonicalize_unit_assign();
    /// assert_eq!(x.to_string(), "1.0");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("0.0").unwrap();
    /// x.canonicalize_unit_assign();
    /// assert_eq!(x.to_string(), "0.0");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("NaN-Infinity*i").unwrap();
    /// x.canonicalize_unit_assign();
    /// assert_eq!(x.to_string(), "Infinity");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.5+NaN*i").unwrap();
    /// x.canonicalize_unit_assign();
    /// assert_eq!(x.to_string(), "NaN");
    /// ```
    #[inline]
    fn canonicalize_unit_assign(&mut self) {
        *self = (&*self).canonicalize_unit();
    }
}
