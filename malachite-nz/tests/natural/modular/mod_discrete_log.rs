// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::modular::traits::{ModDiscreteLog, ModDiscreteLogPrecomputed, ModPow};
use malachite_base::oracle_row;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::natural_triple_gen_var_12;
use std::panic::catch_unwind;
use std::str::FromStr;

#[test]
fn test_mod_discrete_log() {
    let test = |b: &str, a: &str, m: &str, out: &str| {
        oracle_row!(
            "flint",
            "mod_discrete_log",
            "{b}.mod_discrete_log({a}, {m}) = {out}"
        );
        let b = Natural::from_str(b).unwrap();
        let a = Natural::from_str(a).unwrap();
        let m = Natural::from_str(m).unwrap();
        let result = (&b).mod_discrete_log(&a, &m);
        assert_eq!(format!("{result:?}"), out);
        assert_eq!(b.clone().mod_discrete_log(a.clone(), m.clone()), result);
        assert_eq!(b.clone().mod_discrete_log(a.clone(), &m), result);
        assert_eq!(b.clone().mod_discrete_log(&a, m.clone()), result);
        assert_eq!(b.clone().mod_discrete_log(&a, &m), result);
        assert_eq!((&b).mod_discrete_log(a.clone(), m.clone()), result);
        assert_eq!((&b).mod_discrete_log(a.clone(), &m), result);
        assert_eq!((&b).mod_discrete_log(&a, m.clone()), result);
        let data = ModDiscreteLogPrecomputed::<Natural>::precompute_mod_discrete_log_data(&m);
        assert_eq!((&b).mod_discrete_log_precomputed(&a, &m, &data), result);
        assert_eq!(b.mod_discrete_log_precomputed(a, m, &data), result);
    };
    // - in precompute_mod_discrete_log_data
    // - in carmichael_lambda
    // - in mod_discrete_log_precomputed
    // - a is invertible in mod_discrete_log_precomputed
    // - in invertible_log
    // - a^x = b in invertible_log
    test("0", "0", "1", "Some(0)");
    // - p = 2 and k < 3 in carmichael_lambda
    test("1", "1", "2", "Some(0)");
    // - p is odd in carmichael_lambda
    // - in SubgroupTable::new
    // - in SubgroupTable::log
    // - c is in the table in SubgroupTable::log
    test("1", "2", "3", "Some(0)");
    test("2", "2", "3", "Some(1)");
    // - c is not in the table in SubgroupTable::log
    test("8", "2", "11", "Some(3)");
    // - h is not a power of gamma in SubgroupTable::log
    // - a digit is not found in invertible_log
    test("0", "2", "11", "None");
    // - the order is reduced by q in invertible_log
    // - q does not divide the order in invertible_log
    test("3", "4", "7", "None");
    test("8", "2", "15", "Some(3)");
    test("7", "2", "15", "None");
    test("1", "99", "100", "Some(0)");
    test("99", "99", "100", "Some(1)");
    test("98", "99", "100", "None");
    // - a^x != b in invertible_log
    test("2", "1", "3", "None");
    // - p = 2 and k >= 3 in carmichael_lambda
    test("11", "3", "16", "Some(3)");
    test("5", "3", "16", "None");
    test("3862799565", "2", "4294967291", "Some(123456789)");
    test("3", "4", "4294967291", "Some(2105009241)");
    test("832806727794", "3", "1099511627791", "Some(987654321)");
    test("3", "4", "1099511627791", "None");
    // Bases that are not invertible modulo m
    // - a is not invertible in mod_discrete_log_precomputed
    // - a^x = b for x < K in mod_discrete_log_precomputed
    test("4", "2", "8", "Some(2)");
    // - m_2 = 1 in mod_discrete_log_precomputed
    test("0", "2", "8", "Some(3)");
    test("0", "2", "16", "Some(4)");
    // - x < K in mod_discrete_log_precomputed
    test("6", "2", "10", "Some(4)");
    // - m_1 does not divide b in mod_discrete_log_precomputed
    test("3", "2", "10", "None");
    test("0", "0", "5", "Some(1)");
    test("1", "0", "5", "Some(0)");
    test("2", "0", "5", "None");
    test("0", "6", "12", "Some(2)");
    test("6", "6", "12", "Some(1)");
    test("4", "6", "12", "None");
    test("12", "6", "24", "Some(2)");
    test("0", "10", "1000", "Some(3)");
    // - x >= K in mod_discrete_log_precomputed
    test("992", "2", "1000", "Some(53)");
    test(
        "40265118047106506144",
        "6",
        "590295810221266698272",
        "Some(1000000)",
    );
    test("216", "6", "590295810221266698272", "Some(3)");
    test("6", "6", "590295810221266698272", "Some(1)");
    // Composite moduli above 2^40
    test("171175720343699", "3", "211109453824001", "Some(77926400)");
    test("132958055046218", "10", "211109453824001", "Some(777)");
    test("2", "9", "211109453824001", "None");
    // Prime moduli above 2^40, with p - 1 smooth
    test(
        "224978548649515662",
        "7",
        "18446744069414584321",
        "Some(123456789)",
    );
    test("282475249", "49", "18446744069414584321", "Some(5)");
    test("7", "49", "18446744069414584321", "None");
    test("0", "7", "18446744069414584321", "None");
    test(
        "217219965021446001023",
        "5",
        "221360928884514619393",
        "Some(987654321)",
    );
    test("3", "9", "221360928884514619393", "None");
    test(
        "11204100951025967684056701501696",
        "123",
        "209162349037657851246956028887041",
        "Some(1000000000000000000000000000000)",
    );
    test(
        "3152152102263343957300145171297049358876662877055217582950281",
        "5",
        "9641628265553941653251772554046975615133217962696757011808257",
        "Some(100000000000000000000000000000000000000000000000000)",
    );
    test(
        "6240740679232244484967764612924808198668374793982825175328801",
        "25",
        "9641628265553941653251772554046975615133217962696757011808257",
        "Some(77)",
    );
    test(
        "5",
        "25",
        "9641628265553941653251772554046975615133217962696757011808257",
        "None",
    );
    // A product of two primes with p - 1 smooth, beyond u128
    test(
        "3137737768246630084901798591948790540428",
        "7",
        "4083388402100523611629130911012620337153",
        "Some(1000000000000000)",
    );
    test(
        "3710204868461877755355677666865229112050",
        "10",
        "4083388402100523611629130911012620337153",
        "Some(12345)",
    );
    test(
        "11",
        "7",
        "4083388402100523611629130911012620337153",
        "None",
    );
}

