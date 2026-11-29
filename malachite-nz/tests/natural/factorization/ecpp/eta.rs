// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{Conjugate, UnsignedAbs};
use malachite_base::num::basic::traits::Zero;
use malachite_base::oracle_row;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::natural::factorization::ecpp::eta::{eta, eta_sum, eta_sums_q_and_q_squared};
use malachite_nz::natural::factorization::ecpp::fixed::{
    complex_mul, complex_one, complex_set_prec, complex_sqrt, complex_square, real_sqrt,
};
use malachite_nz::natural::factorization::ecpp::fixed_exp::exp_pi_i_rational;
use malachite_nz::natural::factorization::ecpp::fixed_pi::PiCache;
use malachite_nz::test_util::generators::ecpp_cm_point_gen;
use malachite_nz::test_util::natural::factorization::ecpp::complex_ulp_distance;
use std::str::FromStr;

#[test]
fn test_eta() {
    let test = |a: i64, b: i64, d: i64, p: u64, out_r: &str, out_i: &str| {
        let z = eta(a, b, d, p);
        oracle_row!(
            "flint",
            "ecpp_eta",
            "ecpp_eta({a}, {b}, {d}, {p}) = ({}, {})",
            z.real,
            z.imaginary
        );
        assert_eq!(z.real.to_string(), out_r);
        assert_eq!(z.imaginary.to_string(), out_i);
    };
    // - the form is reduced
    // - g == 1 in reduce_form
    // - c == 0 in epsilon_arg
    // - n odd in eta_sum
    // - g[2] == 0
    // - a Horner step in signed_power_sum
    // - a sign -1
    // - a sign 0
    // - a sign 1
    // - an even power in power_table
    // - n (3n + 1) / 2 <= max_e
    // - n (3n + 1) / 2 > max_e
    // - p > b + 2 in max_exponent
    test(1, 0, -4, 1, "2", "0");
    // - n even in eta_sum
    test(1, 0, -4, 16, "50346", "0");
    // - an odd power in power_table
    // - x > top in signed_power_sum
    test(1, 0, -4, 64, "14171257756566203138", "0");
    test(
        1,
        0,
        -4,
        200,
        "1234490657702670331657369292908098523602087363769348127955636",
        "0",
    );
    test(1, 0, -8, 1, "1", "0");
    test(1, 0, -8, 16, "45251", "0");
    test(1, 0, -8, 64, "12736976061993908590", "0");
    test(
        1,
        0,
        -8,
        200,
        "1109547100618398990429764400094271758923777488188094774815694",
        "0",
    );
    test(1, 1, -3, 1, "2", "0");
    test(1, 1, -3, 16, "52018", "-6848");
    test(1, 1, -3, 64, "14641740354163559567", "-1927621686651794535");
    test(
        1,
        1,
        -3,
        200,
        "1275475472270488541320105456681764299869378936596636882207476",
        "-167919531535873079491001454083618018970908674710551871860682",
    );
    // - k != 0 in reduce_form
    // - g != 1 in reduce_form
    test(1, -1, -3, 1, "2", "0");
    test(1, -1, -3, 16, "52018", "6848");
    test(1, -1, -3, 64, "14641740354163559567", "1927621686651794535");
    test(
        1,
        -1,
        -3,
        200,
        "1275475472270488541320105456681764299869378936596636882207476",
        "167919531535873079491001454083618018970908674710551871860682",
    );
    // - Re(c tau + d) >= 0
    // - a > c || (a == c && b < 0) in reduce_form
    // - b == 1 in kronecker_1
    // - c odd in epsilon_arg
    // - u == 1 in epsilon_arg
    // - g[2] != 0
    test(
        114,
        157,
        -15479,
        118,
        "285559324897500747904515117950281746",
        "-60627826354504852357168475000468102",
    );
    test(
        243,
        52,
        -1470848,
        156,
        "47509661097448010600497738037698376543956871745",
        "-1331158423353616063367989051427870867803242237",
    );
    test(
        175,
        1186,
        -988804,
        215,
        "15808575758193783806350592955137443168980278536663669755283292093",
        "-19402975113342608173612864869781848907467940181893823071969762232",
    );
    test(
        236,
        177,
        -2508031,
        136,
        "36016224116585210733706971639117262082358",
        "-3547288438899062746008941227180513431802",
    );
    test(
        39,
        -421,
        -33515,
        56,
        "6123406128203513",
        "38494344690083575",
    );
    test(
        8,
        155,
        -44327,
        82,
        "-126867607436268814613167",
        "-87806353488879261729571",
    );
    test(
        1053,
        -318,
        -159567372,
        546,
        "47870293880059604854106909188982240497145404064143480652850782995177941792313792861938362\
        948108474406313341479932565258505566774141818762341879437787516273405714711",
        "18933450977711801422382337626389000812169243298874664095127709951391457086638270800168354\
        92104191345411103481568769761801309581735087930653539125809398107504294738",
    );
    test(
        2576,
        10393,
        -399643023,
        468,
        "23836986138205735771297559761908489951337372184638732770706363991299464876998052241094570\
        3378689675999455616158464984574609264377363910907674",
        "-1390640606296532700854570859741803949743286457897608049889195842166214271517559603194577\
        75121632208104810237299406694227161458835996179464843",
    );
    // - Re(c tau + d) < 0
    test(2, 1, -7, 64, "15500191901073247286", "-772297643312204049");
    // - a == c && b < 0 in reduce_form
    test(2, -1, -15, 64, "14287898982294941990", "903769961714118823");
    // - (g[2], g[3]) < (0, 0) in reduce_form
    test(
        5,
        5,
        -15,
        64,
        "17847978454268741373",
        "-2349730940390508648",
    );
    // - c even in epsilon_arg
    test(7, 7, -7, 64, "21045587785735600199", "-2770704195186883747");
    // - b != 1 in kronecker_1
    // - u == -1 in epsilon_arg
    test(
        11,
        -9,
        -7,
        64,
        "23709903927067505973",
        "1639934400259509525",
    );
}

