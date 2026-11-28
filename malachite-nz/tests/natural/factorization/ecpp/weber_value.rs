// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::number_theory::traits::CoprimeWith;
use malachite_base::oracle_row;
use malachite_nz::natural::factorization::ecpp::eta::reduce_form;
use malachite_nz::natural::factorization::ecpp::fixed::complex_set_prec;
use malachite_nz::natural::factorization::ecpp::weber_value::{nsystem_entry, weber_value};
use malachite_nz::test_util::generators::ecpp_weber_value_gen;
use malachite_nz::test_util::natural::factorization::ecpp::complex_ulp_distance;

#[test]
fn test_weber_value() {
    let test = |a: i64, b: i64, d: i64, p: u64, out_r: &str, out_i: &str| {
        let z = weber_value(a, b, d, p);
        oracle_row!(
            "flint",
            "ecpp_weber_value",
            "ecpp_weber_value({a}, {b}, {d}, {p}) = ({}, {})",
            z.real,
            z.imaginary
        );
        assert_eq!(z.real.to_string(), out_r);
        assert_eq!(z.imaginary.to_string(), out_i);
    };
    // - (x, y) = (1, 0) gives Q(x, y) coprime to N
    // - m_8 odd
    // - m_8 == 1
    // - 3 does not divide D
    // - g not negated
    test(1, 0, -4, 1, "2", "0");
    test(1, 0, -4, 16, "65536", "0");
    test(1, 0, -4, 64, "18446744073709551616", "0");
    test(
        1,
        0,
        -4,
        200,
        "1606938044258990275541962092341162602522202993782792835301376",
        "0",
    );
    // - m_8 == 2 || m_8 == 6
    test(1, 0, -8, 1, "2", "0");
    test(1, 0, -8, 16, "65536", "0");
    test(1, 0, -8, 64, "18446744073709551616", "0");
    test(
        1,
        0,
        -8,
        200,
        "1606938044258990275541962092341162602522202993782792835301376",
        "0",
    );
    // - gcd(s, r) != 1
    // - (s, r) gives Q(s, r) coprime to N
    // - (s, r) gives Q(s, r) not coprime to N
    test(2, 0, -8, 1, "2", "0");
    test(2, 0, -8, 16, "65536", "0");
    test(2, 0, -8, 64, "18446744073709551616", "0");
    test(
        2,
        0,
        -8,
        200,
        "1606938044258990275541962092341162602522202993782792835301376",
        "0",
    );
    // - m_8 == 3
    // - 3 divides D
    test(1, 0, -12, 1, "4", "0");
    test(1, 0, -12, 16, "131072", "0");
    test(1, 0, -12, 64, "36893488147419103232", "0");
    test(
        1,
        0,
        -12,
        200,
        "3213876088517980551083924184682325205044405987565585670602752",
        "0",
    );
    test(
        175,
        1186,
        -988804,
        215,
        "32096912273245039915467038170042702976732879783364807101566335887",
        "71466440930890306541199894647081415823460875896462925332957097865",
    );
    // - m_8 == 7
    // - g negated
    test(
        61,
        910,
        -110812,
        102,
        "4583575606042397388785738572983",
        "-2292096161775918311605989728408",
    );
    // - a later (x, y) gives Q(x, y) coprime to N
    test(
        194,
        346,
        -2699492,
        93,
        "1015778585949301617672642512",
        "1137980707559797993469319976",
    );
    test(
        18,
        -374,
        -75044,
        165,
        "-71549663835300350956507712459986369843871839860",
        "-1228460285579719343184745445589669556371334071752",
    );
    // - m_8 == 5
    test(
        71,
        536,
        -29364,
        69,
        "593190484390606215774",
        "-108384929668927583377",
    );
    test(
        217,
        752,
        -709588,
        146,
        "47170830357791903924892206990170011936155032",
        "-114646301122690367076360992635849839202978981",
    );
    test(
        1167,
        -42,
        -46090068,
        484,
        "-1704102875155342945899590224107355480469913774137349914566827300303357626852876573736890\
        5163170716962970879725940521797439408144076168479137538724",
        "-6011635807511006677976900817048163712687908946779204855858208257829815671079172588212302\
        19394576311458600510373099083622404311671795901027914963549",
    );
    test(
        1473,
        10992,
        -214625172,
        322,
        "24047704828445315107244903634285456022092198656604183754870621207720229354051291090716263\
        53758889152",
        "-1080516417868118104455833832219599317891399905260669262175142000775893765194964702616521\
        893657805250",
    );
    // - gcd(x, y) != 1
    test(3, 4, -20, 64, "-11400714819323198486", "0");
}

#[test]
fn weber_value_properties() {
    ecpp_weber_value_gen().test_properties(|(a, b, d, p)| {
        let z = weber_value(a, b, d, p);
        // more precision, rounded, agrees to within one unit
        let z_more = complex_set_prec(&weber_value(a, b, d, p + 20), p + 20, p);
        assert!(complex_ulp_distance(&z, &z_more) <= 1u32);
    });
}

#[test]
fn test_nsystem_entry() {
    // a form whose values are all even has no N-system entry for N = 48, and is left alone
    let test = |a: i64, b: i64, d: i64| {
        let (mut a_out, mut b_out) = (a, b);
        nsystem_entry(&mut a_out, &mut b_out, 48, 0, d);
        assert_eq!((a_out, b_out), (a, b));
    };
    // - no Q(x, y) coprime to N
    test(2, 0, -16);
    test(6, 6, -108);
}

#[test]
fn nsystem_entry_properties() {
    ecpp_weber_value_gen().test_properties(|(a, b, d, _)| {
        let (mut a_out, mut b_out) = (a, b);
        nsystem_entry(&mut a_out, &mut b_out, 48, 0, d);
        // gcd(a', 48) = 1, b' = 0 mod 96, and the form is equivalent to (a, b, c)
        assert!(a_out > 0);
        assert!(a_out.unsigned_abs().coprime_with(48));
        assert_eq!(b_out.rem_euclid(96), 0);
        assert_eq!((b_out * b_out - d).rem_euclid(a_out << 2), 0);
        let c = (b * b - d) / (a << 2);
        let c_out = (b_out * b_out - d) / (a_out << 2);
        assert_eq!(reduce_form(a_out, b_out, c_out).0, reduce_form(a, b, c).0);
        assert_eq!(reduce_form(a_out, b_out, c_out).1, reduce_form(a, b, c).1);
    });
}
