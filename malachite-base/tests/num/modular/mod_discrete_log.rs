// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::traits::ExactInto;
use malachite_base::num::modular::traits::{ModDiscreteLog, ModMul};
use malachite_base::oracle_row;
use malachite_base::test_util::generators::{
    unsigned_triple_gen_var_25, unsigned_triple_gen_var_26,
};
use std::panic::catch_unwind;

fn mod_discrete_log_row_helper<T: PrimitiveUnsigned>(b: &str, a: &str, n: &str, out: &str) {
    if let (Ok(b), Ok(a), Ok(n)) = (T::from_str(b), T::from_str(a), T::from_str(n)) {
        assert_eq!(format!("{:?}", b.mod_discrete_log(a, n)), out);
        let data = T::precompute_mod_discrete_log_data(&n);
        assert_eq!(
            format!("{:?}", b.mod_discrete_log_precomputed(a, n, &data)),
            out
        );
    }
}

#[test]
fn test_mod_discrete_log() {
    let test = |b: &str, a: &str, n: &str, out: &str| {
        oracle_row!(
            "flint",
            "mod_discrete_log",
            "{b}.mod_discrete_log({a}, {n}) = {out}"
        );
        mod_discrete_log_row_helper::<u8>(b, a, n, out);
        mod_discrete_log_row_helper::<u16>(b, a, n, out);
        mod_discrete_log_row_helper::<u32>(b, a, n, out);
        mod_discrete_log_row_helper::<u64>(b, a, n, out);
        mod_discrete_log_row_helper::<u128>(b, a, n, out);
        mod_discrete_log_row_helper::<usize>(b, a, n, out);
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
}

fn mod_discrete_log_fail_helper<T: PrimitiveUnsigned>() {
    // b not reduced
    assert!(
        catch_unwind(|| T::exact_from(5u8).mod_discrete_log(T::ONE, T::exact_from(5u8))).is_err()
    );
    // a not reduced
    assert!(
        catch_unwind(|| T::ONE.mod_discrete_log(T::exact_from(5u8), T::exact_from(5u8))).is_err()
    );
    // n = 0
    assert!(catch_unwind(|| T::ZERO.mod_discrete_log(T::ZERO, T::ZERO)).is_err());
}

#[test]
fn mod_discrete_log_fail() {
    apply_fn_to_unsigneds!(mod_discrete_log_fail_helper);
}

fn mod_discrete_log_properties_helper<T: PrimitiveUnsigned>() {
    unsigned_triple_gen_var_26::<T>().test_properties(|(b, a, p)| {
        let x = b.mod_discrete_log(a, p);
        let data = T::precompute_mod_discrete_log_data(&p);
        assert_eq!(b.mod_discrete_log_precomputed(a, p, &data), x);
        if let Some(x) = x {
            assert!(x < p - T::ONE);
            assert_eq!(a.mod_pow(ExactInto::<u64>::exact_into(x), p), b);
        }
    });
    unsigned_triple_gen_var_25::<T>().test_properties(|(b, a, n)| {
        let data = T::precompute_mod_discrete_log_data(&n);
        assert_eq!(
            b.mod_discrete_log_precomputed(a, n, &data),
            b.mod_discrete_log(a, n)
        );
        if let Some(x) = b.mod_discrete_log(a, n) {
            assert!(x < n);
            assert_eq!(a.mod_pow(ExactInto::<u64>::exact_into(x), n), b);
            // The least logarithm: no smaller power of a is b, checked for small x.
            if ExactInto::<u64>::exact_into(x) < 1000 {
                let mut power = T::ONE.mod_op(n);
                let mut y = T::ZERO;
                while y < x {
                    assert_ne!(power, b);
                    power = power.mod_mul(a, n);
                    y += T::ONE;
                }
            }
        }
    });
}

#[test]
fn mod_discrete_log_properties() {
    apply_fn_to_unsigneds!(mod_discrete_log_properties_helper);

    // Against a brute-force search, for every input with n < 64.
    for n in 1u8..64 {
        for a in 0..n {
            for b in 0..n {
                let mut power = 1 % n;
                let mut expected = None;
                for x in 0..n {
                    if power == b {
                        expected = Some(x);
                        break;
                    }
                    power = power.mod_mul(a, n);
                }
                assert_eq!(b.mod_discrete_log(a, n), expected, "{b} {a} {n}");
            }
        }
    }
}
