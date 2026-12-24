// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::big_exponent_float::ComparableBigExponentFloatRef;
use crate::complex_big_exponent_float::{
    ComparableComplexBigExponentFloat, ComparableComplexBigExponentFloatRef,
};
use core::hash::{Hash, Hasher};

impl Hash for ComparableComplexBigExponentFloat {
    /// Computes a hash of a [`ComparableComplexBigExponentFloat`].
    ///
    /// The hash is compatible with [`ComparableComplexBigExponentFloat`] equality.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self`.
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_ref().hash(state);
    }
}

impl Hash for ComparableComplexBigExponentFloatRef<'_> {
    /// Computes a hash of a [`ComparableComplexBigExponentFloatRef`].
    ///
    /// The hash is compatible with [`ComparableComplexBigExponentFloatRef`] equality.
    ///
    /// # Worst-case complexity
    /// $T(n) = O(n)$
    ///
    /// $M(n) = O(1)$
    ///
    /// where $T$ is time, $M$ is additional memory, and $n$ is the maximum number of significant
    /// bits of the parts of `self`.
    #[inline]
    fn hash<H: Hasher>(&self, state: &mut H) {
        ComparableBigExponentFloatRef(&self.0.real).hash(state);
        ComparableBigExponentFloatRef(&self.0.imaginary).hash(state);
    }
}
