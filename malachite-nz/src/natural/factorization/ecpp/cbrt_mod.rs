// Copyright © 2026 Mikhail Hogrefe
//
// Uses code adopted from the FLINT Library.
//
//      Copyright © 2026 Fredrik Johansson
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use crate::natural::Natural;
use crate::natural::factorization::ecpp::rng::EcppRng;
use crate::natural::factorization::ecpp::root_mod_p::root_mod_p;

// w with w^3 = z, for a cube z modulo n = 1 mod 3 (Adleman-Manders-Miller for r = 3); or None on
// failure.
//
// Requires z < n. For prime n a cube root is found for every cube (unless all 100 draws of G fail),
// and every returned value is one; n need not be prime, but then the result may be None for a cube,
// and the case z^t = 1 returns z^e unchecked, which may not be a cube root, as in FLINT. With n - 1
// = 3^s t, t coprime to 3, the time is O(log n M(log n)) for the powers, an expected O(1) random
// draws of G (each succeeds with probability 2/3 for prime n), and O(s^2 M(log n)) for the discrete
// logarithm.
//
// This is equivalent to `_cbrtmod` from `ecpp/roots.c`, FLINT 3.7.0-dev.
#[inline]
pub fn cbrt_mod(z: &Natural, n: &Natural, rng: &mut EcppRng) -> Option<Natural> {
    root_mod_p(z, 3, n, rng)
}
