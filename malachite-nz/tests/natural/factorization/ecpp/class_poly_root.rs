// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::oracle_row;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::class_poly_root::class_poly_root;
use malachite_nz::natural::factorization::ecpp::hilbert_class_poly::hilbert_class_poly;
use malachite_nz::natural::factorization::ecpp::kummer_descent::eval_integer_poly_mod;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_class_poly_root_gen;
use malachite_nz::test_util::natural::factorization::ecpp::candidate_from_string;
use std::str::FromStr;

#[test]
fn test_class_poly_root() {
    // values from the demo, checked against FLINT by the oracle
    let test = |c: &str, n: &str, seed: u64, out: &str| {
        let c = candidate_from_string(c);
        let n = Natural::from_str(n).unwrap();
        let result = class_poly_root(&c, &n, &mut EcppRng::new(seed));
        oracle_row!(
            "flint",
            "ecpp_class_poly_root",
            "ecpp_class_poly_root({}, {n}, {seed}) = {result:?}",
            malachite_nz::test_util::natural::factorization::ecpp::candidate_string(&c)
        );
        assert_eq!(format!("{result:?}"), out);
    };
    // - the genus factor
    test(
        "-18231, 116, 29, false, -72924, [-3, -59, -103], [15783, 35104, 4083], 80320, 1",
        "80149",
        143133365597245283,
        "Some(47651)",
    );
    // - the genus factor, for h > 4 o + 8
    test(
        "-5460, 16, 1, false, -5460, [-3, 5, -7, 13, -4], [5825039816944677890, \
        7717582336541966486, 2719477038978951953, 2331283836534396077, 7182400275510249706], \
        18446744090889426264, 768614337120392761",
        "18446744082299491669",
        0,
        "Some(419745327141216773)",
    );
    // - h = 1
    test(
        "-8, 1, 1, false, -8, [-8], [18446744421601904240], 18446744434486806252, \
        170803189208211169",
        "18446744425896871577",
        0,
        "Some(8000)",
    );
    // - H_D
    test(
        "-83, 3, 3, false, -83, [-83], \
        [29051315543847065165694432965883595686230574748118972648786248110441752329584762243356822\
        27699427616056303510045137154074227883305942765593064884550289457144312965], \
        594799818020342675004912656771834589633299873252135089699976756523557981072854353379060724\
        5498500245499415903944446087411825006990781583393882675024903945553328009, \
        944126695270385198420496280590213634338571227384341412222185327815171398528340243458826546\
        90452384849197077840388033133521031856996533069744169444839745167513143",
        "59479981802034267500491265677183458963329987325213508969997675652355798107285435386683108\
        77415235200603958959459461962075041555362255300311380736037837630296160167",
        17832630308543151928,
        "Some(389166592443559179948513270664762262651514013664664955448268998819738841360127008026\
        9598376838661058548957845207167550234316772478152042057111985907046087301067283)",
    );
    // - the class field tower on 4D (odd D, v even)
    test(
        "-2231, 58, 29, true, -8924, [-23, 97], [63141, 75407], 181980, 1",
        "182813",
        1210194579058406945,
        "Some(122154)",
    );
    // - the class field tower
    test(
        "-323, 4, 2, true, -323, [17, -19], [1827390, 7233014], 21683719, 62131",
        "21674407",
        10521072812685220756,
        "Some(14826178)",
    );
    // - the class field tower fails: H_D has no root modulo n
    // - poly_root fails
    test("-23, 3, 3, true, -23, [-23], [1], 7, 7", "29", 0, "None");
    test("-23, 3, 3, false, -23, [-23], [1], 7, 7", "29", 0, "None");
}

#[test]
fn class_poly_root_properties() {
    ecpp_class_poly_root_gen().test_properties_with_limit(60, |(c, n, seed)| {
        // H_D splits completely modulo n, so a root is found
        let j = class_poly_root(&c, &n, &mut EcppRng::new(seed)).unwrap();
        assert!(j < n);
        // a root of H_D, or of H_{4D} when the tower is built on 4D
        assert!(
            eval_integer_poly_mod(&hilbert_class_poly(c.d), &j, &n) == 0u32
                || c.use_tower
                    && eval_integer_poly_mod(&hilbert_class_poly(c.d_tower), &j, &n) == 0u32
        );
    });
}
