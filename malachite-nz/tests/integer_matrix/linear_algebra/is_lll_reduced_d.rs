// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::matrix::Matrix;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::linear_algebra::lll::LllParams;
use malachite_base::num::linear_algebra::traits::{IsLllReduced, LllReduce};
use malachite_nz::integer::Integer;
use malachite_nz::integer_matrix::IntegerMatrix;
use malachite_nz::integer_matrix::linear_algebra::is_lll_reduced_d::{
    is_lll_reduced_d, is_lll_reduced_d_with_removal,
};
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::integer_matrix_gen;
use malachite_nz::test_util::integer_matrix::lll::{
    is_lll_reduced_naive, is_lll_reduced_with_removal_naive, lll_params_for_index,
    lll_removal_bound_for_index,
};

#[test]
fn test_is_lll_reduced_d() {
    let test = |s, delta, eta, out: bool| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let result = is_lll_reduced_d(&a, p);
        assert_eq!(result, out);
        // The certificate never accepts a basis that is not reduced.
        assert!(!result || a.is_lll_reduced(p));
    };
    test("[]_{0,0}", 0.99, 0.51, true);
    test("[]_{0,3}", 0.99, 0.51, true);
    test("[]_{2,0}", 0.99, 0.51, true);
    test("[0]", 0.99, 0.51, true);
    test("[5]", 0.99, 0.51, true);
    test("[-5]", 0.99, 0.51, true);
    test("[0, 0]", 0.99, 0.51, true);
    test("[1, 0; 0, 1]", 0.99, 0.51, true);
    test("[1, 1, 1; -1, 0, 2; 3, 5, 6]", 0.99, 0.51, false);
    test("[0, 1, 0; 1, 0, 1; -1, 0, 2]", 0.99, 0.51, true);
    test("[1, 1, 1; -1, 0, 2; 3, 5, 6]", 0.75, 0.5, false);
    test("[0, 1, 0; 1, 0, 1; -1, 0, 2]", 0.75, 0.5, false);
    test("[1, 1, 1; -1, 0, 2; 3, 5, 6]", 0.3, 0.5, false);
    test("[0, 1, 0; 1, 0, 1; -1, 0, 2]", 0.3, 0.5, false);
    test("[2, 4; 3, 6; 1, 1]", 0.99, 0.51, false);
    test("[0, 0; 0, -1; 1, 0]", 0.99, 0.51, true);
    test("[1, 2; 2, 4]", 0.99, 0.51, false);
    test("[0, 0; 1, 2]", 0.99, 0.51, true);
    test("[0, 0; 1, 2; 2, 4]", 0.99, 0.51, false);
    test("[0, 0; 0, 0; 1, 2]", 0.99, 0.51, true);
    test("[0, 0; 3, 4]", 0.99, 0.51, true);
    test(
        "[1, 0, 0, 1000; 0, 1, 0, 2001; 0, 0, 1, 2999]",
        0.99,
        0.51,
        false,
    );
    test(
        "[-2, 1, 0, 1; -1, -1, 1, -2; -23, -390, 268, 342]",
        0.99,
        0.51,
        true,
    );
    test(
        "[105, 821, 404, 328; 881, 667, 644, 927; 181, 483, 87, 500; 893, 834, 732, 441]",
        0.99,
        0.51,
        false,
    );
    test(
        "[88, -171, -229, -314; 269, 312, -142, 186; 76, -338, -317, 172; 519, -299, 470, -73]",
        0.99,
        0.51,
        true,
    );
    test(
        "[105, 821, 404, 328; 881, 667, 644, 927; 181, 483, 87, 500; 893, 834, 732, 441]",
        0.999,
        0.999,
        false,
    );
    test(
        "[-88, 171, 229, 314; 269, 312, -142, 186; -76, 338, 317, -172; 519, -299, 470, -73]",
        0.999,
        0.999,
        true,
    );
    test(
        "[1, 0, 0, 0, 0, 1606938044258990275541962092341162602522202993782792835301376; 0, 1, 0, 0\
        , 0, 5055851913356297305383607878687208053164967976338811155657377; 0, 0, 1, 0, 0, 159070\
        46734695866082992627950332441003511671887866875700282319; 0, 0, 0, 1, 0, 5004777437237539\
        7580735786714084167110443875739135769222773587; 0, 0, 0, 0, 1, 15746352930269967055438431\
        7410983247432594515884885964167521792]",
        0.99,
        0.51,
        false,
    );
    test(
        "[1, 0, -10, 0, 1, -22; 483527164887943, -403230227828664, 92454798845091, -53695572913528\
        5, 169337183117384, -12349256383898; 797375338449888, -851035622759535, 134394034451802, \
        1029336291168363, -321550174507354, -39459780935256; 990863403284409, 1926155120637962, 2\
        15477904826051, -312354969153605, 5553303487479, -52652833704040; 1024240047156867, 94084\
        5020841032, -2044443654536491, -583365908854446, 351284916513542, 991816432228889]",
        0.99,
        0.51,
        true,
    );
    // - a zero row after a nonzero one
    test("[1, 0; 0, 0]", 0.99, 0.51, false);
    // - one nonzero row after zero rows
    test("[0, 0; 0, 0; 3, 4]", 0.99, 0.51, true);
    // - |mu| = eta exactly is allowed
    test("[2, 0; 1, 2]", 0.75, 0.5, true);
    // - |mu| > eta
    test("[2, 0; 3, 2]", 0.75, 0.5, false);
    // - Lovász's condition with equality: mu = 1/2, B_1 = 2 = (3/4 - 1/4) 4
    test("[2, 0, 0; 1, 1, 1]", 0.75, 0.5, false);
    // - Lovász's condition fails
    test("[2, 0, 0; 1, 1, 1]", 0.99, 0.51, false);
    let test_reduced = |s, out: bool| {
        let p = LllParams::default();
        let a = IntegerMatrix::from_str(s).unwrap();
        assert!(!is_lll_reduced_d(&a, p) || a.is_lll_reduced(p));
        let a = a.lll_reduce(p);
        let result = is_lll_reduced_d(&a, p);
        assert_eq!(result, out);
        assert!(a.is_lll_reduced(p));
    };
    // - 3x3 80-bit elements
    test_reduced(
        "[-907712714086404270591212, 191393760680218040422766, 1080971907968013306289148; -1033192\
        972012128826808558, 695054836658160708636938, 379576958574614596466903; -9968741809801422\
        55296683, 1192479375923935106639607, -417811506344951233148995]",
        true,
    );
    // - 3x4 300-bit elements
    test_reduced(
        "[-145853103897253849141907284730623737766033170354796074423994931944481113798297654092488\
        0719, 14927250687277706377875162580583113121508721476376424799565907720864954357487974959\
        27910203, 1244023175245596082608318790151825130675046183057838451725524758904016705851801\
        269061061108, -33139228421158563231982765876084737013958804257997401983865663805556073793\
        2669494075797394; -9088437323562551439077721880982804127423294510936791849729870341008587\
        45811286226197968423, 1387114594460273278249716921953374695347191504123937311515204964035\
        678154155922266171717753, -19035596119378904442795693956134120534446361302984969428099931\
        43520931053677243961855765101, 1672370784723901844778871886373113202068679012862210091455\
        042122784863262768298855300348999; -95724166344355008027124029610908084080928439904276845\
        1219227544213032125407875953302394756, -1834111441633421443346758508583228546869781629747\
        679289390496853888646677240136446075094034, 366584744178760460426238296251858615945263842\
        053343940884672433571794768613967760313633230, 187687362555151603887916508965393804678043\
        788328526712510361630930024691303466511587558198]",
        true,
    );
    // - 2x3 1100-bit elements
    test_reduced(
        "[-101498705321809782223202757649506337636241218915544486942837408229675736447205519684095\
        27558333855964400552478122848106465919644382686933169873435729531764444081501163223885830\
        47581592321172122595790617247272660054318629382185870369526855269456049861882093793887664\
        6047894222457743790898580363811719451438357807433129259889593112148, -1281861387410678514\
        74948731062614865205617079917907530808263049100372324748428364277287496510258789355387487\
        04491328054851617987259633759613179368209804712104143080785558388765630930463600303643045\
        24765913784285421459768306136542682859219429919436626616946997243442231291574099912001455\
        6384307553579567336675961633340805561936672360, -1527184486483638372810748939049391766179\
        96198399574859454029092485740975593180964234703369814349433658904239679297370872037952095\
        07019318249192670374335141844996246453086751832879890444139078266233261278370026208962639\
        32481291834480855633429440180076371383236722933517968671554576654435170445856513103256447\
        09027420919033233493304; 1346019591359281254987744455571123290333604227615863743928893721\
        50577204443817629183032901468834766308203690487579725039574816250507880732547993393806362\
        51620868384352720105827843371776854973459113010117836328255602570005471989032665013718569\
        99020825281900265152095573951165367945024313982851716660757789902165026488919653638531501\
        4, -3914444684806469154754278932681004732410452427243732066901962718921856260971672218038\
        62300414651201524297970524530306212438804825101197745358190095467512564375393373038543023\
        43831384007727068051458624820476802108160531109386899315109492349387132027128172948273049\
        58949410625425441256472431471181373526206679099047138854309246861815, 1191845891441163594\
        85598597385657110795759650256791383058631355222292377922063466639354123340561956172685021\
        53030649739384647353706620100562189630642155394840597408030113755422858866043168227169863\
        95004223566505518356955012593030932870940869961618273926496991851585710929868170695191333\
        4652502125925717275993190479323983089827167204]",
        true,
    );
}

