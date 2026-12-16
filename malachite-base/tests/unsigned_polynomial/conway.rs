// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::factorization::traits::IsPrime;
use malachite_base::unsigned_polynomial::conway::conway_polynomial;

#[test]
fn test_conway_polynomial() {
    let test = |p, d, out: Option<&[u64]>| {
        assert_eq!(conway_polynomial(p, d).as_deref(), out);
    };
    test(2, 1, Some(&[1, 1]));
    test(2, 3, Some(&[1, 1, 0, 1]));
    test(3, 2, Some(&[2, 2, 1]));
    test(5, 2, Some(&[2, 4, 1]));
    test(7, 1, Some(&[4, 1]));
    // - not prime
    test(4, 1, None);
    test(1, 1, None);
    // - degree 0
    test(3, 0, None);
    // - beyond the table
    test(109987, 2, None);
    test(110017, 1, None);
}

// Every odd prime power p^d with d >= 2 below 2^32 has a Conway polynomial in the table, which the
// Hadamard matrices rely on.
#[test]
fn conway_polynomial_covers_odd_prime_powers_below_2_pow_32() {
    for p in (3u64..65536).step_by(2) {
        if !p.is_prime() {
            continue;
        }
        let mut q = p * p;
        let mut d = 2;
        while q < 1 << 32 {
            let c = conway_polynomial(p, d)
                .unwrap_or_else(|| panic!("no Conway polynomial for {p}^{d}"));
            assert_eq!(c.len(), usize::try_from(d).unwrap() + 1);
            assert_eq!(*c.last().unwrap(), 1);
            assert!(c.iter().all(|&x| x < p));
            q *= p;
            d += 1;
        }
    }
}
