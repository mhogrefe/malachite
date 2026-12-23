// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::matrix::Matrix;
use malachite_base::num::arithmetic::traits::Abs;
use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{
    Determinant, Gram, IsLllReducedGram, IsLllReducedGramWithRemoval,
};
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::linear_algebra::lll_reduce_l2_gram::lll_l2_gram_d;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::{
    lll_params_for_index, lll_removal_bound_for_index,
};
use std::str::FromStr;

#[test]
fn test_lll_l2_gram_d() {
    let test = |s, delta, eta, bound: Option<&str>, out_result: Option<usize>, out| {
        let g = IntegerMatrix::from_str(s).unwrap();
        let bound = bound.map(|b| Natural::from_str(b).unwrap());
        let p = LllParams::new(delta, eta);
        let mut h = g.clone();
        let mut u = IntegerMatrix::identity(g.height());
        let result = lll_l2_gram_d(&mut h, Some(&mut u), p, bound.as_ref());
        assert!(h.is_valid());
        assert_eq!(result, out_result);
        assert_eq!(h.to_string(), out);
        if result.is_some() {
            assert_eq!(h, (&u * &g) * u.transpose());
        }
    };
    // d == 0
    test("[]_{0,0}", 0.99, 0.51, None, Some(0), "[]_{0,0}");
    // - leading zero vectors
    // - all vectors are zero
    test("[0]", 0.99, 0.51, None, Some(1), "[0]");
    // - j < z1 + 1
    // - |mu| <= halfplus
    // - Lovász's condition holds
    test("[1, 0; 0, 1]", 0.99, 0.51, None, Some(2), "[1, 0; 0, 1]");
    // - Lovász's condition fails
    // - r_kk <= 0 after the insertion: a zero vector is moved to the front
    test("[1, 0; 0, 0]", 0.99, 0.51, None, Some(2), "[0, 0; 0, 1]");
    // j == z1 + 1
    test(
        "[1, 0, 0; 0, 1, 0; 0, 0, 0]",
        0.99,
        0.51,
        None,
        Some(3),
        "[0, 0, 0; 0, 1, 0; 0, 0, 1]",
    );
    // j > z1 + 1
    test(
        "[1, 0, 0, 0; 0, 1, 0, 0; 0, 0, 1, 0; 0, 0, 0, 1]",
        0.99,
        0.51,
        None,
        Some(4),
        "[1, 0, 0, 0; 0, 1, 0, 0; 0, 0, 1, 0; 0, 0, 0, 1]",
    );
    // X = 1
    test("[1, 1; 1, 1]", 0.99, 0.51, None, Some(2), "[0, 0; 0, 1]");
    // X = -1
    test("[1, -1; -1, 1]", 0.99, 0.51, None, Some(2), "[0, 0; 0, 1]");
    // |X| >= 2 and |X| < MAX_LONG
    test("[1, 2; 2, 4]", 0.99, 0.51, None, Some(2), "[0, 0; 0, 1]");
    // |X| >= MAX_LONG and exponent > 0
    test(
        "[1, 62396291172167317; 62396291172167317, 3893297152041885054084079042978489]",
        0.99,
        0.51,
        None,
        Some(2),
        "[0, 0; 0, 1]",
    );
    // |X| >= MAX_LONG and exponent <= 0
    test(
        "[113078212145816597142323030163712942755099748939884295237104158097518396357, -1018517988\
        167243030283926024986799310498117025978225830924707362778160515922851009315291872, 4326196\
        03375611146892255701006463729162337028708960856463666455639042; -1018517988167243030283926\
        024986799310498117025978225830924707362778160515922851009315291872, 7621456421669889376635\
        513828389592125302178739004954738104546896909677944411915605917500951214722181959419548401\
        25492866439254975918395883532, -1260864198285195590105198303509507020098222963581651650260\
        779598318582980826462350416257936184565691319990362338492434; 4326196033756111468922557010\
        06463729162337028708960856463666455639042, -1260864198285195590105198303509507020098222963\
        581651650260779598318582980826462350416257936184565691319990362338492434, 2085924839775984\
        626145688774196317160770730425526513170217357624822900703198446315383221501557]",
        0.3,
        0.5,
        None,
        Some(3),
        "[113078212145816597142323030163712942755099748939884295237104158097518396357, 43261960337\
        5611146892255701006463729162337028708960856463666455639042, -14817132697506666268421055201\
        423960937201335900818699238275716204792474168; 4326196033756111468922557010064637291623370\
        28708960856463666455639042, 20859248397759846261456887741963171607707304255265131702173576\
        24822900703198446315383221501557, 39814894581429224625817702023319062378067791384399969927\
        7789597086482812879764559718209974835; -14817132697506666268421055201423960937201335900818\
        699238275716204792474168, 3981489458142922462581770202331906237806779138439996992777895970\
        86482812879764559718209974835, 27672569703755258214675483712355832055371100613238445903062\
        17352357643892071878362282340301336268302282549968955344571117689351441]",
    );
    // size reduction stops converging after 20 rounds, the retry fails too, and the run fails
    test(
        "[10907102153642197143410077635185164794308925, 69506512185123854146851, -1400448749001852\
        650344491563779880669822507437070236391926612490, -100841593174425370178744291181757; 6950\
        6512185123854146851, 204413984947144350964418544405408198, -593663796801724112371198850342\
        7122252713724, 133187087847293106826632571123715; -140044874900185265034449156377988066982\
        2507437070236391926612490, -5936637968017241123711988503427122252713724, 17981464471073406\
        9672743005997886309570266082996334185008568979524762664489960703269, 129478463682803591445\
        59389215136438180749515811561571; -100841593174425370178744291181757, 13318708784729310682\
        6632571123715, 12947846368280359144559389215136438180749515811561571, 86778801188239485498\
        091955214]",
        0.75,
        0.5,
        None,
        None,
        "[10, 69506512185123854146851, -1400448749001852650344491563779880669822507437070236391926\
        612490, -100841593174425370178744291181757; 2, 13, -59366379680172411237119885034271222527\
        13724, 133187087847293106826632571123715; 2, -5, 51, 1294784636828035914455938921513643818\
        0749515811561571; -3, 3, 22, 14]",
    );
    // a vector is removed at the end
    test("[2]", 0.99, 0.51, Some("0"), Some(0), "[2]");
    // - the last vector is removed early
    // - kappa >= d after the removal
    test(
        "[3, 0; 0, 2]",
        0.99,
        0.51,
        Some("1"),
        Some(1),
        "[3, 0; 0, 2]",
    );
}

