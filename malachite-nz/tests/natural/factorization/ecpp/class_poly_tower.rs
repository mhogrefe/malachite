// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::Zero;
use malachite_base::num::modular::traits::ModNeg;
use malachite_base::oracle_row;
use malachite_base::polynomial::Polynomial;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::class_poly_tower::{
    class_poly_tower, class_poly_tower_with_flags,
};
use malachite_nz::natural::factorization::ecpp::hilbert_class_poly::hilbert_class_poly;
use malachite_nz::natural::factorization::ecpp::kummer_descent::eval_integer_poly_mod;
use malachite_nz::natural::factorization::ecpp::reduced_forms::reduced_forms;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_class_poly_tower_gen;
use std::str::FromStr;

#[test]
fn test_class_poly_tower() {
    // values from the demo and from runs checked to be roots of H_D, checked against FLINT by the
    // oracle
    let test = |d: i64, n: &str, kummer: bool, force_j: bool, seed: u64, out: &str| {
        let n = Natural::from_str(n).unwrap();
        let result = class_poly_tower_with_flags(d, kummer, force_j, &n, &mut EcppRng::new(seed));
        oracle_row!(
            "flint",
            "ecpp_class_poly_tower",
            "ecpp_class_poly_tower({d}, {n}, {kummer}, {force_j}, {seed}) = {result:?}"
        );
        if let Some(j) = &result {
            assert_eq!(eval_integer_poly_mod(&hilbert_class_poly(d), j, &n), 0u32);
        }
        assert_eq!(format!("{result:?}"), out);
    };
    // - h == 1
    test(-3, "262147", false, false, 0, "Some(0)");
    test(-4, "284093", false, false, 0, "Some(1728)");
    test(-3, "262147", false, true, 0, "Some(0)");
    test(-4, "284093", false, true, 0, "Some(1728)");
    test(-3, "262147", true, false, 0, "Some(0)");
    test(-4, "284093", true, false, 0, "Some(1728)");
    test(-3, "262147", true, true, 0, "Some(0)");
    test(-4, "284093", true, true, 0, "Some(1728)");
    // - no Kummer data: poly_root
    // - j
    test(
        -10368,
        "271489",
        false,
        false,
        12733018250260212070,
        "Some(669)",
    );
    test(
        -17919,
        "34819",
        false,
        false,
        4360339318408761463,
        "Some(16261)",
    );
    test(
        -10131,
        "434839",
        false,
        true,
        2586751964672912752,
        "Some(385506)",
    );
    test(
        -5876,
        "427957",
        false,
        true,
        10716858445318501482,
        "Some(115427)",
    );
    test(
        -2151,
        "95629",
        true,
        false,
        2917042855385251619,
        "Some(83628)",
    );
    // - Weber's invariant
    test(
        -5548,
        "64891",
        true,
        false,
        1958734337677668317,
        "Some(24464)",
    );
    test(
        -560,
        "80221",
        true,
        true,
        6055838976280902783,
        "Some(58432)",
    );
    test(
        -14587,
        "20063",
        true,
        true,
        1725911317625996440,
        "Some(10436)",
    );
    test(
        -99067,
        "63773",
        false,
        false,
        8043802299519012774,
        "Some(35594)",
    );
    test(
        -77347,
        "10443788808388417",
        false,
        false,
        16831850149898976841,
        "Some(408585759001649)",
    );
    test(
        -36688,
        "646549",
        false,
        true,
        15224883020692682027,
        "Some(214191)",
    );
    test(
        -26500,
        "1207841",
        false,
        true,
        15500366919533580781,
        "Some(1125142)",
    );
    // - sqrt(D) exists modulo n
    // - the Kummer descents fail: poly_root
    test(
        -15432,
        "67867",
        true,
        false,
        2528339371722395924,
        "Some(37012)",
    );
    // - the Kummer root checks
    // - a Kummer descent in F_n
    // - a root by a Kummer descent
    test(
        -3320,
        "398921",
        true,
        false,
        8303776360494575841,
        "Some(65622)",
    );
    test(
        -43888,
        "101009",
        true,
        true,
        14330672126020017068,
        "Some(46942)",
    );
    test(
        -68464,
        "284881",
        true,
        true,
        8714067111730246260,
        "Some(170598)",
    );
    // h >= 2, j and Weber's invariant
    test(
        -56,
        "604141951670212591351",
        false,
        false,
        1,
        "Some(97279171662136685265)",
    );
    test(
        -84,
        "9915901178722514046661",
        false,
        false,
        1,
        "Some(4701301829398622628470)",
    );
    test(
        -20,
        "14204908239437401785841",
        false,
        false,
        1,
        "Some(12877329166819384369449)",
    );
    test(
        -104,
        "18506458931846980098091",
        false,
        false,
        1,
        "Some(10410697654024188098688)",
    );
    // a Kummer level of degree 5, n = 1 mod 5 (the descent in F_n)
    test(
        -19352,
        "276264190435623853199975508714065299309002633770458811137721724256745551",
        true,
        false,
        2,
        "Some(58904590973338404896968332941024586353459024026239312351623477533699801)",
    );
    test(
        -19352,
        "276264190435623853199975508714065299309002633770458811137721724256745551",
        true,
        true,
        2,
        "Some(192770079101464135898123779488541399567082258647484835418947138458287951)",
    );
    // n = -1 mod 5 (the descent in F_{n^2})
    // - a non-residue candidate rejected
    // - the Kummer root checks
    // - a Kummer descent in F_{n^2}
    test(
        -19352,
        "82733129069375238546043216722301520460385782040722612574714805853215279",
        true,
        false,
        2,
        "Some(16682314168795715383179640966436789304919536907438747933195571058749331)",
    );
    test(
        -19352,
        "82733129069375238546043216722301520460385782040722612574714805853215279",
        true,
        true,
        2,
        "Some(38067459362426409371359725499860825365332902243732019877632676707552616)",
    );
    // more levels with Kummer data, and primes n for which H_D does not split
    // - p^2 divides n + 1
    // - a retry in F_{n^2} with -sqrt(D)
    test(
        -67192,
        "1809482088240916702514116849951634236619299171383251777943348565111443120905292928999",
        true,
        false,
        409904985901605466,
        "Some(100702485852921971920562529626719660674315298497636583437146073367765053596345119287\
        6)",
    );
    test(
        -24139,
        "125841893730668174176043238031256212122404306042979017279",
        true,
        false,
        15423477078224977761,
        "Some(18262031503047335327304519357685815405189242365951812050)",
    );
    test(
        -9019,
        "181845694464637514769868375721965889475814609",
        true,
        true,
        4168720017124951927,
        "Some(127659068122175987585802665050851147068270307)",
    );
    // - the bottom polynomial has no root
    test(-19352, "1000003", true, false, 0, "None");
    // - sqrt(D) does not exist modulo n: no Kummer data used
    test(-19352, "1000033", true, false, 0, "Some(150960)");
    // - a level polynomial has no root
    test(-19352, "1000033", true, true, 0, "None");
    // - a zeta candidate rejected in F_{n^2}
    // - theta^p != A
    test(-19352, "1000039", true, false, 0, "None");
    // - A has no p-th root
    // - a retry with -sqrt(D)
    test(-19352, "1000231", true, false, 0, "None");
    // - a zeta candidate rejected in F_n
    test(
        -19352,
        "276264190435623853199975508714065299309002633770458811137721724256745551",
        true,
        false,
        4,
        "Some(104761040156551739256220861281838564280448303632208924867942349939141605)",
    );
    // - V'(r) = 0 modulo n
    test(-39, "7", false, false, 0, "None");
    test(-56, "19", false, false, 0, "None");
    test(-55, "23", true, false, 0, "None");
    // - A = 0 in a Kummer descent in F_n
    test(-375, "61", true, false, 0, "None");
    test(-375, "61", true, true, 0, "None");
}

