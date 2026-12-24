// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{BigExponentFloat, ComplexBigExponentFloat, ComplexFloat};

impl From<ComplexFloat> for ComplexBigExponentFloat {
    /// Converts a [`ComplexFloat`] to a [`ComplexBigExponentFloat`], taking the [`ComplexFloat`] by
    /// value.
    ///
    /// The conversion is exact. The precisions of the parts and the signs of zeros are lost, since
    /// a [`BigExponentFloat`] has neither.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `x`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::{ComplexBigExponentFloat, ComplexFloat};
    ///
    /// let z = ComplexBigExponentFloat::from(ComplexFloat::I);
    /// assert_eq!(z.real.to_string(), "0.0");
    /// assert_eq!(z.imaginary.to_string(), "1.0");
    /// ```
    #[inline]
    fn from(x: ComplexFloat) -> Self {
        Self {
            real: BigExponentFloat::from(x.real),
            imaginary: BigExponentFloat::from(x.imaginary),
        }
    }
}

impl From<&ComplexFloat> for ComplexBigExponentFloat {
    /// Converts a [`ComplexFloat`] to a [`ComplexBigExponentFloat`], taking the [`ComplexFloat`] by
    /// reference.
    ///
    /// The conversion is exact. The precisions of the parts and the signs of zeros are lost, since
    /// a [`BigExponentFloat`] has neither.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(n)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `x`.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::basic::traits::I;
    /// use malachite_float::{ComplexBigExponentFloat, ComplexFloat};
    ///
    /// let z = ComplexBigExponentFloat::from(&ComplexFloat::I);
    /// assert_eq!(z.real.to_string(), "0.0");
    /// assert_eq!(z.imaginary.to_string(), "1.0");
    /// ```
    #[inline]
    fn from(x: &ComplexFloat) -> Self {
        Self {
            real: BigExponentFloat::from(&x.real),
            imaginary: BigExponentFloat::from(&x.imaginary),
        }
    }
}
