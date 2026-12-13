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

fn squarefree_part_helper<T: PrimitiveUnsigned>() {
    let test = |n: &str, out: &str| {
        oracle_row!(
            "azurite",
            "az_nat_squarefree_part",
            "squarefree_part({n}) = {out}"
        );
        if let Ok(n) = T::from_str(n) {
            assert_eq!(n.squarefree_part(), T::from_str(out).ok().unwrap());
        }
    };
    test("0", "0");
    test("1", "1");
    test("2", "2");
    test("3", "3");
    test("4", "1");
    test("8", "2");
    test("12", "3");
    test("18", "2");
    test("36", "1");
    test("72", "2");
    test("97", "97");
    test("100", "1");
    test("210", "210");
    test("243", "3");
    test("250", "10");
    test("255", "255");
    test("256", "1");
    test("720", "5");
    test("1024", "1");
    test("65535", "65535");
    test("65536", "1");
    test("65537", "65537");
    test("1000000007", "1000000007");
    test("4294967295", "4294967295");
    test("4294967296", "1");
    test("3486784401", "1");
    test("9999999967", "9999999967");
    test("9223372036854775808", "2");
    test("18446744073709551615", "18446744073709551615");
    test("18446744073709551557", "18446744073709551557");
    test("12157665459056928801", "1");
    test("18446744073709551617", "18446744073709551617");
    test("170141183460469231731687303715884105728", "2");
    test(
        "340282366920938463463374607431768211455",
        "340282366920938463463374607431768211455",
    );
    test("147808829414345923316083210206383297601", "1");
}

#[test]
fn test_squarefree_part() {
    squarefree_part_helper::<u8>();
    squarefree_part_helper::<u16>();
    squarefree_part_helper::<u32>();
    squarefree_part_helper::<u64>();
    squarefree_part_helper::<u128>();
    squarefree_part_helper::<usize>();
}

fn squarefree_part_properties_helper<T: PrimitiveUnsigned>() {
    unsigned_gen::<T>().test_properties(|n| {
        let s = n.squarefree_part();
        assert_eq!(s == T::ZERO, n == T::ZERO);
        if n != T::ZERO {
            assert!(s.is_squarefree());
            assert!(n.divisible_by(s));
            assert!((n / s).is_square());
            assert!(n.radical().divisible_by(s));
        }
        assert_eq!(s == n, n.is_squarefree() || n == T::ZERO);
    });
}

#[test]
fn squarefree_part_properties() {
    apply_fn_to_unsigneds!(squarefree_part_properties_helper);
}
