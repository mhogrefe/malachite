// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::One;
use malachite_base::num::factorization::traits::{EulerPhi, Factor, IsPrime};
use malachite_base::num::modular::traits::ModPowerOf2;
use malachite_base::num::number_theory::traits::CoprimeWith;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::{natural_gen, natural_pair_gen};

// The inputs are reduced to at most 100 bits, so that factoring them is quick.
fn reduced(n: Natural) -> Natural {
    n.mod_power_of_2(100)
}

#[test]
fn test_euler_phi() {
    let test = |n: &str, out: &str| {
        let n = Natural::from_str(n).unwrap();
        assert_eq!(n.euler_phi().to_string(), out);
        if n != 0u32 {
            assert_eq!(n.factor().euler_phi().to_string(), out);
        }
    };
    // - self fits in a u64 in Natural::euler_phi
    test("0", "0");
    // - in NaturalFactors::euler_phi
    test("1", "1");
    test("2", "1");
    test("3", "2");
    // - e != 1 in NaturalFactors::euler_phi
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
    // - self does not fit in a u64 in Natural::euler_phi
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
    test(
        "30414093201713378043612608166064768844377641568960512000000000000",
        "4218559200885839042679312107816703841788854953574400000000000000",
    );
    test(
        "340282366920938463463374607431768211457",
        "340282366920938457758625757157511659520",
    );
    test(
        "11761118835872066140072258839150893311127",
        "11759943523705456364509538814528540230200",
    );
    test(
        "1606938044258990275541962092341162602522202993782792835301376",
        "803469022129495137770981046170581301261101496891396417650688",
    );
    test(
        "64422190091501416379557641220702659087763440250125",
        "34358501382134088735764075317708084846807168133400",
    );
}

#[test]
fn euler_phi_properties() {
    natural_gen().test_properties(|n| {
        let n = reduced(n);
        let phi = n.euler_phi();
        assert!(phi <= n);
        if n != 0u32 {
            assert_eq!(n.factor().euler_phi(), phi);
        }
        if n > 1u32 {
            assert_eq!(phi == &n - Natural::ONE, n.is_prime());
        }
        if let Ok(m) = u128::try_from(&n) {
            assert_eq!(phi, m.euler_phi());
        }
    });

    natural_pair_gen().test_properties(|(m, n)| {
        let m = m.mod_power_of_2(50);
        let n = n.mod_power_of_2(50);
        if (&m).coprime_with(&n) {
            assert_eq!((&m * &n).euler_phi(), m.euler_phi() * n.euler_phi());
        }
    });
}
