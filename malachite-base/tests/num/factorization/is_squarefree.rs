// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::factorization::traits::{IsSquarefree, MoebiusMu};
use malachite_base::oracle_row;
use malachite_base::test_util::generators::unsigned_gen;

fn is_squarefree_helper<T: IsSquarefree + PrimitiveUnsigned>() {
    let test = |n: &str, out: bool| {
        oracle_row!("flint", "fmpz_is_squarefree", "is_squarefree({n}) = {out}");
        if let Ok(n) = T::from_str(n) {
            assert_eq!(n.is_squarefree(), out);
        }
    };
    // - in moebius_mu
    // - n.even() in moebius_mu
    // - 4 divides n in moebius_mu
    test("0", false);
    // - n < MU_LOOKUP_CUTOFF in moebius_mu
    test("1", true);
    test("2", true);
    test("3", true);
    test("4", false);
    test("6", true);
    test("8", false);
    test("12", false);
    test("30", true);
    test("36", false);
    test("97", true);
    test("210", true);
    test("243", false);
    test("255", true);
    test("256", false);
    test("1023", true);
    // - 9 or 25 divides n in moebius_mu
    test("1025", false);
    // - e != 1 in moebius_mu
    test("50519", false);
    // - n is squarefree after factoring in moebius_mu
    test("65535", true);
    test("65536", false);
    test("65537", true);
    test("1000000007", true);
    test("4294967295", true);
    test("4294967296", false);
    test("9999999967", true);
    test("9223372036854775808", false);
    test("18446744073709551557", true);
    test("18446744073709551615", true);
    test("12157665459056928801", false);
    test("18446744073709551617", true);
    test("193434157622206251566810029741581937417", true);
    test("170141183460469231731687303715884105728", false);
    test("147808829414345923316083210206383297601", false);
    test("340282366920938463463374607431768211297", true);
    test("340282366920938463463374607431768211455", true);
}

#[test]
fn test_is_squarefree() {
    is_squarefree_helper::<u8>();
    is_squarefree_helper::<u16>();
    is_squarefree_helper::<u32>();
    is_squarefree_helper::<u64>();
    is_squarefree_helper::<usize>();
    is_squarefree_helper::<u128>();
}

fn is_squarefree_properties_helper<T: IsSquarefree + MoebiusMu + PrimitiveUnsigned>() {
    unsigned_gen::<T>().test_properties(|n| {
        let squarefree = n.is_squarefree();
        assert_eq!(squarefree, n.moebius_mu() != 0);
        if n != T::ZERO {
            assert_eq!(squarefree, n.factor().into_iter().all(|(_, e)| e == 1));
        }
        if n > T::ONE
            && let Some(square) = n.checked_square()
        {
            assert!(!square.is_squarefree());
        }
    });
}

#[test]
fn is_squarefree_properties() {
    is_squarefree_properties_helper::<u8>();
    is_squarefree_properties_helper::<u16>();
    is_squarefree_properties_helper::<u32>();
    is_squarefree_properties_helper::<u64>();
    is_squarefree_properties_helper::<usize>();
    is_squarefree_properties_helper::<u128>();
}
