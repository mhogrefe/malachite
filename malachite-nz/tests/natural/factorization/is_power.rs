// Copyright © 2026 William Youmans and Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{FloorRoot, Parity, Pow, Square};
use malachite_base::num::basic::traits::One;
use malachite_base::num::factorization::traits::{ExpressAsPower, IsPower};
use malachite_base::strings::ToDebugString;
use malachite_base::test_util::generators::unsigned_vec_gen_var_1;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::is_power::{limbs_is_power, limbs_power_exponent};
use malachite_nz::platform::Limb;
use malachite_nz::test_util::generators::{natural_gen, natural_unsigned_pair_gen_var_4};
use std::str::FromStr;

#[test]
fn test_is_power() {
    let test = |s, out| {
        let u = Natural::from_str(s).unwrap();

        assert_eq!(u.is_power(), out);
        assert_eq!(u.express_as_power().is_some(), out);
        assert_eq!(rug::Integer::from_str(s).unwrap().is_perfect_power(), out);
    };
    test("0", true);
    test("1", true);
    test("4", true);
    test("8", true);
    test("9", true);
    test("16", true);
    test("25", true);
    test("27", true);
    test("32", true);
    test("64", true);
    test("81", true);
    test("100", true);
    test("125", true);
    test("243", true);
    test("1024", true);
    test("1296", true);
    test(
        "10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000\
        000000000000",
        true,
    );
    test("999898004334901741252806480882137569", true);
    test("999949000866995087", true);
    test("999983", false);
    test("115230877647233745723406127208308085892801", true);
    test("113", false);

    test("2", false);
    test("3", false);
    test("5", false);
    test("6", false);
    test("7", false);
    test("10", false);
    test("12", false);
    test("15", false);

    test("1470862095575962348216", false);
    test("242811787435972937453260179", false);
    test("7176540100844819483539782848", false);
    test(
        "23195532513672842039279098010453211078197157913306231000360318871559723303353757940843652\
        0540453520",
        false,
    );
    test("4722366482869645213696", true);
    test("36353056192134643712", false);
}

#[test]
fn test_is_power_edge_cases() {
    // Test some specific edge cases

    // Powers of 2 that are perfect powers
    let power_of_2_power: Natural = Natural::ONE << 0x1000u32;
    assert!(power_of_2_power.is_power());

    let power_of_2_non_power = power_of_2_power + Natural::ONE;
    assert!(!power_of_2_non_power.is_power());

    // Large powers
    let big_base = Natural::from_str("987654321098765432109876543210").unwrap();
    let big_power = (&big_base).pow(3);
    assert!(big_power.is_power());

    let big_non_power = &big_power + Natural::ONE;
    assert!(!big_non_power.is_power());

    // A prime
    assert!(!Natural::from(1009u32).is_power());
}

#[test]
fn test_express_as_power() {
    let test = |n, out| {
        assert_eq!(
            Natural::from_str(n)
                .unwrap()
                .express_as_power()
                .to_debug_string(),
            out
        );
    };
    test("0", "Some((0, 2))");
    test("1", "Some((1, 2))");
    test("4", "Some((2, 2))");
    test("8", "Some((2, 3))");
    test("9", "Some((3, 2))");
    test("16", "Some((2, 4))");
    test("25", "Some((5, 2))");
    test("27", "Some((3, 3))");
    test("32", "Some((2, 5))");
    test("64", "Some((2, 6))");
    test("81", "Some((3, 4))");
    test("100", "Some((10, 2))");
    test("125", "Some((5, 3))");
    test("243", "Some((3, 5))");
    test("1024", "Some((2, 10))");
    test("1296", "Some((6, 4))");
    test(
        "10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000\
        000000000000",
        "Some((10, 100))",
    );
    test("999898004334901741252806480882137569", "Some((999983, 6))");
    test(
        "115230877647233745723406127208308085892801",
        "Some((113, 20))",
    );

    // - multi-limb values, whose largest exponent is found by repeating limbs_power_exponent on the
    //   root
    let test_power = |base: &str, exp: u64, out_base: &str, out_exp: u64| {
        let x = Natural::from_str(base).unwrap().pow(exp);
        assert_eq!(
            x.express_as_power(),
            Some((Natural::from_str(out_base).unwrap(), out_exp))
        );
    };
    test_power("2", 128, "2", 128);
    test_power("6", 30, "6", 30);
    test_power("36", 15, "6", 30);
    test_power("1000000007", 6, "1000000007", 6);
    test_power("1000000014000000049", 3, "1000000007", 6);
    test_power("3000000021", 6, "3000000021", 6);
    test_power("1000000007", 35, "1000000007", 35);
    test_power("1000000007", 2, "1000000007", 2);
    test_power("1000000007", 3, "1000000007", 3);
    test_power("4", 64, "2", 128);
    test_power("12", 20, "12", 20);
    test_power("144", 10, "12", 20);

    test("2", "None");
    test("3", "None");
    test("5", "None");
    test("6", "None");
    test("7", "None");
    test("10", "None");
    test("12", "None");
    test("15", "None");
}

