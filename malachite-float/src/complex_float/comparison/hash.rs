// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::{ComparableComplexFloat, ComparableComplexFloatRef, ComparableFloatRef};
use core::hash::{Hash, Hasher};

impl Hash for ComparableComplexFloat {
    /// Computes a hash of a [`ComparableComplexFloat`].
    ///
    /// The hash is compatible with [`ComparableComplexFloat`] equality.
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

impl Hash for ComparableComplexFloatRef<'_> {
    /// Computes a hash of a [`ComparableComplexFloatRef`].
    ///
    /// The hash is compatible with [`ComparableComplexFloatRef`] equality.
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
        ComparableFloatRef(&self.0.real).hash(state);
        ComparableFloatRef(&self.0.imaginary).hash(state);
    }
}
