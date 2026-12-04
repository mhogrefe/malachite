// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::num::basic::unsigneds::PrimitiveUnsigned;

// The smallest prime greater than n, found by testing n + 1, n + 2, ... in turn; None if there is
// none in the type.
pub fn checked_next_prime_naive<T: PrimitiveUnsigned>(n: T) -> Option<T> {
    let mut x = n.checked_add(T::ONE)?;
    loop {
        if x.is_prime() {
            return Some(x);
        }
        x = x.checked_add(T::ONE)?;
    }
}
