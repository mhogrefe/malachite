// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Float;

/// A complex floating-point number: a complex number whose real and imaginary parts are both
/// [`Float`]s.
///
/// The fields are public, since every combination of real and imaginary parts is a valid
/// `ComplexFloat`. In particular, the parts may have different precisions, and either part may be
/// NaN, infinite, or a zero of either sign.
///
/// This is the counterpart of the `mpc_t` type in [MPC](https://www.multiprecision.org/mpc/). As
/// with [`Float`]s and `mpfr_t`s, one difference is that a part that is NaN, infinite, or zero has
/// no precision.
pub struct ComplexFloat {
    /// The real part.
    pub real: Float,
    /// The imaginary part.
    pub imaginary: Float,
}

impl ComplexFloat {
    /// Determines whether a [`ComplexFloat`] is valid: whether its real and imaginary parts are
    /// both valid [`Float`]s.
    ///
    /// This function is only available when the `test_build` feature is enabled.
    #[cfg(feature = "test_build")]
    pub fn is_valid(&self) -> bool {
        self.real.is_valid() && self.imaginary.is_valid()
    }
}

/// Basic constants of [`ComplexFloat`]s.
pub mod basic;
/// Functions for converting [`ComplexFloat`]s to and from other types.
pub mod conversion;
