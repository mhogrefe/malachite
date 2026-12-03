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
use malachite_base::num::basic::traits::{One, Two};
use malachite_base::num::modular::traits::{
    ModMul, ModMulAssign, ModPow, ModSquare, ModSquareAssign,
};
use malachite_base::num::number_theory::traits::JacobiSymbol;

// The data shared by the square roots modulo an odd non-square n (Tonelli-Shanks): n - 1 = 2^e r
// with r odd, and g = z^r of order 2^e for a non-residue z, so that each root takes one
// exponentiation and no search for a non-residue.
#[derive(Clone, Debug)]
pub struct TonelliShanks {
    pub r: Natural,
    pub e: u64,
    pub g: Natural,
}

impl TonelliShanks {
    // The data for an odd n > 1 that is not a square. The non-residue z is the smallest one, found
    // by trying 2, 3, ... (a few trials on average for prime n), so the time is that of the
    // exponentiation, O(log n M(log n)), with M(b) the cost of multiplying b-bit numbers.
    //
    // Warning: for a square n there is no non-residue, and this does not terminate. The prover only
    // calls it on probable primes; any other use must rule out squares first.
    //
    // This is the corresponding part of `scan_init` from `ecpp/prove.c`, FLINT 3.7.0-dev.
    pub fn new(n: &Natural) -> Self {
        let mut r = n - Natural::ONE;
        let e = r.trailing_zeros().unwrap();
        r >>= e;
        let mut z = Natural::TWO;
        while (&z).jacobi_symbol(n) != -1 {
            z += Natural::ONE;
        }
        let g = z.mod_pow(&r, n);
        Self { r, e, g }
    }
}

// A square root modulo n of a nonzero a < n, with the shared data `ts` of n (from
// `TonelliShanks::new(n)`). For prime n the result is None exactly when a is not a square. For any
// n, a returned x satisfies x^2 = a mod n (the loop keeps x^2 = a b), so Some is never wrong; for
// composite n, None does not mean that a is not a square. The time is O((log n + e^2) M(log n)),
// with n - 1 = 2^e r, r odd.
//
// This is equivalent to `_sqrtmod_shared` from `ecpp/prove.c`, FLINT 3.7.0-dev.
pub fn sqrt_mod_shared(a: &Natural, ts: &TonelliShanks, n: &Natural) -> Option<Natural> {
    // x = a^{(r + 1) / 2}, b = a^r, from t = a^{(r - 1) / 2}: x = t a and b = t x (FLINT divides
    // x^2 by a instead)
    let t = a.mod_pow(&ts.r >> 1u32, n);
    let mut x = (&t).mod_mul(a, n);
    let mut b = t.mod_mul(&x, n);
    let mut g = ts.g.clone();
    let mut r = ts.e;
    while b != 1u32 {
        // the smallest m with b^(2^m) = 1
        let mut t = b.clone();
        let mut m = 0;
        while m < r && t != 1u32 {
            t.mod_square_assign(n);
            m += 1;
        }
        if m == r {
            return None;
        }
        // t = g^(2^(r - m - 1))
        let mut t = g;
        for _ in 0..r - m - 1 {
            t.mod_square_assign(n);
        }
        g = (&t).mod_square(n);
        x.mod_mul_assign(&t, n);
        b.mod_mul_assign(&g, n);
        r = m;
    }
    Some(x)
}
