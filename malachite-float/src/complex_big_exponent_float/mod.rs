// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::BigExponentFloat;

/// A complex floating-point number with arbitrarily large exponents: a complex number whose real
/// and imaginary parts are both [`BigExponentFloat`]s.
///
/// The fields are public, since every combination of real and imaginary parts is a valid
/// `ComplexBigExponentFloat`. In particular, either part may be NaN or infinite. The differences
/// from a [`ComplexFloat`](crate::ComplexFloat) are those between a [`BigExponentFloat`] and a
/// [`Float`](crate::Float): the exponents are unbounded, the parts have no stored precision, and
/// there is no negative zero.
///
/// This is the counterpart of FLINT's `acf_t`.
pub struct ComplexBigExponentFloat {
    /// The real part.
    pub real: BigExponentFloat,
    /// The imaginary part.
    pub imaginary: BigExponentFloat,
}

impl ComplexBigExponentFloat {
    /// Determines whether a [`ComplexBigExponentFloat`] is valid: whether its real and imaginary
    /// parts are both valid [`BigExponentFloat`]s.
    ///
    /// This function is only available when the `test_build` feature is enabled.
    #[cfg(feature = "test_build")]
    pub fn is_valid(&self) -> bool {
        self.real.is_valid() && self.imaginary.is_valid()
    }
}

/// Basic constants of [`ComplexBigExponentFloat`]s.
pub mod basic;
/// Functions for converting [`ComplexBigExponentFloat`]s to and from other types.
pub mod conversion;
