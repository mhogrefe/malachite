// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexFloat;
use malachite_base::num::conversion::traits::ConvertibleFrom;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PrimitiveIntFromComplexFloatError;

macro_rules! impl_primitive_int_from {
    ($t: ident) => {
        impl TryFrom<ComplexFloat> for $t {
            type Error = PrimitiveIntFromComplexFloatError;

            /// Converts a [`ComplexFloat`] to a primitive integer, taking the [`ComplexFloat`] by
            /// value. An error is returned if the value is not an integer that the type can
            /// represent.
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n)$
            ///
            /// $M(n) = O(n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the number of significant
            /// bits of the real part of `x`.
            ///
            /// # Examples
            /// See [here](super::primitive_int_from_complex_float#try_from).
            fn try_from(x: ComplexFloat) -> Result<Self, Self::Error> {
                if x.imaginary == 0u32 {
                    Self::try_from(x.real).map_err(|_| PrimitiveIntFromComplexFloatError)
                } else {
                    Err(PrimitiveIntFromComplexFloatError)
                }
            }
        }

        impl TryFrom<&ComplexFloat> for $t {
            type Error = PrimitiveIntFromComplexFloatError;

            /// Converts a [`ComplexFloat`] to a primitive integer, taking the [`ComplexFloat`] by
            /// reference. An error is returned if the value is not an integer that the type can
            /// represent.
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n)$
            ///
            /// $M(n) = O(n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the number of significant
            /// bits of the real part of `x`.
            ///
            /// # Examples
            /// See [here](super::primitive_int_from_complex_float#try_from).
            fn try_from(x: &ComplexFloat) -> Result<Self, Self::Error> {
                if x.imaginary == 0u32 {
                    Self::try_from(&x.real).map_err(|_| PrimitiveIntFromComplexFloatError)
                } else {
                    Err(PrimitiveIntFromComplexFloatError)
                }
            }
        }

        impl ConvertibleFrom<&ComplexFloat> for $t {
            /// Determines whether a [`ComplexFloat`] can be converted to a primitive integer,
            /// taking the [`ComplexFloat`] by reference.
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n)$
            ///
            /// $M(n) = O(1)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the number of significant
            /// bits of the real part of `x`.
            ///
            /// # Examples
            /// See [here](super::primitive_int_from_complex_float#convertible_from).
            #[inline]
            fn convertible_from(x: &ComplexFloat) -> bool {
                x.imaginary == 0u32 && Self::convertible_from(&x.real)
            }
        }
    };
}
apply_to_primitive_ints!(impl_primitive_int_from);
