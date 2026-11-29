// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{Conjugate, UnsignedAbs};
use malachite_base::oracle_row;
use malachite_nz::integer::Integer;
use malachite_nz::natural::factorization::ecpp::eta::reduce_form;
use malachite_nz::natural::factorization::ecpp::fixed::{complex_set_prec, real_round_to_integer};
use malachite_nz::natural::factorization::ecpp::j_invariant::j_invariant;
use malachite_nz::test_util::generators::ecpp_cm_point_gen;
use malachite_nz::test_util::natural::factorization::ecpp::complex_ulp_distance;
use std::str::FromStr;

#[test]
fn test_j_invariant() {
    let test = |a: i64, b: i64, d: i64, p: u64, out_r: &str, out_i: &str| {
        let z = j_invariant(a, b, d, p);
        oracle_row!(
            "flint",
            "ecpp_j",
            "ecpp_j({a}, {b}, {d}, {p}) = ({}, {})",
            z.real,
            z.imaginary
        );
        assert_eq!(z.real.to_string(), out_r);
        assert_eq!(z.imaginary.to_string(), out_i);
    };
    // - the form is reduced
    // - g == 1 in reduce_form
    // - k does not divide x in signed_power_sum
    test(1, 0, -4, 1, "3456", "0");
    test(1, 0, -4, 16, "113246208", "0");
    test(1, 0, -4, 64, "31875973759370105192448", "0");
    test(
        1,
        0,
        -4,
        200,
        "2776788940479535196136510495565528977158366773256666019400777728",
        "0",
    );
    test(1, 0, -8, 1, "16000", "0");
    test(1, 0, -8, 16, "524288000", "0");
    test(1, 0, -8, 64, "147573952589676412928000", "0");
    test(
        1,
        0,
        -8,
        200,
        "12855504354071922204335696738729300820177623950262342682411008000",
        "0",
    );
    test(1, 1, -3, 1, "0", "0");
    test(1, 1, -3, 16, "0", "0");
    test(1, 1, -3, 64, "0", "0");
    test(1, 1, -3, 200, "0", "0");
    // - k != 0 in reduce_form
    // - g != 1 in reduce_form
    test(1, -1, -3, 1, "0", "0");
    test(1, -1, -3, 16, "0", "0");
    test(1, -1, -3, 64, "0", "0");
    test(1, -1, -3, 200, "0", "0");
    // - a > c || (a == c && b < 0) in reduce_form
    test(
        114,
        157,
        -15479,
        118,
        "725504061667130418732063896002903184371",
        "-1897404483235046687275818891745062078442",
    );
    test(
        243,
        52,
        -1470848,
        156,
        "460916730833864839646969081932138301826062476379786901",
        "366818917935189397542349152681018614929354471192491075",
    );
    test(
        236,
        177,
        -2508031,
        136,
        "-88145972830492283407614696768266348757303472317018",
        "88146037642016066765088535615092487140492455568529",
    );
    test(
        39,
        -421,
        -33515,
        56,
        "-146172701265915222502447",
        "-109881938376172280181111",
    );
    test(
        8,
        155,
        -44327,
        82,
        "-1493608914982066567360171360150700099067269288788115810358593",
        "-3605890899431068184733583706928457944511709608598350471349716",
    );
    test(
        61,
        910,
        -110812,
        102,
        "-136789570263911579406255748785739826343",
        "36025144822293336711725322344266501631",
    );
    test(
        2576,
        10393,
        -399643023,
        468,
        "29358302281600357252319458714571583591175894040909515577608562175132323165656153703944309\
        410385858328249329223520059679289488116949198381698468607738117",
        "31991540364666799455193342788758522366148306397391981477040323563154795616414445218614586\
        31393103003040029515167868905729674896997364292132795815200141",
    );
    test(
        1576,
        3721,
        -374915535,
        261,
        "90721662774939362694820247996539345750196723690728758886036008691096632617152540304553885\
        395845",
        "19444078367487662157673341057637208246292613490413759184911258321932205616483353754327128\
        1791137",
    );
}

#[test]
fn test_j_invariant_class_number_1() {
    // the discriminants of class number 1, where j is an integer; values from FLINT
    let test = |d: i64, b: i64, out: &str| {
        let p = 64;
        let z = j_invariant(1, b, d, p);
        assert_eq!(
            real_round_to_integer(&z.real, p, 32).unwrap(),
            Integer::from_str(out).unwrap()
        );
        assert_eq!(real_round_to_integer(&z.imaginary, p, 32).unwrap(), 0u32);
    };
    test(-3, 1, "0");
    test(-4, 0, "1728");
    test(-7, 1, "-3375");
    test(-8, 0, "8000");
    test(-11, 1, "-32768");
    test(-12, 0, "54000");
    test(-16, 0, "287496");
    test(-19, 1, "-884736");
    test(-27, 1, "-12288000");
    test(-28, 0, "16581375");
    test(-43, 1, "-884736000");
    test(-67, 1, "-147197952000");
    test(-163, 1, "-262537412640768000");
}

#[test]
fn j_invariant_properties() {
    ecpp_cm_point_gen().test_properties(|(a, b, d, p)| {
        let z = j_invariant(a, b, d, p);
        // more precision, rounded, agrees to within one unit
        let z_more = complex_set_prec(&j_invariant(a, b, d, p + 20), p + 20, p);
        assert!(complex_ulp_distance(&z, &z_more) <= 1u32);
        // j at -conj(tau), the root of (a, -b, c), is conj(j(tau))
        assert!(complex_ulp_distance(&j_invariant(a, -b, d, p), &(&z).conjugate()) <= 2u32);
        // j is real on the boundary of the fundamental domain and on the imaginary axis
        let c = (b * b - d) / (4 * a);
        let (ar, br, cr, _) = reduce_form(a, b, c);
        if br == 0 || br == ar || ar == cr {
            assert!(z.imaginary.unsigned_abs() <= 1u32);
        }
    });
}