#[test]
fn test_eta_sum() {
    // P(0) = 1
    // - *q == 0 in eta_sum
    // - *q == 0 in eta_sums_q_and_q_squared
    let one = complex_one(10);
    assert_eq!(eta_sum(&GaussianInteger::ZERO, 10), one);
    assert_eq!(
        eta_sums_q_and_q_squared(&GaussianInteger::ZERO, 10),
        (one.clone(), one)
    );
    // P(1/2) = prod_{n >= 1} (1 - 2^-n) = 0.2887880950866..., which needs exponents up to about p
    // (P(1/2) 2^p, from exact rational arithmetic, is 302816.27 at p = 20 and 317525868511.0005 at
    // p = 40)
    let test = |p: u64, out: &str| {
        // 1/2 at precision p
        let q = complex_one(p - 1);
        let s = eta_sum(&q, p);
        assert_eq!(s.imaginary, 0u32);
        assert!((s.real - Integer::from_str(out).unwrap()).unsigned_abs() <= 2u32);
        let (s1, s2) = eta_sums_q_and_q_squared(&q, p);
        assert!((s1.real - Integer::from_str(out).unwrap()).unsigned_abs() <= 2u32);
        assert_eq!(s2, eta_sum(&complex_square(&q, p), p));
    };
    // - p <= b + 2 in max_exponent (|q| large)
    test(20, "302816");
    test(40, "317525868511");
}

#[test]
fn eta_properties() {
    ecpp_cm_point_gen().test_properties(|(a, b, d, p)| {
        let z = eta(a, b, d, p);
        // more precision, rounded, agrees to within one unit
        let z_more = complex_set_prec(&eta(a, b, d, p + 20), p + 20, p);
        assert!(complex_ulp_distance(&z, &z_more) <= 1u32);
        // eta at -conj(tau), the root of (a, -b, c), is conj(eta(tau))
        assert!(complex_ulp_distance(&eta(a, -b, d, p), &(&z).conjugate()) <= 2u32);
        // eta(tau + 1) = exp(pi i / 12) eta(tau); tau + 1 is the root of (a, b - 2a, ...)
        let w = p + 20;
        let shifted = complex_mul(
            &eta(a, b, d, w),
            &exp_pi_i_rational(1, 12, w, &mut PiCache::default()),
            w,
        );
        assert!(
            complex_ulp_distance(&eta(a, b - 2 * a, d, p), &complex_set_prec(&shifted, w, p))
                <= 2u32
        );
        // eta(-1 / tau) = sqrt(-i tau) eta(tau); -1 / tau is the root of (c, -b, a), and -i tau =
        // (sqrt(|d|) + b i) / (2a)
        let c = (b * b - d) / (4 * a);
        let w = p + 64;
        let minus_i_tau = GaussianInteger {
            real: real_sqrt(&(Integer::from(d.unsigned_abs()) << w), w) / Integer::from(2 * a),
            imaginary: (Integer::from(b) << w) / Integer::from(2 * a),
        };
        let rhs = complex_mul(&complex_sqrt(&minus_i_tau, w), &eta(a, b, d, w), w);
        assert!(complex_ulp_distance(&eta(c, -b, d, p), &complex_set_prec(&rhs, w, p)) <= 2u32);
    });
}