#[test]
fn is_lll_reduced_d_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        let p = lll_params_for_index(i);
        let certified = is_lll_reduced_d(&a, p);
        assert!(!certified || is_lll_reduced_naive(&a, p));
        let b = (&a).lll_reduce(p);
        assert!(!is_lll_reduced_d(&b, p) || is_lll_reduced_naive(&b, p));
        // Adding a zero row at the top changes nothing.
        let mut elements = vec![Integer::ZERO; usize::try_from(a.width()).unwrap()];
        elements.extend(a.elements_ref().iter().cloned());
        let c = IntegerMatrix::from_owned_elements(a.height() + 1, a.width(), elements);
        assert_eq!(is_lll_reduced_d(&c, p), certified);
        i += 1;
    });
}

#[test]
fn test_is_lll_reduced_d_with_removal() {
    let test = |s, delta, eta, bound, newd, out: &str| {
        let a = IntegerMatrix::from_str(s).unwrap();
        let p = LllParams::new(delta, eta);
        let bound = Natural::from_str(bound).unwrap();
        let result = is_lll_reduced_d_with_removal(&a, p, &bound, newd);
        if let Some(k) = result {
            assert!(k <= newd);
            assert!(is_lll_reduced_with_removal_naive(&a, p, &bound, k));
        }
        assert_eq!(format!("{result:?}"), out);
    };
    // - fewer than two nonzero rows
    test("[0, 0; 3, 4]", 0.99, 0.51, "0", 1, "None");
    // - newd below the number of zero rows
    test("[0, 0; 1, 0; 0, 5]", 0.99, 0.51, "0", 0, "None");
    // - newd above the height
    test("[1, 0; 0, 5]", 0.99, 0.51, "0", 3, "None");
    // - a removed row is not certified to be longer than the bound
    test("[51, -3; -1, 1702]", 0.99, 0.51, "4096", 0, "None");
    // - the number of rows kept is lowered
    test("[51, -3; -1, 1702]", 0.99, 0.51, "0", 1, "Some(0)");
    test("[1, 0; 0, 5]", 0.99, 0.51, "24", 1, "Some(1)");
    test("[1, 0; 0, 5]", 0.99, 0.51, "0", 0, "Some(0)");
    // - the last kept row is not certified to be at most the bound
    test("[1, 0; 0, 5]", 0.99, 0.51, "25", 2, "None");
    test("[0, 0; 1, 0; 0, 5]", 0.99, 0.51, "25", 3, "None");
}

#[test]
fn is_lll_reduced_d_with_removal_properties() {
    let mut i = 0;
    integer_matrix_gen().test_properties(|a| {
        let p = lll_params_for_index(i);
        let bound = lll_removal_bound_for_index(i, &a);
        let b = (&a).lll_reduce(p);
        for m in [&a, &b] {
            for newd in 0..=m.height() {
                // The certificate never accepts a matrix that is not reduced with removal.
                if let Some(k) = is_lll_reduced_d_with_removal(m, p, &bound, newd) {
                    assert!(k <= newd);
                    assert!(is_lll_reduced_with_removal_naive(m, p, &bound, k));
                }
            }
        }
        i += 1;
    });
}
