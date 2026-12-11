// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::factorization::traits::MoebiusMu;
use malachite_base::oracle_row;
use malachite_base::test_util::generators::{unsigned_gen, unsigned_pair_gen};

fn moebius_mu_helper<T: MoebiusMu + PrimitiveUnsigned>() {
    let test = |n: &str, out: i8| {
        oracle_row!("flint", "fmpz_moebius_mu", "moebius_mu({n}) = {out}");
        if let Ok(n) = T::from_str(n) {
            assert_eq!(n.moebius_mu(), out);
        }
    };
    // - in moebius_mu
    // - n.even() in moebius_mu
    // - 4 divides n in moebius_mu
    test("0", 0);
    // - !n.even() in moebius_mu
    // - in moebius_mu_odd
    // - n < MU_LOOKUP_CUTOFF in moebius_mu_odd
    test("1", 1);
    // - 4 does not divide n in moebius_mu
    test("2", -1);
    test("3", -1);
    test("4", 0);
    test("6", 1);
    test("8", 0);
    test("12", 0);
    test("30", -1);
    test("36", 0);
    test("97", -1);
    test("210", 1);
    test("243", 0);
    test("255", -1);
    test("256", 0);
    test("1023", -1);
    // - 9 or 25 divides n in moebius_mu_odd
    test("1025", 0);
    // - e != 1 in moebius_mu_odd
    test("50519", 0);
    // - n is squarefree after factoring in moebius_mu_odd
    test("65535", 1);
    test("65536", 0);
    test("65537", -1);
    test("1000000007", -1);
    test("4294967295", -1);
    test("4294967296", 0);
    test("9999999967", -1);
    test("9223372036854775808", 0);
    test("18446744073709551557", -1);
    test("18446744073709551615", -1);
    test("12157665459056928801", 0);
    test("18446744073709551617", 1);
    test("193434157622206251566810029741581937417", 1);
    test("170141183460469231731687303715884105728", 0);
    test("147808829414345923316083210206383297601", 0);
    test("340282366920938463463374607431768211297", -1);
    test("340282366920938463463374607431768211455", -1);
}

#[test]
fn test_moebius_mu() {
    moebius_mu_helper::<u8>();
    moebius_mu_helper::<u16>();
    moebius_mu_helper::<u32>();
    moebius_mu_helper::<u64>();
    moebius_mu_helper::<usize>();
    moebius_mu_helper::<u128>();
}

fn moebius_mu_properties_helper<T: MoebiusMu + PrimitiveUnsigned>() {
    unsigned_gen::<T>().test_properties(|n| {
        let mu = n.moebius_mu();
        if n == T::ZERO {
            assert_eq!(mu, 0);
            return;
        }
        let mut expected = 1;
        for (_, e) in n.factor() {
            if e > 1 {
                expected = 0;
                break;
            }
            expected = -expected;
        }
        assert_eq!(mu, expected);
    });

    unsigned_pair_gen::<T, T>().test_properties(|(m, n)| {
        if m.coprime_with(n)
            && let Some(mn) = m.checked_mul(n)
        {
            assert_eq!(mn.moebius_mu(), m.moebius_mu() * n.moebius_mu());
        }
    });
}

#[test]
fn moebius_mu_properties() {
    moebius_mu_properties_helper::<u8>();
    moebius_mu_properties_helper::<u16>();
    moebius_mu_properties_helper::<u32>();
    moebius_mu_properties_helper::<u64>();
    moebius_mu_properties_helper::<usize>();
    moebius_mu_properties_helper::<u128>();
}
