// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::oracle_row;
use malachite_nz::natural::factorization::ecpp::disc::EcppDisc;
use malachite_nz::natural::factorization::ecpp::disc_use_tower::disc_use_tower;
use malachite_nz::test_util::generators::ecpp_disc_cost_gen;

// A discriminant with the fields that the choice reads; the others are irrelevant to it.
const fn disc(d: i64, h: i64) -> EcppDisc {
    EcppDisc {
        d,
        h,
        g: 0,
        o: 0,
        q0: 0,
        nfac: 0,
        fac: [0; 8],
        cost: 0.0,
    }
}

#[test]
fn test_disc_use_tower() {
    let test = |d, h, veven: bool, out: Option<i64>| {
        let result = disc_use_tower(&disc(d, h), veven);
        oracle_row!(
            "flint",
            "ecpp_disc_use_tower",
            "ecpp_disc_use_tower({d}, {h}, {}) = {result:?}",
            u8::from(veven)
        );
        assert_eq!(result, out);
    };
    // - d.h < 2
    test(-3, 1, true, None);
    test(-3, 1, false, None);
    test(-4, 1, true, None);
    test(-4, 1, false, None);
    test(-7, 1, true, None);
    test(-7, 1, false, None);
    test(-8, 1, true, None);
    test(-8, 1, false, None);
    test(-11, 1, true, None);
    test(-11, 1, false, None);
    // - d.h >= 2 && d.h <= 48
    // - !(d.d.odd() && veven)
    test(-14691, 40, false, Some(-14691));
    test(-4628, 28, false, Some(-4628));
    // - d.h > 48 && !d.weber(veven)
    test(-18183, 72, false, None);
    test(-7455, 56, false, None);
    // - d.d.odd() && veven
    test(-11571, 32, true, Some(-46284));
    test(-8319, 80, false, None);
    test(-152, 6, false, Some(-152));
    test(-9455, 120, false, None);
    test(-5848, 16, false, Some(-5848));
    test(-12264, 40, true, Some(-12264));
    test(-1003, 4, false, Some(-1003));
    test(-3480, 16, false, Some(-3480));
    test(-11960, 40, true, Some(-11960));
    test(-6319, 52, true, Some(-25276));
    test(-91, 2, true, Some(-364));
    test(-15515, 32, true, Some(-62060));
    test(-3135, 40, true, Some(-12540));
    test(-3835, 12, true, Some(-15340));
    test(-15035, 32, true, Some(-60140));
    test(-259, 4, true, Some(-1036));
    test(-10807, 48, true, Some(-43228));
    test(-13079, 156, false, None);
    test(-2759, 54, false, None);
    test(-1131, 8, false, Some(-1131));
    test(-13528, 20, true, Some(-13528));
    test(-16, 2, false, Some(-16));
    test(-32, 50, true, None);
    // - d.h > 48 && d.weber(veven)
    test(-13079, 156, true, Some(-52316));
}

#[test]
fn disc_use_tower_properties() {
    ecpp_disc_cost_gen().test_properties(|(d, veven, _, _)| {
        let dt = disc_use_tower(&d, veven);
        // the tower is built on D, or, for odd D and even v, on 4D
        if let Some(dt) = dt {
            assert_eq!(dt, if d.d.odd() && veven { 4 * d.d } else { d.d });
        }
        // a class number of 1 needs no tower
        if d.h == 1 {
            assert!(dt.is_none());
        }
        // small class numbers always use it
        if (2..=48).contains(&d.h) {
            assert!(dt.is_some());
        }
    });
}
