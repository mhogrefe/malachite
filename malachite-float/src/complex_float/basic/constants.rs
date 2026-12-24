// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComplexFloat, Float};
use malachite_base::named::Named;
use malachite_base::num::basic::traits::{I, NaN, NegativeI, NegativeOne, One, OneHalf, Two, Zero};

/// The constant 0.
///
/// Both parts are positive zeros.
impl Zero for ComplexFloat {
    const ZERO: Self = Self {
        real: Float::ZERO,
        imaginary: Float::ZERO,
    };
}

/// The constant 1.
///
/// The zero part is a positive zero.
impl One for ComplexFloat {
    const ONE: Self = Self {
        real: Float::ONE,
        imaginary: Float::ZERO,
    };
}

/// The constant 2.
///
/// The zero part is a positive zero.
impl Two for ComplexFloat {
    const TWO: Self = Self {
        real: Float::TWO,
        imaginary: Float::ZERO,
    };
}

/// The constant $-1$.
///
/// The zero part is a positive zero.
impl NegativeOne for ComplexFloat {
    const NEGATIVE_ONE: Self = Self {
        real: Float::NEGATIVE_ONE,
        imaginary: Float::ZERO,
    };
}

/// The constant 1/2.
///
/// The zero part is a positive zero.
impl OneHalf for ComplexFloat {
    const ONE_HALF: Self = Self {
        real: Float::ONE_HALF,
        imaginary: Float::ZERO,
    };
}

/// The constant $i$.
///
/// The zero part is a positive zero.
impl I for ComplexFloat {
    const I: Self = Self {
        real: Float::ZERO,
        imaginary: Float::ONE,
    };
}

/// The constant $-i$.
///
/// The zero part is a positive zero.
impl NegativeI for ComplexFloat {
    const NEGATIVE_I: Self = Self {
        real: Float::ZERO,
        imaginary: Float::NEGATIVE_ONE,
    };
}

/// The constant NaN: both parts are NaN.
impl NaN for ComplexFloat {
    const NAN: Self = Self {
        real: Float::NAN,
        imaginary: Float::NAN,
    };
}

impl Default for ComplexFloat {
    /// The default value of a [`ComplexFloat`], whose parts are both NaN, the default value of a
    /// [`Float`].
    fn default() -> Self {
        Self::NAN
    }
}

// Implements `Named` for `ComplexFloat`.
impl_named!(ComplexFloat);