#[test]
fn is_power_properties() {
    natural_gen().test_properties(|x| {
        let is_power = x.is_power();

        // Consistency: is_power() should match express_as_power()
        assert_eq!(
            is_power,
            x.express_as_power().is_some(),
            "is_power() and express_as_power() inconsistent for {x}",
        );
        assert_eq!(rug::Integer::from(&x).is_perfect_power(), is_power);

        // Any number raised to a power >= 2 should be a perfect power
        if x > 1u32 {
            let power_2 = (&x).square();
            assert!(power_2.is_power(), "{x}^2 should be a perfect power");

            let power_3 = (&x).pow(3);
            assert!(power_3.is_power(), "{x}^3 should be a perfect power");
        }
    });

    natural_unsigned_pair_gen_var_4::<u64>().test_properties(|(x, y)| {
        if y > 1 {
            let power = (&x).pow(y);
            assert!(power.is_power());
        }
    });
}

#[test]
fn express_as_power_properties() {
    natural_gen().test_properties(|x| {
        if let Some((p, e)) = x.express_as_power() {
            assert!(e > 1);
            assert_eq!((&p).pow(e), x);
            if x > 1u32 {
                assert!(p.express_as_power().is_none());
            }
        }
    });

    natural_unsigned_pair_gen_var_4::<u64>().test_properties(|(x, y)| {
        if y > 1 {
            let power = (&x).pow(y);
            let ope = power.express_as_power();
            assert!(ope.is_some());
            let (p, e) = ope.unwrap();
            assert_eq!((&p).pow(e), power);
            if x.express_as_power().is_none() {
                assert_eq!(x, p);
                assert_eq!(y, e);
            }
        }
    });
}

fn verify_limbs_power_exponent(xs: &[Limb], neg: bool, e: u64) {
    let x = Natural::from_limbs_asc(xs);
    let r = rug::Integer::from(&x);
    let is_power = if neg {
        (-r).is_perfect_power()
    } else {
        r.is_perfect_power()
    };
    assert_eq!(e != 0, is_power);
    if e != 0 {
        assert!(e > 1);
        if neg {
            assert!(e.odd());
        }
        assert_eq!((&x).floor_root(e).pow(e), x);
    }
}