#[test]
fn test_class_poly_tower_invalid() {
    // d not a negative discriminant; FLINT does not take such d, so these are not checked against
    // it
    let test = |d: i64| {
        let n = Natural::from(1000003u32);
        assert_eq!(class_poly_tower(d, &n, &mut EcppRng::new(0)), None);
        assert_eq!(
            class_poly_tower_with_flags(d, true, true, &n, &mut EcppRng::new(0)),
            None
        );
    };
    // - d >= 0
    test(0);
    test(5);
    // - h == 0
    test(-1);
    test(-2);
    test(-5);
}

#[test]
fn class_poly_tower_properties() {
    ecpp_class_poly_tower_gen().test_properties_with_limit(60, |(d, n, kummer, force_j, seed)| {
        let result = class_poly_tower_with_flags(d, kummer, force_j, &n, &mut EcppRng::new(seed));
        // H_D splits completely modulo n, so the descent succeeds
        let j = result.unwrap();
        assert!(j < n);
        let h = hilbert_class_poly(d);
        assert_eq!(eval_integer_poly_mod(&h, &j, &n), 0u32);
        if reduced_forms(d).len() == 1 {
            assert_eq!(j, eval_integer_poly_mod(&h, &Natural::ZERO, &n).mod_neg(&n));
            assert_eq!(h.degree(), Some(1));
        }
        // the default flags
        let j = class_poly_tower(d, &n, &mut EcppRng::new(seed)).unwrap();
        assert_eq!(eval_integer_poly_mod(&h, &j, &n), 0u32);
    });
}
