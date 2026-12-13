// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::oracle_row;
use malachite_base::test_util::generators::unsigned_gen;

fn radical_helper<T: PrimitiveUnsigned>() {
    let test = |n: &str, out: &str| {
        oracle_row!("azurite", "az_nat_radical", "radical({n}) = {out}");
        if let Ok(n) = T::from_str(n) {
            assert_eq!(n.radical(), T::from_str(out).ok().unwrap());
        }
    };
    test("0", "1");
    test("1", "1");
    test("2", "2");
    test("3", "3");
    test("4", "2");
    test("8", "2");
    test("12", "6");
    test("18", "6");
    test("36", "6");
    test("72", "6");
    test("97", "97");
    test("100", "10");
    test("210", "210");
    test("243", "3");
    test("250", "10");
    test("255", "255");
    test("256", "2");
    test("720", "30");
    test("1024", "2");
    test("65535", "65535");
    test("65536", "2");
    test("65537", "65537");
    test("1000000007", "1000000007");
    test("4294967295", "4294967295");
    test("4294967296", "2");
    test("3486784401", "3");
    test("9999999967", "9999999967");
    test("9223372036854775808", "2");
    test("18446744073709551615", "18446744073709551615");
    test("18446744073709551557", "18446744073709551557");
    test("12157665459056928801", "3");
    test("18446744073709551617", "18446744073709551617");
    test("170141183460469231731687303715884105728", "2");
    test(
        "340282366920938463463374607431768211455",
        "340282366920938463463374607431768211455",
    );
    test("147808829414345923316083210206383297601", "3");
}

#[test]
fn test_radical() {
    radical_helper::<u8>();
    radical_helper::<u16>();
    radical_helper::<u32>();
    radical_helper::<u64>();
    radical_helper::<u128>();
    radical_helper::<usize>();
}

fn radical_properties_helper<T: PrimitiveUnsigned>() {
    unsigned_gen::<T>().test_properties(|n| {
        let r = n.radical();
        assert_ne!(r, T::ZERO);
        assert!(r.is_squarefree());
        assert_eq!(r.radical(), r);
        if n == T::ZERO {
            assert_eq!(r, T::ONE);
        } else {
            assert!(n.divisible_by(r));
            // every prime factor of n divides the radical
            for (p, _) in n.factor() {
                assert!(r.divisible_by(p));
            }
            assert!(r.divisible_by(n.squarefree_part()));
        }
        assert_eq!(r == n, n.is_squarefree());
    });
}

#[test]
fn radical_properties() {
    apply_fn_to_unsigneds!(radical_properties_helper);
}