#[test]
fn test_limbs_power_exponent() {
    let test = |s: &str, neg: bool, out: u64| {
        let xs = Natural::from_str(s).unwrap().into_limbs_asc();
        assert_eq!(limbs_power_exponent(&xs, neg), out);
        verify_limbs_power_exponent(&xs, neg, out);
    };
    // - twos == 1 in limbs_power_exponent
    test("2", false, 0);
    test("2", true, 0);
    // - power of 2 in limbs_power_exponent
    test("8", false, 3);
    test("8", true, 3);
    test("1024", false, 10);
    test("1024", true, 5);
    test("18446744073709551616", false, 64);
    test("18446744073709551616", true, 0);
    // - power of 2, no admissible exponent in limbs_power_exponent
    test("16", false, 4);
    test("16", true, 0);
    // - odd in limbs_power_exponent
    // - smooth in limbs_power_exponent
    test("14348907", false, 15);
    test("14348907", true, 15);
    test("470184984576", false, 15);
    test("470184984576", true, 15);
    // - smooth, no admissible exponent in limbs_power_exponent
    test("10000", false, 4);
    test("10000", true, 0);
    test("225", false, 2);
    test("225", true, 0);
    test("11664", false, 2);
    test("11664", true, 0);
    // - shift keeps top limb in limbs_power_exponent
    test("1000000000000", false, 12);
    test("1000000000000", true, 3);
    // - shift empties top limb in limbs_power_exponent
    test("221073919720733357899776", false, 30);
    test("221073919720733357899776", true, 15);
    // - twos multiple of W in limbs_power_exponent
    test("55340232221128654848", false, 0);
    test("55340232221128654848", true, 0);
    // - twos prime, power in limbs_power_exponent
    // - g > 0 in perfpow
    // - square in perfpow
    test("36", false, 2);
    test("36", true, 0);
    // - twos prime, not a power in limbs_power_exponent
    // - neg in perfpow
    // - ub <= 3 in perfpow
    test("12", false, 0);
    test("12", true, 0);
    test("8000000056", false, 0);
    test("8000000056", true, 0);
    // - prime divides once in limbs_power_exponent
    test("3", false, 0);
    test("3", true, 0);
    test("15", false, 0);
    test("15", true, 0);
    test("75", false, 0);
    test("75", true, 0);
    // - trial gcd 1 in limbs_power_exponent
    test("432", false, 0);
    test("432", true, 0);
    // - trial gcd prime, power in limbs_power_exponent
    test("5625", false, 2);
    test("5625", true, 0);
    test("9000000126000000441", false, 2);
    test("9000000126000000441", true, 0);
    test("3375000070875000496125001157625", false, 3);
    test("3375000070875000496125001157625", true, 3);
    // - another trial factor in limbs_power_exponent
    test("242811787435972937453260179", false, 0);
    test("242811787435972937453260179", true, 0);
    // - trial factors removed, cofactor left in limbs_power_exponent
    test(
        "729000030618000535815005000940026254935073513818085766121",
        false,
        2,
    );
    test(
        "729000030618000535815005000940026254935073513818085766121",
        true,
        3,
    );
    // - g > 0, k does not divide g in perfpow
    test("7176540100844819483539782848", false, 0);
    test("7176540100844819483539782848", true, 0);
    // - no trial factor in limbs_power_exponent
    // - g == 0 in perfpow
    // - mask top limb in is_kth_power
    // - not a power in is_kth_power
    // - single-limb powers differ in pow_equals
    // - mask inverse in perfpow
    // - no odd k in perfpow
    test("1000000014000000049", false, 2);
    test("1000000014000000049", true, 0);
    test("1000000007", false, 0);
    test("1000000007", true, 0);
    // - square tested, not a square in perfpow
    // - odd k found in perfpow
    // - power in is_kth_power
    // - full power equal in pow_equals
    test("999949000866995087", false, 3);
    test("999949000866995087", true, 3);
    test("1000000021000000147000000343", false, 3);
    test("1000000021000000147000000343", true, 3);
    test(
        "1000000042000000735000006860000036015000100842000117649",
        false,
        2,
    );
    test(
        "1000000042000000735000006860000036015000100842000117649",
        true,
        3,
    );
    // - xs == 1 in pow_equals
    test("18446744073709551617", false, 0);
    test("18446744073709551617", true, 0);
    // - low limbs differ in pow_equals
    // - low limbs agree in pow_equals
    test(
        "1000000049000001029000012005000084035000352947000823543000823543",
        false,
        7,
    );
    test(
        "1000000049000001029000012005000084035000352947000823543000823543",
        true,
        7,
    );
    // - b multiple of W in perfpow
    // - b multiple of W in is_kth_power
    // - full power differs in pow_equals
    test(
        "2490932999507988697132137289733721703865047113357879486871",
        false,
        0,
    );
    test(
        "2490932999507988697132137289733721703865047113357879486871",
        true,
        0,
    );
}

#[test]
#[should_panic]
fn limbs_power_exponent_fail_1() {
    limbs_power_exponent(&[], false);
}

#[test]
#[should_panic]
fn limbs_power_exponent_fail_2() {
    limbs_power_exponent(&[1], false);
}

#[test]
fn limbs_power_exponent_properties() {
    unsigned_vec_gen_var_1::<Limb>().test_properties(|xs| {
        if xs.len() > 1 || xs[0] > 1 {
            for neg in [false, true] {
                let e = limbs_power_exponent(&xs, neg);
                verify_limbs_power_exponent(&xs, neg, e);
                assert_eq!(e != 0, limbs_is_power(&xs, neg));
            }
        }
    });

    natural_unsigned_pair_gen_var_4::<u64>().test_properties(|(x, k)| {
        if x > 1u32 && k > 1 {
            let xs = x.pow(k).into_limbs_asc();
            for neg in [false, true] {
                let e = limbs_power_exponent(&xs, neg);
                verify_limbs_power_exponent(&xs, neg, e);
                if !neg || k.odd() {
                    assert_ne!(e, 0);
                }
            }
        }
    });
}

