// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::UnsignedAbs;
use malachite_base::oracle_row;
use malachite_nz::integer::Integer;
use malachite_nz::natural::factorization::ecpp::fixed::real_shr_round;
use malachite_nz::natural::factorization::ecpp::fixed_pi::fixed_pi;
use malachite_nz::test_util::generators::ecpp_fixed_pi_gen;

#[test]
fn test_fixed_pi() {
    let test = |p: u64, out| {
        let x = fixed_pi(p);
        oracle_row!("flint", "ecpp_fixed_pi", "ecpp_fixed_pi({p}) = {x}");
        assert_eq!(x.to_string(), out);
    };
    // - b - a == 1
    // - a == 0
    // - a != 0
    // - a odd
    // - a even
    // - b - a > 1
    test(0, "3");
    test(1, "6");
    test(2, "13");
    test(3, "25");
    test(4, "50");
    test(5, "101");
    test(6, "201");
    test(7, "402");
    test(8, "804");
    test(9, "1608");
    test(10, "3217");
    test(11, "6434");
    test(87, "486137916625451338340863173");
    test(84, "60767239578181417292607897");
    test(
        184,
        "77031627725494291259359895954016675357279104942148788018",
    );
    test(
        367,
        "94440500795968939071314774352369067715028668755889697973513871403588341844431014018430413\
        6890780275620935342709",
    );
    test(
        665,
        "48094674436108599540823976308383688383113326360825208404783709103424014404807863790658987\
        682836018388196644938217711339964263064025030112206856488191825684449714742675896445953747\
        8780079616822175857382",
    );
    test(
        644,
        "22933327882818507929241169122878879729801810436642269327537397910797126009372646231965535\
        966318139261339495152577262563688403636944308334449222797485268442368371363962124083496927\
        2031822021876419",
    );
}

#[test]
fn fixed_pi_properties() {
    ecpp_fixed_pi_gen().test_properties(|p| {
        let x = fixed_pi(p);
        assert!(x >= Integer::from(3u32) << p);
        assert!(x < Integer::from(4u32) << p);
        // more precision, rounded, agrees to within one unit
        let y = real_shr_round(&fixed_pi(p + 20), 20);
        assert!((&x - y).unsigned_abs() <= 1u32);
    });
}
