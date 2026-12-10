// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::factorization::factor::FlintRandomState;
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::factor_ecm::natural_factor_ecm;
use malachite_nz::test_util::generators::natural_gen_var_2;

#[test]
fn test_natural_factor_ecm() {
    // each call uses a newly initialized state
    let test = |n: &str, curves: u64, b1: u64, b2: u64, out: Option<(&str, u8)>| {
        let n = Natural::from_str(n).unwrap();
        let result = natural_factor_ecm(&mut FlintRandomState::new(), &n, curves, b1, b2);
        assert_eq!(
            result.as_ref().map(|(f, stage)| (f.to_string(), *stage)),
            out.map(|(f, stage)| (f.to_string(), stage))
        );
    };
    // - factor found in Ecm::select_curve
    test(
        "1856910058928070412348686333",
        4,
        200,
        20000,
        Some(("3", 0)),
    );
    test(
        "1856910058928070412348686333",
        20,
        2000,
        200000,
        Some(("3", 0)),
    );
    // - difference negative in Ecm::sub
    // - trivial gcd in Ecm::nontrivial_gcd
    // - invertible in Ecm::select_curve
    // - factor found in Ecm::stage_i
    // - found in stage I in natural_factor_ecm
    test(
        "3094850098213450687247810555",
        4,
        200,
        20000,
        Some(("5", 1)),
    );
    test(
        "3094850098213450687247810555",
        20,
        2000,
        200000,
        Some(("5", 1)),
    );
    test(
        "4332790137498830962146934777",
        4,
        200,
        20000,
        Some(("7", 1)),
    );
    test(
        "4332790137498830962146934777",
        20,
        2000,
        200000,
        Some(("7", 1)),
    );
    test(
        "9284550294640352061743431665",
        4,
        200,
        20000,
        Some(("15", 1)),
    );
    test(
        "9284550294640352061743431665",
        20,
        2000,
        200000,
        Some(("15", 1)),
    );
    test(
        "12998370412496492886440804331",
        4,
        200,
        20000,
        Some(("21", 1)),
    );
    test(
        "12998370412496492886440804331",
        20,
        2000,
        200000,
        Some(("21", 1)),
    );
    test(
        "9293834844934992413805175096665",
        4,
        200,
        20000,
        Some(("1365", 1)),
    );
    test(
        "9293834844934992413805175096665",
        20,
        2000,
        200000,
        Some(("1365", 1)),
    );
    test(
        "5570730176784211237046058999",
        4,
        200,
        20000,
        Some(("9", 0)),
    );
    test(
        "5570730176784211237046058999",
        20,
        2000,
        200000,
        Some(("9", 0)),
    );
    test(
        "15474250491067253436239052775",
        4,
        200,
        20000,
        Some(("25", 1)),
    );
    test(
        "15474250491067253436239052775",
        20,
        2000,
        200000,
        Some(("25", 1)),
    );
    // - bit of k is 1 in Ecm::ladder
    // - prime table entry in Ecm::stage_ii
    // - found in stage II in natural_factor_ecm
    test("18446744073709551617", 4, 200, 20000, Some(("274177", 2)));
    test(
        "18446744073709551617",
        20,
        2000,
        200000,
        Some(("274177", 1)),
    );
    test("55340232221128654851", 4, 200, 20000, Some(("3", 1)));
    test("55340232221128654851", 20, 2000, 200000, Some(("3", 1)));
    // - n fits in a word in natural_factor_ecm
    test("18446182223267758051", 4, 200, 20000, Some(("97510331", 2)));
    test(
        "18446182223267758051",
        20,
        2000,
        200000,
        Some(("97510331", 2)),
    );
    test(
        "340282366920938463463374607431768211297",
        4,
        200,
        20000,
        None,
    );
    test(
        "340282366920938463463374607431768211297",
        20,
        2000,
        200000,
        None,
    );
    // - product reduced by n in Ecm::mul
    test("618970023975480274948393073146934777", 4, 200, 20000, None);
    test(
        "618970023975480274948393073146934777",
        20,
        2000,
        200000,
        Some(("1000000007", 2)),
    );
    test(
        "170141183460469231731687303715884105727",
        4,
        200,
        20000,
        None,
    );
    test(
        "170141183460469231731687303715884105727",
        20,
        2000,
        200000,
        None,
    );
    test(
        "550683504104124875720086500732987679",
        4,
        200,
        20000,
        Some(("616243", 1)),
    );
    test(
        "550683504104124875720086500732987679",
        20,
        2000,
        200000,
        Some(("616243", 1)),
    );
    test(
        "665185741539212116631239279297107829",
        4,
        200,
        20000,
        Some(("951859", 2)),
    );
    test(
        "1028307495787898828514564457117650791",
        4,
        200,
        20000,
        Some(("819029", 2)),
    );
    test(
        "7338989078690964874299851679836700417011080481",
        4,
        200,
        20000,
        None,
    );
    test(
        "843554841024881035715351217112611894617673560769656537",
        4,
        200,
        20000,
        None,
    );
    test("1856910058928070412348686333", 1, 1, 100, Some(("3", 0)));
    test("1856910058928070412348686333", 2, 2, 10000, Some(("3", 0)));
    test("1856910058928070412348686333", 3, 5, 100, Some(("3", 0)));
    // - k == 0 in Ecm::ladder
    // - z1 == 0 in Ecm::add_points
    // - z0 == 0 in Ecm::add_points
    test("618970023975480274948393073146934777", 1, 1, 100, None);
    // - g == 0 in Ecm::stage_ii
    test("618970023975480274948393073146934777", 2, 2, 10000, None);
    // - k == 1 in Ecm::ladder
    test("618970023975480274948393073146934777", 3, 5, 100, None);
    test("170141183460469231731687303715884105727", 1, 1, 100, None);
    test("170141183460469231731687303715884105727", 2, 2, 10000, None);
    test("170141183460469231731687303715884105727", 3, 5, 100, None);
    test("9284550294640352061743431665", 1, 1, 100, Some(("15", 2)));
    test("9284550294640352061743431665", 2, 2, 10000, Some(("15", 1)));
    test("9284550294640352061743431665", 3, 5, 100, Some(("15", 1)));
    // - z2 == 0 in Ecm::add_points
    // - z0 == 0 in Ecm::double
    test("36472996377170786403", 1, 1, 100, None);
    test("36472996377170786403", 2, 2, 10000, Some(("59049", 1)));
    // - z == 0 in Ecm::stage_i
    test("36472996377170786403", 3, 5, 100, Some(("531441", 1)));
    test("36472996377170786403", 4, 200, 20000, Some(("531441", 1)));
}

#[test]
#[should_panic]
fn natural_factor_ecm_fail() {
    natural_factor_ecm(
        &mut FlintRandomState::new(),
        &Natural::from_str("618970019642690137449562112").unwrap(),
        4,
        100,
        10000,
    );
}

#[test]
fn natural_factor_ecm_properties() {
    natural_gen_var_2().test_properties(|n| {
        if n.even() || n < 9u32 {
            return;
        }
        let result = natural_factor_ecm(&mut FlintRandomState::new(), &n, 4, 100, 10000);
        if let Some((f, stage)) = &result {
            assert!(*f > 1u32);
            assert!(*f < n);
            assert!((&n).divisible_by(f));
            assert!(*stage <= 2);
        }
        assert_eq!(
            natural_factor_ecm(&mut FlintRandomState::new(), &n, 4, 100, 10000),
            result
        );
    });
}
