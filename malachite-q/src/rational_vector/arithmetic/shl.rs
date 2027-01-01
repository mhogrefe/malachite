// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::Rational;
use crate::rational_vector::RationalVector;
use core::ops::{Shl, ShlAssign};

// Shifts every element left by `bits`.
fn shl_ref<T: Copy>(v: &RationalVector, bits: T) -> RationalVector
where
    for<'a> &'a Rational: Shl<T, Output = Rational>,
{
    RationalVector {
        elements: v.elements.iter().map(|x| x << bits).collect(),
    }
}

// Shifts every element left by `bits`, in place.
fn shl_assign<T: Copy>(v: &mut RationalVector, bits: T)
where
    Rational: ShlAssign<T>,
{
    for x in &mut v.elements {
        *x <<= bits;
    }
}

macro_rules! impl_rational_vector_shl_unsigned {
    ($t:ident) => {
        impl Shl<$t> for RationalVector {
            type Output = RationalVector;

            /// Left-shifts a [`RationalVector`] (multiplies it by a power of 2), taking it by
            /// value. Every element is shifted, and the dimension is unchanged.
            ///
            /// $f(v, k) = 2^kv$.
            ///
            /// # Worst-case complexity
            /// $T(n, m, k) = O(n + km)$
            ///
            /// $M(n, m, k) = O(n + km)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is the total number of bits of the
            /// elements, $m$ is `bits`, and $k$ is `self.dimension()`.
            ///
            /// # Examples
            /// See [here](super::shl#shl).
            #[inline]
            fn shl(mut self, bits: $t) -> RationalVector {
                self <<= bits;
                self
            }
        }

        impl Shl<$t> for &RationalVector {
            type Output = RationalVector;

            /// Left-shifts a [`RationalVector`] (multiplies it by a power of 2), taking it by
            /// reference. Every element is shifted, and the dimension is unchanged.
            ///
            /// $f(v, k) = 2^kv$.
            ///
            /// # Worst-case complexity
            /// $T(n, m, k) = O(n + km)$
            ///
            /// $M(n, m, k) = O(n + km)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is the total number of bits of the
            /// elements, $m$ is `bits`, and $k$ is `self.dimension()`.
            ///
            /// # Examples
            /// See [here](super::shl#shl).
            #[inline]
            fn shl(self, bits: $t) -> RationalVector {
                shl_ref(self, bits)
            }
        }

        impl ShlAssign<$t> for RationalVector {
            /// Left-shifts a [`RationalVector`] (multiplies it by a power of 2), in place. Every
            /// element is shifted, and the dimension is unchanged.
            ///
            /// $v \gets 2^kv$.
            ///
            /// # Worst-case complexity
            /// $T(n, m, k) = O(n + km)$
            ///
            /// $M(n, m, k) = O(n + km)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is the total number of bits of the
            /// elements, $m$ is `bits`, and $k$ is `self.dimension()`.
            ///
            /// # Examples
            /// See [here](super::shl#shl_assign).
            #[inline]
            fn shl_assign(&mut self, bits: $t) {
                shl_assign(self, bits);
            }
        }
    };
}
apply_to_unsigneds!(impl_rational_vector_shl_unsigned);

macro_rules! impl_rational_vector_shl_signed {
    ($t:ident) => {
        impl Shl<$t> for RationalVector {
            type Output = RationalVector;

            /// Left-shifts a [`RationalVector`] (multiplies it by a power of 2), taking it by
            /// value. Every element is shifted, and the dimension is unchanged.
            ///
            /// $f(v, k) = 2^kv$.
            ///
            /// A negative `bits` shifts right, dividing every element by $2^{-k}$; each element
            /// stays in lowest terms.
            ///
            /// # Worst-case complexity
            /// $T(n, m, k) = O(n + km)$
            ///
            /// $M(n, m, k) = O(n + km)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is the total number of bits of the
            /// elements, $m$ is `bits.unsigned_abs()`, and $k$ is `self.dimension()`.
            ///
            /// # Examples
            /// See [here](super::shl#shl).
            #[inline]
            fn shl(mut self, bits: $t) -> RationalVector {
                self <<= bits;
                self
            }
        }

        impl Shl<$t> for &RationalVector {
            type Output = RationalVector;

            /// Left-shifts a [`RationalVector`] (multiplies it by a power of 2), taking it by
            /// reference. Every element is shifted, and the dimension is unchanged.
            ///
            /// $f(v, k) = 2^kv$.
            ///
            /// A negative `bits` shifts right, dividing every element by $2^{-k}$; each element
            /// stays in lowest terms.
            ///
            /// # Worst-case complexity
            /// $T(n, m, k) = O(n + km)$
            ///
            /// $M(n, m, k) = O(n + km)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is the total number of bits of the
            /// elements, $m$ is `bits.unsigned_abs()`, and $k$ is `self.dimension()`.
            ///
            /// # Examples
            /// See [here](super::shl#shl).
            #[inline]
            fn shl(self, bits: $t) -> RationalVector {
                shl_ref(self, bits)
            }
        }

        impl ShlAssign<$t> for RationalVector {
            /// Left-shifts a [`RationalVector`] (multiplies it by a power of 2), in place. Every
            /// element is shifted, and the dimension is unchanged.
            ///
            /// $v \gets 2^kv$.
            ///
            /// A negative `bits` shifts right, dividing every element by $2^{-k}$; each element
            /// stays in lowest terms.
            ///
            /// # Worst-case complexity
            /// $T(n, m, k) = O(n + km)$
            ///
            /// $M(n, m, k) = O(n + km)$
            ///
            /// where $T$ is time, $M$ is additional memory, $n$ is the total number of bits of the
            /// elements, $m$ is `bits.unsigned_abs()`, and $k$ is `self.dimension()`.
            ///
            /// # Examples
            /// See [here](super::shl#shl_assign).
            #[inline]
            fn shl_assign(&mut self, bits: $t) {
                shl_assign(self, bits);
            }
        }
    };
}
apply_to_signeds!(impl_rational_vector_shl_signed);
