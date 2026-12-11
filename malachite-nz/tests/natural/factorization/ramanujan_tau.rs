// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::factorization::traits::{
    CheckedRamanujanTau, DivisorSigma, Factor, RamanujanTau,
};
use malachite_base::num::number_theory::traits::CoprimeWith;
use malachite_base::test_util::generators::{unsigned_gen_var_5, unsigned_pair_gen};
use malachite_nz::integer::Integer;
use malachite_nz::natural::Natural;

#[test]
fn test_ramanujan_tau() {
    let test = |n: &str, out: &str| {
        let n = Natural::from_str(n).unwrap();
        assert_eq!(n.ramanujan_tau().to_string(), out);
        if n != 0u32 {
            assert_eq!(n.factor().ramanujan_tau().to_string(), out);
        }
    };
    // - in Natural::ramanujan_tau
    // - self == 0 in Natural::ramanujan_tau
    test("0", "0");
    // - in NaturalFactors::ramanujan_tau
    test("1", "1");
    test("2", "-24");
    test("3", "252");
    // - e > 1 in NaturalFactors::ramanujan_tau
    test("4", "-1472");
    test("5", "4830");
    test("6", "-6048");
    test("7", "-16744");
    test("8", "84480");
    test("9", "-113643");
    test("10", "-115920");
    test("11", "534612");
    test("12", "-370944");
    test("997", "-21400415987399554");
    test("4194304", "-2740320347741930331209895302263734272");
    test("8388608", "19609881819503631308228785559442554880");
    test("16777216", "5141538908507386166920374725609506471936");
    test(
        "18446744073709551616",
        "15686227831724846521347777222764632120704804540314211819316805538883757813766805339622149\
        11760925024321536",
    );
    test(
        "1267650600228229401496703205376",
        "-1496745262226515018748808644383184277377390834795673205301010978285770725224974971468108\
        696911513938825174746261062349674188806619842770007730279326277086977273626624",
    );
    test(
        "717897987691852588770249",
        "16587047462905833182708310181455812176722892565715055530123837372488822611765347876468515\
        2736664585490876979518729135654550239442037",
    );
    test(
        "221073919720733357899776",
        "12117781778709776405286673285861903423008705539696201625900932436059898019133611461559496\
        2085680882205159466612428166351915319296",
    );
    test(
        "265252859812191058636308480000000",
        "46380737691022279332459901750736943721421807890114091500504285012805633706413158855984032\
        9247763611827264465003221962844908634235742872028022976601763145938469126144000000000",
    );
    test("1000000", "262191418612588689102548992000000");
    test(
        "1014811620352",
        "1159959429307124417334301845091725777773064337120054033933171425280",
    );
}

#[test]
fn ramanujan_tau_properties() {
    // The time taken grows with the largest prime factor of n, so n is kept small.
    unsigned_gen_var_5::<u64>().test_properties(|n| {
        let tau = Natural::from(n).ramanujan_tau();
        if n != 0 {
            assert_eq!(Natural::from(n).factor().ramanujan_tau(), tau);
        }
        // the same value computed in 128 bits, where it is representable
        if let Some(tau_128) = u128::from(n).checked_ramanujan_tau() {
            assert_eq!(tau, tau_128);
        }
        // Ramanujan's congruence: tau(n) = sigma_11(n) mod 691
        let sigma = Integer::from(Natural::from(n).divisor_sigma(11));
        assert_eq!((tau - sigma) % Integer::from(691), 0u32);
    });

    // tau is multiplicative
    unsigned_pair_gen::<u64, u64>().test_properties(|(m, n)| {
        let (m, n) = (m % 2000, n % 2000);
        if m.coprime_with(n) {
            assert_eq!(
                Natural::from(m * n).ramanujan_tau(),
                Natural::from(m).ramanujan_tau() * Natural::from(n).ramanujan_tau()
            );
        }
    });
}
