// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexFloat, Float};
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::conversion::traits::ImaginaryFrom;

impl<T> ImaginaryFrom<T> for ComplexFloat
where
    Float: From<T>,
{
    /// Converts a value of any type that always converts to a [`Float`], including [`Float`]
    /// itself, to a purely imaginary [`ComplexFloat`].
    ///
    /// The value becomes the imaginary part, and the real part is zero.
    ///
    /// # Worst-case complexity
    /// Same as the complexity of the corresponding [`Float`] conversion.
    ///
    /// # Examples
    /// ```
    /// use malachite_base::num::conversion::traits::ImaginaryFrom;
    /// use malachite_float::{ComplexFloat, Float};
    ///
    /// let z = ComplexFloat::imaginary_from(-123);
    /// assert_eq!(z.real.to_string(), "0.0");
    /// assert_eq!(z.imaginary.to_string(), "-123.0");
    ///
    /// let z = ComplexFloat::imaginary_from(Float::from(1.5));
    /// assert_eq!(z.real.to_string(), "0.0");
    /// assert_eq!(z.imaginary.to_string(), "1.5");
    /// ```
    #[inline]
    fn imaginary_from(x: T) -> Self {
        Self {
            real: Float::ZERO,
            imaginary: Float::from(x),
        }
    }
}
