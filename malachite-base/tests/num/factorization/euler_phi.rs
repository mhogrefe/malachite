// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::factorization::traits::EulerPhi;
use malachite_base::num::number_theory::traits::CoprimeWith;
use malachite_base::oracle_row;
use malachite_base::test_util::generators::{unsigned_gen, unsigned_pair_gen};

fn euler_phi_helper<T: EulerPhi<Output = T> + PrimitiveUnsigned>() {
    let test = |n: &str, out: &str| {
        oracle_row!("flint", "fmpz_euler_phi", "euler_phi({n}) = {out}");
        if let Ok(n) = T::from_str(n) {
            assert_eq!(n.euler_phi(), T::from_str(out).ok().unwrap());
        }
    };
    // - in euler_phi
    // - n < 2 in euler_phi
    test("0", "0");
    test("1", "1");
    // - n >= 2 in euler_phi
    test("2", "1");
    test("3", "2");
    test("4", "2");
    test("6", "2");
    test("8", "4");
    test("12", "4");
    test("30", "8");
    test("36", "12");
    test("97", "96");
    test("210", "48");
    test("243", "162");
    test("255", "128");
    test("256", "128");
    test("1023", "600");
    test("1025", "800");
    test("50519", "43260");
    test("65535", "32768");
    test("65536", "32768");
    test("65537", "65536");
    test("1000000007", "1000000006");
    test("4294967295", "2147483648");
    test("4294967296", "2147483648");
    test("9999999967", "9999999966");
    test("9223372036854775808", "4611686018427387904");
    test("18446744073709551557", "18446744073709551556");
    test("18446744073709551615", "9208981628670443520");
    test("12157665459056928801", "8105110306037952534");
    test("18446744073709551617", "18446676793287966720");
    test(
        "193434157622206251566810029741581937417",
        "193434157622206251537912647509381941456",
    );
    test(
        "170141183460469231731687303715884105728",
        "85070591730234615865843651857942052864",
    );
    test(
        "147808829414345923316083210206383297601",
        "98539219609563948877388806804255531734",
    );
    test(
        "340282366920938463463374607431768211297",
        "340282366920938463463374607431768211296",
    );
    test(
        "340282366920938463463374607431768211455",
        "169875107699410294159549716941399654400",
    );
}

#[test]
fn test_euler_phi() {
    euler_phi_helper::<u8>();
    euler_phi_helper::<u16>();
    euler_phi_helper::<u32>();
    euler_phi_helper::<u64>();
    euler_phi_helper::<usize>();
    euler_phi_helper::<u128>();
}

fn euler_phi_properties_helper<T: EulerPhi<Output = T> + PrimitiveUnsigned>() {
    unsigned_gen::<T>().test_properties(|n| {
        let phi = n.euler_phi();
        assert!(phi <= n);
        if n > T::ONE {
            assert_eq!(phi == n - T::ONE, n.is_prime());
            assert!(phi.even() || n <= T::TWO);
        }
    });

    unsigned_pair_gen::<T, T>().test_properties(|(m, n)| {
        if m.coprime_with(n)
            && let Some(mn) = m.checked_mul(n)
        {
            assert_eq!(mn.euler_phi(), m.euler_phi() * n.euler_phi());
        }
    });
}

#[test]
fn euler_phi_properties() {
    euler_phi_properties_helper::<u8>();
    euler_phi_properties_helper::<u16>();
    euler_phi_properties_helper::<u32>();
    euler_phi_properties_helper::<u64>();
    euler_phi_properties_helper::<usize>();
    euler_phi_properties_helper::<u128>();

    // compare with a direct count for small n
    for n in 1u32..2000 {
        let count = u32::try_from((1..=n).filter(|&k| k.coprime_with(n)).count()).unwrap();
        assert_eq!(n.euler_phi(), count);
    }
}