#[test]
#[should_panic]
fn lll_l2_gram_d_fail() {
    let mut g = IntegerMatrix::from_str("[1, 0; 0, 1]").unwrap();
    let mut u = IntegerMatrix::identity(3);
    lll_l2_gram_d(&mut g, Some(&mut u), LllParams::new(0.99, 0.51), None);
}

// Runs the algorithm on the Gram matrix of `a`, tracking the transform, and checks that the output
// is the Gram matrix of the transformed basis and that the transform is unimodular. Returns whether
// the algorithm succeeded and the result is reduced.
fn verify(a: &IntegerMatrix, p: LllParams, bound: Option<&Natural>) -> (bool, bool) {
    let g = a.gram();
    let d = g.height();
    let mut h = g.clone();
    let mut u = IntegerMatrix::identity(d);
    let result = lll_l2_gram_d(&mut h, Some(&mut u), p, bound);
    assert!(h.is_valid());
    assert_eq!((&u).determinant().abs(), 1u32);
    // As in FLINT, a failed reduction may leave the Gram matrix inconsistent with the transform:
    // when a vector is wrongly taken to be zero, its scalar products with the vectors that are
    // later size-reduced are not updated.
    let Some(newd) = result else {
        return (false, false);
    };
    // The output is U G U^T.
    assert_eq!(h, (&u * &g) * u.transpose());
    let reduced = bound.map_or_else(
        || h.is_lll_reduced_gram(p),
        |bound| h.is_lll_reduced_gram_with_removal(p, bound, u64::exact_from(newd)),
    );
    (true, reduced)
}

#[test]
fn lll_l2_gram_d_properties() {
    let mut i = 0;
    let mut successes = 0;
    let mut reduced = 0;
    integer_matrix_gen().test_properties(|a| {
        let p = lll_params_for_index(i);
        let (ok, red) = verify(&a, p, None);
        successes += usize::from(ok);
        reduced += usize::from(red);
        let bound = lll_removal_bound_for_index(i, &a);
        verify(&a, p, Some(&bound));
        i += 1;
    });
    assert!(reduced * 10 >= i * 9);
}
