// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{BigExponentFloat, ComplexBigExponentFloat};
use malachite_base::num::basic::traits::Zero;

macro_rules! impl_from_primitive_float {
    ($t: ident) => {
        impl From<$t> for ComplexBigExponentFloat {
            /// Converts a primitive float to a [`ComplexBigExponentFloat`].
            ///
            /// The value becomes the real part, and the imaginary part is zero.
            ///
            /// # Worst-case complexity
            /// Constant time and additional memory.
            ///
            /// # Examples
            /// See [here](super::from_primitive_float#from).
            #[inline]
            fn from(x: $t) -> Self {
                Self {
                    real: BigExponentFloat::from(x),
                    imaginary: BigExponentFloat::ZERO,
                }
            }
        }
    };
}
apply_to_primitive_floats!(impl_from_primitive_float);
