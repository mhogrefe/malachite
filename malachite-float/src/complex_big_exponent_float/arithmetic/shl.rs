// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::ComplexBigExponentFloat;
use core::ops::{Shl, ShlAssign};

macro_rules! impl_shl {
    ($t:ident) => {
        impl Shl<$t> for ComplexBigExponentFloat {
            type Output = ComplexBigExponentFloat;

            /// Left-shifts a [`ComplexBigExponentFloat`] (multiplies it by a power of 2), taking it
            /// by value. Both parts are shifted.
            ///
            /// NaNs, infinities, and zeros are unchanged. The result is exact. A negative shift
            /// amount shifts in the opposite direction.
            ///
            /// $$
            /// f(z, k) = z2^k.
            /// $$
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n)$
            ///
            /// $M(n) = O(n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of bits
            /// of the parts' exponents.
            ///
            /// # Examples
            /// See [here](super::shl#shl).
            #[inline]
            fn shl(mut self, bits: $t) -> ComplexBigExponentFloat {
                self <<= bits;
                self
            }
        }

        impl Shl<$t> for &ComplexBigExponentFloat {
            type Output = ComplexBigExponentFloat;

            /// Left-shifts a [`ComplexBigExponentFloat`] (multiplies it by a power of 2), taking it
            /// by reference. Both parts are shifted.
            ///
            /// NaNs, infinities, and zeros are unchanged. The result is exact. A negative shift
            /// amount shifts in the opposite direction.
            ///
            /// $$
            /// f(z, k) = z2^k.
            /// $$
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n)$
            ///
            /// $M(n) = O(n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of
            /// significant bits of the real and imaginary parts.
            ///
            /// # Examples
            /// See [here](super::shl#shl).
            #[inline]
            fn shl(self, bits: $t) -> ComplexBigExponentFloat {
                ComplexBigExponentFloat {
                    real: &self.real << bits,
                    imaginary: &self.imaginary << bits,
                }
            }
        }

        impl ShlAssign<$t> for ComplexBigExponentFloat {
            /// Left-shifts a [`ComplexBigExponentFloat`] (multiplies it by a power of 2), in place.
            /// Both parts are shifted.
            ///
            /// NaNs, infinities, and zeros are unchanged. The result is exact. A negative shift
            /// amount shifts in the opposite direction.
            ///
            /// $$
            /// z \gets z2^k.
            /// $$
            ///
            /// # Worst-case complexity
            /// $T(n) = O(n)$
            ///
            /// $M(n) = O(n)$
            ///
            /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of bits
            /// of the parts' exponents.
            ///
            /// # Examples
            /// See [here](super::shl#shl_assign).
            #[inline]
            fn shl_assign(&mut self, bits: $t) {
                self.real <<= bits;
                self.imaginary <<= bits;
            }
        }
    };
}
apply_to_primitive_ints!(impl_shl);
