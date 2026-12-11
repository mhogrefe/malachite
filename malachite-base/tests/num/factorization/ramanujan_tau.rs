// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::signeds::PrimitiveSigned;
use malachite_base::num::basic::unsigneds::PrimitiveUnsigned;
use malachite_base::num::conversion::traits::WrappingFrom;
use malachite_base::num::factorization::traits::{
    CheckedDivisorSigma, CheckedRamanujanTau, IsPrime,
};
use malachite_base::num::number_theory::traits::CoprimeWith;
use malachite_base::oracle_row;
use malachite_base::test_util::generators::{unsigned_gen_var_5, unsigned_pair_gen};

fn checked_ramanujan_tau_helper<
    T: CheckedRamanujanTau<Output = S> + PrimitiveUnsigned,
    S: PrimitiveSigned,
>() {
    let test = |n: &str, out: &str| {
        oracle_row!("flint", "arith_ramanujan_tau", "ramanujan_tau({n}) = {out}");
        if let Ok(n) = T::from_str(n) {
            assert_eq!(n.checked_ramanujan_tau(), S::from_str(out).ok());
        }
    };
    // - in checked_ramanujan_tau
    // - n == 0 in checked_ramanujan_tau
    test("0", "0");
    // - in ramanujan_tau_mod_power_of_2_128
    // - bound_bits < 128 in checked_ramanujan_tau
    test("1", "1");
    test("2", "-24");
    // - c is not representable in checked_ramanujan_tau
    test("3", "252");
    // - e > 1 in ramanujan_tau_mod_power_of_2_128
    test("4", "-1472");
    test("5", "4830");
    test("6", "-6048");
    test("7", "-16744");
    test("8", "84480");
    test("9", "-113643");
    test("10", "-115920");
    test("11", "534612");
    test("12", "-370944");
    test("13", "-577738");
    test("14", "401856");
    test("15", "1217160");
    test("16", "987136");
    test("17", "-6905934");
    test("18", "2727432");
    test("19", "10661420");
    test("20", "-7109760");
    test("21", "-4219488");
    test("22", "-12830688");
    test("23", "18643272");
    test("24", "21288960");
    test("25", "-25499225");
    test("26", "13865712");
    test("27", "-73279080");
    test("28", "24647168");
    test("29", "128406630");
    test("30", "-29211840");
    test("64", "2699296768");
    test("97", "75013568546");
    test("100", "37534859200");
    test("127", "-262717201024");
    test("128", "338071388160");
    test("255", "-8405626627440");
    test("256", "-13641873096704");
    test("1000", "-30328412970240000");
    test("1024", "36697722069188608");
    test("65536", "-47969854045919004468445184");
    test("1048576", "1073929957281162404760946449842176");
    // - modulus_bits <= bound_bits in checked_ramanujan_tau
    // - in ramanujan_tau_mod
    // - e > 1 in ramanujan_tau_mod
    // - c is certified in checked_ramanujan_tau
    test("4194304", "-2740320347741930331209895302263734272");
    test("4782969", "868493827155123300221022518147812077");
    test("8388608", "19609881819503631308228785559442554880");
    // - tau(n) mod q != c mod q in checked_ramanujan_tau
    test("16777216", "5141538908507386166920374725609506471936");
    test(
        "4294967296",
        "-83717519166851949337979929368463747719042666378297344",
    );
    test(
        "9223372036854775808",
        "-2091357292589448363656208809298361365187570798242797623441563946822917142662777692388652\
        58673099579064320",
    );
    test(
        "170141183460469231731687303715884105728",
        "39359593868214964681952631135056329968210556993560988014355889926524149133839887616995203\
        738250173536255973333898340866444044064841368307112391508487865875877196586730396302609377\
        7302773584532151820725319106560",
    );
}

#[test]
fn test_checked_ramanujan_tau() {
    checked_ramanujan_tau_helper::<u8, i8>();
    checked_ramanujan_tau_helper::<u16, i16>();
    checked_ramanujan_tau_helper::<u32, i32>();
    checked_ramanujan_tau_helper::<u64, i64>();
    checked_ramanujan_tau_helper::<usize, isize>();
    checked_ramanujan_tau_helper::<u128, i128>();
}

fn checked_ramanujan_tau_properties_helper<
    T: CheckedRamanujanTau<Output = S> + PrimitiveUnsigned,
    S: PrimitiveSigned + TryFrom<i128>,
>() {
    // The time taken grows with the largest prime factor of n, so n is kept small.
    unsigned_gen_var_5::<T>().test_properties(|n| {
        let tau = n.checked_ramanujan_tau();
        // the same value computed in 128 bits
        let n_128: u128 = n.wrapping_into();
        let expected = n_128
            .checked_ramanujan_tau()
            .and_then(|t| S::try_from(t).ok());
        assert_eq!(tau, expected);
    });
}

#[test]
fn checked_ramanujan_tau_properties() {
    checked_ramanujan_tau_properties_helper::<u8, i8>();
    checked_ramanujan_tau_properties_helper::<u16, i16>();
    checked_ramanujan_tau_properties_helper::<u32, i32>();
    checked_ramanujan_tau_properties_helper::<u64, i64>();
    checked_ramanujan_tau_properties_helper::<usize, isize>();
    checked_ramanujan_tau_properties_helper::<u128, i128>();

    // tau is multiplicative
    unsigned_pair_gen::<u64, u64>().test_properties(|(m, n)| {
        let (m, n) = (m % 1000, n % 1000);
        if m.coprime_with(n) {
            let tau_m = u128::from(m).checked_ramanujan_tau().unwrap();
            let tau_n = u128::from(n).checked_ramanujan_tau().unwrap();
            if let Some(product) = tau_m.checked_mul(tau_n) {
                assert_eq!(u128::from(m * n).checked_ramanujan_tau(), Some(product));
            }
        }
    });

    for n in 1u64..300 {
        let tau = u128::from(n).checked_ramanujan_tau().unwrap();
        // Ramanujan's congruence: tau(n) = sigma_11(n) mod 691
        let sigma = u128::from(n).checked_divisor_sigma(11).unwrap();
        assert_eq!(tau.rem_euclid(691), i128::wrapping_from(sigma % 691));
        // Deligne's bound for primes: |tau(p)| <= 2 p^(11/2)
        if n.is_prime() {
            assert!(tau.unsigned_abs().pow(2) <= 4 * u128::from(n).pow(11));
        }
    }
}
