// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use itertools::Itertools;
use malachite_base::num::factorization::traits::RamanujanTau;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::special::traits::RamanujanTauSeries;
use malachite_base::test_util::generators::unsigned_gen_var_5;
use malachite_nz::integer_polynomial::IntegerPolynomial;
use malachite_nz::natural::Natural;

#[test]
fn test_ramanujan_tau_series() {
    let test = |len: u64, out: &str| {
        let p = IntegerPolynomial::ramanujan_tau_series(len);
        assert!(p.is_valid());
        assert_eq!(
            format!("[{}]", (0..len).map(|i| p.coefficient(i)).join(", ")),
            out
        );
    };
    // - in IntegerPolynomial::ramanujan_tau_series
    // - len <= 1 in IntegerPolynomial::ramanujan_tau_series
    test(0, "[]");
    test(1, "[0]");
    test(2, "[0, 1]");
    test(3, "[0, 1, -24]");
    test(
        10,
        "[0, 1, -24, 252, -1472, 4830, -6048, -16744, 84480, -113643]",
    );
    test(
        30,
        "[0, 1, -24, 252, -1472, 4830, -6048, -16744, 84480, -113643, -115920, 534612, -370944, -5\
        77738, 401856, 1217160, 987136, -6905934, 2727432, 10661420, -7109760, -4219488, -12830688\
        , 18643272, 21288960, -25499225, 13865712, -73279080, 24647168, 128406630]",
    );
}

#[test]
fn ramanujan_tau_series_properties() {
    unsigned_gen_var_5::<u64>().test_properties(|len| {
        let len = len % 2000;
        let p = IntegerPolynomial::ramanujan_tau_series(len);
        assert!(p.is_valid());
        assert!(p.len() <= len);
        if len <= 200 {
            for m in 0..len {
                assert_eq!(*p.coefficient(m), Natural::from(m).ramanujan_tau());
            }
        }
    });
}
