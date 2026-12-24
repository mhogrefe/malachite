// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use malachite_base::num::arithmetic::traits::{
    CanonicalUnitIPow, CanonicalizeGaussianUnit, CanonicalizeGaussianUnitAssign, MulIPow,
    MulIPowAssign,
};

impl CanonicalizeGaussianUnit for ComplexBigExponentFloat {
    type Output = Self;

    /// Brings a [`ComplexBigExponentFloat`] into canonical Gaussian-unit form, taking it by value.
    /// The result is the Gaussian associate $z i^k$ whose argument lies in $(-\pi/4, \pi/4]$, where
    /// $k$ is given by
    /// [`canonical_unit_i_pow`](malachite_base::num::arithmetic::traits::CanonicalUnitIPow), whose
    /// documentation describes the special cases. The result is exact. This differs from
    /// [`canonicalize_unit`](malachite_base::num::arithmetic::traits::CanonicalizeUnit), which
    /// gives 1 for every finite nonzero [`ComplexBigExponentFloat`], since those are the units.
    ///
    /// $$
    /// f(z) = i^k z.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::CanonicalizeGaussianUnit;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("-1.0+2.0i")
    ///         .unwrap()
    ///         .canonicalize_gaussian_unit()
    ///         .to_string(),
    ///     "2.0+1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("1.0-1.0i")
    ///         .unwrap()
    ///         .canonicalize_gaussian_unit()
    ///         .to_string(),
    ///     "1.0+1.0i"
    /// );
    /// assert_eq!(
    ///     ComplexBigExponentFloat::from_str("NaN-Infinity*i")
    ///         .unwrap()
    ///         .canonicalize_gaussian_unit()
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn canonicalize_gaussian_unit(mut self) -> Self {
        self.canonicalize_gaussian_unit_assign();
        self
    }
}

impl CanonicalizeGaussianUnit for &ComplexBigExponentFloat {
    type Output = ComplexBigExponentFloat;

    /// Brings a [`ComplexBigExponentFloat`] into canonical Gaussian-unit form, taking it by
    /// reference. The result is the Gaussian associate $z i^k$ whose argument lies in $(-\pi/4,
    /// \pi/4]$, where $k$ is given by
    /// [`canonical_unit_i_pow`](malachite_base::num::arithmetic::traits::CanonicalUnitIPow), whose
    /// documentation describes the special cases. The result is exact. This differs from
    /// [`canonicalize_unit`](malachite_base::num::arithmetic::traits::CanonicalizeUnit), which
    /// gives 1 for every finite nonzero [`ComplexBigExponentFloat`], since those are the units.
    ///
    /// $$
    /// f(z) = i^k z.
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
    /// use malachite_base::num::arithmetic::traits::CanonicalizeGaussianUnit;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("-1.0+2.0i").unwrap())
    ///         .canonicalize_gaussian_unit()
    ///         .to_string(),
    ///     "2.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("1.0-1.0i").unwrap())
    ///         .canonicalize_gaussian_unit()
    ///         .to_string(),
    ///     "1.0+1.0i"
    /// );
    /// assert_eq!(
    ///     (&ComplexBigExponentFloat::from_str("NaN-Infinity*i").unwrap())
    ///         .canonicalize_gaussian_unit()
    ///         .to_string(),
    ///     "Infinity+NaN*i"
    /// );
    /// ```
    #[inline]
    fn canonicalize_gaussian_unit(self) -> ComplexBigExponentFloat {
        self.mul_i_pow(self.canonical_unit_i_pow())
    }
}

impl CanonicalizeGaussianUnitAssign for ComplexBigExponentFloat {
    /// Brings a [`ComplexBigExponentFloat`] into canonical Gaussian-unit form in place. The result
    /// is the Gaussian associate $z i^k$ whose argument lies in $(-\pi/4, \pi/4]$, where $k$ is
    /// given by
    /// [`canonical_unit_i_pow`](malachite_base::num::arithmetic::traits::CanonicalUnitIPow), whose
    /// documentation describes the special cases. The result is exact. This differs from
    /// [`canonicalize_unit`](malachite_base::num::arithmetic::traits::CanonicalizeUnit), which
    /// gives 1 for every finite nonzero [`ComplexBigExponentFloat`], since those are the units.
    ///
    /// $$
    /// z \gets i^k z.
    /// $$
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the real and imaginary parts.
    ///
    /// # Examples
    /// ```
    /// use core::str::FromStr;
    /// use malachite_base::num::arithmetic::traits::CanonicalizeGaussianUnitAssign;
    /// use malachite_float::ComplexBigExponentFloat;
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("-1.0+2.0i").unwrap();
    /// x.canonicalize_gaussian_unit_assign();
    /// assert_eq!(x.to_string(), "2.0+1.0i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("1.0-1.0i").unwrap();
    /// x.canonicalize_gaussian_unit_assign();
    /// assert_eq!(x.to_string(), "1.0+1.0i");
    ///
    /// let mut x = ComplexBigExponentFloat::from_str("NaN-Infinity*i").unwrap();
    /// x.canonicalize_gaussian_unit_assign();
    /// assert_eq!(x.to_string(), "Infinity+NaN*i");
    /// ```
    #[inline]
    fn canonicalize_gaussian_unit_assign(&mut self) {
        self.mul_i_pow_assign(self.canonical_unit_i_pow());
    }
}
