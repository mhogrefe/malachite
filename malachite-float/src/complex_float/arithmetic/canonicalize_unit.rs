// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::complex_float::comparison::cmp_abs::{abs_is_infinite, abs_is_nan};
use crate::{ComplexFloat, Float};
use core::cmp::max;
use malachite_base::num::arithmetic::traits::{CanonicalizeUnit, CanonicalizeUnitAssign, IsUnit};
use malachite_base::num::basic::traits::{Infinity, NaN, Zero};

impl CanonicalizeUnit for ComplexFloat {
    type Output = Self;

    /// Brings a [`ComplexFloat`] into canonical unit form, taking it by value. A finite nonzero
    /// [`ComplexFloat`] is a unit, since it has a multiplicative inverse, so its canonical form is
    /// 1, whose precision is the maximum of the precisions of the nonzero parts. The other values
    /// are not units, and their canonical form is their absolute value: zero becomes $0.0$, a value
    /// with an infinite part becomes $\infty$, even if its other part is NaN, and any other value
    /// with a NaN part becomes NaN. The imaginary part of the result is always zero, with a
    /// positive sign.
    ///
    /// $$
    /// f(z) = 1 \text{ if $z$ is finite and nonzero, and } |z| \text{ otherwise}.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::CanonicalizeUnit;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.5-2.0i")
    ///         .unwrap()
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "1.0"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("0.0")
    ///         .unwrap()
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "0.0"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("NaN-Infinity*i")
    ///         .unwrap()
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "Infinity"
    /// );
    /// assert_eq!(
    ///     ComplexFloat::from_str("1.5+NaN*i")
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

impl CanonicalizeUnit for &ComplexFloat {
    type Output = ComplexFloat;

    /// Brings a [`ComplexFloat`] into canonical unit form, taking it by reference. A finite nonzero
    /// [`ComplexFloat`] is a unit, since it has a multiplicative inverse, so its canonical form is
    /// 1, whose precision is the maximum of the precisions of the nonzero parts. The other values
    /// are not units, and their canonical form is their absolute value: zero becomes $0.0$, a value
    /// with an infinite part becomes $\infty$, even if its other part is NaN, and any other value
    /// with a NaN part becomes NaN. The imaginary part of the result is always zero, with a
    /// positive sign.
    ///
    /// $$
    /// f(z) = 1 \text{ if $z$ is finite and nonzero, and } |z| \text{ otherwise}.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::CanonicalizeUnit;
    /// use malachite_float::ComplexFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.5-2.0i").unwrap())
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "1.0"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("0.0").unwrap())
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "0.0"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("NaN-Infinity*i").unwrap())
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "Infinity"
    /// );
    /// assert_eq!(
    ///     (&ComplexFloat::from_str("1.5+NaN*i").unwrap())
    ///         .canonicalize_unit()
    ///         .to_string(),
    ///     "NaN"
    /// );
    /// ```
    fn canonicalize_unit(self) -> ComplexFloat {
        ComplexFloat {
            real: if self.is_unit() {
                Float::one_prec(max(
                    self.real.get_prec().unwrap_or(1),
                    self.imaginary.get_prec().unwrap_or(1),
                ))
            } else if abs_is_infinite(&self.real, &self.imaginary) {
                Float::INFINITY
            } else if abs_is_nan(&self.real, &self.imaginary) {
                Float::NAN
            } else {
                Float::ZERO
            },
            imaginary: Float::ZERO,
        }
    }
}

impl CanonicalizeUnitAssign for ComplexFloat {
    /// Brings a [`ComplexFloat`] into canonical unit form in place. A finite nonzero
    /// [`ComplexFloat`] is a unit, since it has a multiplicative inverse, so its canonical form is
    /// 1, whose precision is the maximum of the precisions of the nonzero parts. The other values
    /// are not units, and their canonical form is their absolute value: zero becomes $0.0$, a value
    /// with an infinite part becomes $\infty$, even if its other part is NaN, and any other value
    /// with a NaN part becomes NaN. The imaginary part of the result is always zero, with a
    /// positive sign.
    ///
    /// $$
    /// z \gets 1 \text{ if $z$ is finite and nonzero, and } |z| \text{ otherwise}.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::CanonicalizeUnitAssign;
    /// use malachite_float::ComplexFloat;
    ///
    /// let mut x = ComplexFloat::from_str("1.5-2.0i").unwrap();
    /// x.canonicalize_unit_assign();
    /// assert_eq!(x.to_string(), "1.0");
    ///
    /// let mut x = ComplexFloat::from_str("0.0").unwrap();
    /// x.canonicalize_unit_assign();
    /// assert_eq!(x.to_string(), "0.0");
    ///
    /// let mut x = ComplexFloat::from_str("NaN-Infinity*i").unwrap();
    /// x.canonicalize_unit_assign();
    /// assert_eq!(x.to_string(), "Infinity");
    ///
    /// let mut x = ComplexFloat::from_str("1.5+NaN*i").unwrap();
    /// x.canonicalize_unit_assign();
    /// assert_eq!(x.to_string(), "NaN");
    /// ```
    #[inline]
    fn canonicalize_unit_assign(&mut self) {
        *self = (&*self).canonicalize_unit();
    }
}