#[test]
fn test_limbs_is_power() {
    let test = |s: &str, neg: bool, out: bool| {
        let x = Natural::from_str(s).unwrap();
        assert_eq!(limbs_is_power(&x.to_limbs_asc(), neg), out);
        let r = rug::Integer::from_str(s).unwrap();
        assert_eq!(
            if neg {
                (-r).is_perfect_power()
            } else {
                r.is_perfect_power()
            },
            out
        );
    };
    // - zero or one in limbs_is_power
    test("0", false, true);
    test("0", true, true);
    test("1", false, true);
    test("1", true, true);
    test("2", false, false);
    test("2", true, false);
    test("4", false, true);
    test("4", true, false);
    test("8", true, true);
    test("16", true, false);
    test("32", true, true);
    test("64", true, true);
    test("256", true, false);
    test("12", false, false);
    test("36", false, true);
    test("36", true, false);
    test("216", true, true);
    test("1296", true, false);
    test("5625", false, true);
    test("5625", true, false);
    test("1125", false, false);
    test("1953125", true, true);
    test("18446744073709551616", false, true);
    test("18446744073709551616", true, false);
    test("36893488147419103232", true, true);
    test("36472996377170786403", true, true);
    test("12157665459056928801", true, true);
    test("1853020188851841", true, false);
    test("1853020188851842", false, false);
    test("3", false, false);
    test("3", true, false);
    test("5193", false, false);
    test("5193", true, false);
    test("45", false, false);
    test("45", true, false);
    test("2308", false, false);
    test("2308", true, false);
    test("32700212224", false, true);
    test("32700212224", true, false);
    test("67092481", false, true);
    test("67092481", true, false);
    test("332929", false, true);
    test("332929", true, false);
    test("192100033", false, true);
    test("192100033", true, true);
    test("2657130546815074817", false, false);
    test("2657130546815074817", true, false);
    test("8160083317439946443", false, false);
    test("8160083317439946443", true, false);
    test("18446744073709551617", false, false);
    test("18446744073709551617", true, false);
    test("36353056192134643712", false, false);
    test("36353056192134643712", true, false);
    test("55340232221128654848", false, false);
    test("55340232221128654848", true, false);
    test("999898004334901741252806480882137569", false, true);
    test("999898004334901741252806480882137569", true, true);
    test("235456987148500139845472670059397511071", false, false);
    test("235456987148500139845472670059397511071", true, false);
    test(
        "2490932999507988697132137289733721703865047113357879486871",
        false,
        false,
    );
    test(
        "2490932999507988697132137289733721703865047113357879486871",
        true,
        false,
    );
    // A power whose base has no small prime factor
    test("1000000014000000049", false, true);
    test("1000000014000000049", true, false);
    test("1000000021000000147000000343", true, true);
    test("1000000021000000147000000344", true, false);

    let test_power = |base: &str, exp: u64, delta: i32, neg: bool, out: bool| {
        let x = Natural::from_str(base).unwrap().pow(exp);
        let x = if delta >= 0 {
            x + Natural::from(delta.unsigned_abs())
        } else {
            x - Natural::from(delta.unsigned_abs())
        };
        assert_eq!(limbs_is_power(&x.to_limbs_asc(), neg), out);
        let r = rug::Integer::from(&x);
        assert_eq!(
            if neg {
                (-r).is_perfect_power()
            } else {
                r.is_perfect_power()
            },
            out
        );
    };
    // more than 20 64-bit limbs
    // - trial tier 1 in limbs_power_exponent
    test_power("1000000007", 50, 0, false, true);
    test_power("1000000007", 50, 0, true, true);
    test_power("1000000007", 64, 0, true, false);
    test_power("1000000007", 50, 1, false, false);
    test_power("1000000007", 50, -2, false, false);
    // more than 100 64-bit limbs
    // - trial tier 2 in limbs_power_exponent
    test_power("1000000007", 300, 0, false, true);
    test_power("1000000007", 300, 0, true, true);
    test_power("1000000007", 256, 0, true, false);
    test_power("1000000007", 300, 2, false, false);
    test_power("3", 5000, 0, false, true);
    test_power("3", 4096, 0, true, false);
    test_power("6", 3001, 0, true, true);
    test_power("6", 3001, 0, false, true);
    test_power("2", 7000, 0, false, true);
    test_power("2", 7000, 0, true, true);
    test_power("2", 8192, 0, true, false);
    test_power("2", 7001, 0, false, true);
    test_power("2", 7000, 1, false, false);
}

#[test]
fn limbs_is_power_properties() {
    unsigned_vec_gen_var_1::<Limb>().test_properties(|xs| {
        let r = rug::Integer::from(&Natural::from_limbs_asc(&xs));
        assert_eq!(limbs_is_power(&xs, false), r.is_perfect_power());
        assert_eq!(limbs_is_power(&xs, true), (-r).is_perfect_power());
    });

    natural_unsigned_pair_gen_var_4::<u64>().test_properties(|(x, k)| {
        if k > 1 {
            let xs = x.pow(k).into_limbs_asc();
            assert!(limbs_is_power(&xs, false));
            let r = rug::Integer::from(&Natural::from_limbs_asc(&xs));
            assert_eq!(limbs_is_power(&xs, true), (-r).is_perfect_power());
            if k.odd() {
                assert!(limbs_is_power(&xs, true));
            }
        }
    });
}