#[test]
fn mod_discrete_log_fail() {
    // b not reduced
    assert!(
        catch_unwind(|| Natural::from(5u32).mod_discrete_log(Natural::ONE, Natural::from(5u32)))
            .is_err()
    );
    // a not reduced
    assert!(
        catch_unwind(|| Natural::ONE.mod_discrete_log(Natural::from(5u32), Natural::from(5u32)))
            .is_err()
    );
    // m = 0
    assert!(catch_unwind(|| Natural::ZERO.mod_discrete_log(Natural::ZERO, Natural::ZERO)).is_err());
}

#[test]
fn mod_discrete_log_properties() {
    natural_triple_gen_var_12().test_properties(|(b, a, m)| {
        let result = (&b).mod_discrete_log(&a, &m);
        let data = ModDiscreteLogPrecomputed::<Natural>::precompute_mod_discrete_log_data(&m);
        assert_eq!((&b).mod_discrete_log_precomputed(&a, &m, &data), result);
        if let Some(x) = &result {
            assert!(*x < m);
            assert_eq!((&a).mod_pow(x, &m), b);
        }
        if let (Ok(bu), Ok(au), Ok(mu)) = (u64::try_from(&b), u64::try_from(&a), u64::try_from(&m))
            && mu < 1 << 32
        {
            assert_eq!(bu.mod_discrete_log(au, mu).map(Natural::from), result);
        }
    });
}
