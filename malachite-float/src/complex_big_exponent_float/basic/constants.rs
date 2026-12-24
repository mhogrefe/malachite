// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_base::named::Named;
use malachite_base::num::basic::traits::{I, NaN, NegativeI, NegativeOne, One, OneHalf, Two, Zero};

/// The constant 0.
impl Zero for ComplexBigExponentFloat {
    const ZERO: Self = Self {
        real: BigExponentFloat::ZERO,
        imaginary: BigExponentFloat::ZERO,
    };
}

/// The constant 1.
impl One for ComplexBigExponentFloat {
    const ONE: Self = Self {
        real: BigExponentFloat::ONE,
        imaginary: BigExponentFloat::ZERO,
    };
}

/// The constant 2.
impl Two for ComplexBigExponentFloat {
    const TWO: Self = Self {
        real: BigExponentFloat::TWO,
        imaginary: BigExponentFloat::ZERO,
    };
}

/// The constant $-1$.
impl NegativeOne for ComplexBigExponentFloat {
    const NEGATIVE_ONE: Self = Self {
        real: BigExponentFloat::NEGATIVE_ONE,
        imaginary: BigExponentFloat::ZERO,
    };
}

/// The constant 1/2.
impl OneHalf for ComplexBigExponentFloat {
    const ONE_HALF: Self = Self {
        real: BigExponentFloat::ONE_HALF,
        imaginary: BigExponentFloat::ZERO,
    };
}

/// The constant $i$.
impl I for ComplexBigExponentFloat {
    const I: Self = Self {
        real: BigExponentFloat::ZERO,
        imaginary: BigExponentFloat::ONE,
    };
}

/// The constant $-i$.
impl NegativeI for ComplexBigExponentFloat {
    const NEGATIVE_I: Self = Self {
        real: BigExponentFloat::ZERO,
        imaginary: BigExponentFloat::NEGATIVE_ONE,
    };
}

/// The constant NaN: both parts are NaN.
impl NaN for ComplexBigExponentFloat {
    const NAN: Self = Self {
        real: BigExponentFloat::NAN,
        imaginary: BigExponentFloat::NAN,
    };
}

impl Default for ComplexBigExponentFloat {
    /// The default value of a [`ComplexBigExponentFloat`], whose parts are both NaN, the default
    /// value of a [`BigExponentFloat`].
    fn default() -> Self {
        Self::NAN
    }
}

// Implements `Named` for `ComplexBigExponentFloat`.
impl_named!(ComplexBigExponentFloat);
