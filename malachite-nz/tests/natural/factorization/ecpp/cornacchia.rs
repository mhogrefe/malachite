// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Square;
use malachite_base::num::factorization::traits::IsPrime;
use malachite_base::oracle_row;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::cornacchia::cornacchia;
use malachite_nz::test_util::generators::ecpp_cornacchia_gen;
use malachite_nz::test_util::natural::factorization::ecpp::{
    cornacchia_solvable_naive, exhaustive_cornacchia_inputs,
};
use std::str::FromStr;

#[test]
fn test_cornacchia() {
    let test = |n, d: i64, sqrt_d, out: Option<(&str, &str)>| {
        let n = Natural::from_str(n).unwrap();
        let sqrt_d = Natural::from_str(sqrt_d).unwrap();
        let result = cornacchia(&n, d, &sqrt_d);
        oracle_row!(
            "flint",
            "ecpp_cornacchia",
            "ecpp_cornacchia({n}, {d}, {sqrt_d}) = {result:?}"
        );
        assert_eq!(
            result.map(|(t, v)| (t.to_string(), v.to_string())),
            out.map(|(t, v)| (t.to_string(), v.to_string()))
        );
    };
    // - x0.odd() != d.unsigned_abs().odd()
    // - b <= l
    // - b_squared < four_n
    // - (&r).divisible_by(&abs_d)
    // - r.checked_sqrt() is Some
    test("3", -8, "1", Some(("2", "1")));
    // - x0.odd() == d.unsigned_abs().odd()
    test("3", -8, "2", Some(("2", "1")));
    test("3", -11, "1", Some(("1", "1")));
    test("3", -11, "2", Some(("1", "1")));
    test("5", -4, "1", Some(("4", "1")));
    test("5", -4, "4", Some(("4", "1")));
    test("5", -11, "2", Some(("3", "1")));
    test("5", -11, "3", Some(("3", "1")));
    // - b > l
    test(
        "10545354740341",
        -4,
        "3663467144151",
        Some(("6351950", "677154")),
    );
    test(
        "34778585989825",
        -4,
        "25097475649514",
        Some(("11794674", "1516")),
    );
    test(
        "232218773568224728404953277252428903111478789727",
        -3,
        "125566840809803152905364543382476229034085033239",
        Some(("963781663175274835348829", "463198266583")),
    );
    test(
        "109258681508121999525347915506425992961647697014831327805777694661328841",
        -4,
        "7553687020037313693667652634973114314111060773463064898322859989665282",
        Some(("661086020146007926532823479927233670", "146242170003577704")),
    );
    // - !(&r).divisible_by(&abs_d)
    test("264283", -1652, "116042", None);
    test(
        "8017601427460005033634101613",
        -259,
        "859915623657626654273357972",
        None,
    );
    test(
        "49669016360592579924218593",
        -4,
        "23968248979087048120785379",
        Some(("11432189642386", "4122532759812")),
    );
    test(
        "1435978863721",
        -4,
        "46520073670",
        Some(("2048520", "621989")),
    );
    test("21401", -1327, "16054", Some(("26", "8")));
    test(
        "51324405948247",
        -3,
        "8023688665874",
        Some(("12733405", "3792889")),
    );
    test(
        "1253535034890583",
        -3,
        "821784509303398",
        Some(("70810588", "15986")),
    );
    // - r.checked_sqrt() is None
    test(
        "101113661225207068062093744151",
        -3,
        "60837662300556689693341729373",
        None,
    );
    test(
        "472673485843356668599",
        -1535,
        "172437247954992890306",
        None,
    );
    test(
        "109564796149429505742842671804313091463759",
        -1595,
        "59628714335228694617129159745547816250076",
        Some(("662011468630051771631", "36003546705")),
    );
    test(
        "15120493794597900561787895",
        -1887,
        "3647106213100100580985925",
        None,
    );
    test(
        "61146170518458256322217912864374091499621",
        -4,
        "29934163122263742728613860181670383343511",
        Some(("494555034423705998622", "9090543070")),
    );
    test(
        "321610903896114269629651809377873633508037253",
        -4,
        "37705957294037416714002140640176436290354344",
        Some(("33735437128273449589436", "6090235983703059828223")),
    );
    test(
        "4842487056235115153999989",
        -4,
        "1250990775328038480525328",
        Some(("4112743009934", "783468754830")),
    );
    test(
        "2958725569311430667663322093456068037627610183049819",
        -1512,
        "566743424854738477460813319449795082144193858872630",
        None,
    );
    test(
        "60863290350435026821518953191661802589",
        -1524,
        "3661352871455550308939456173610622981",
        None,
    );
    test(
        "43799466901925225354460232291750039002389744477311224725685534637471185108067",
        -3,
        "4754630680634741909884194116373752505241888206053572357744408233440358979592",
        None,
    );
    test(
        "81976184640509189492976306532173175792933899557281989973782836306898432823714913821",
        -4,
        "28271973358334569370040784906982450202439448157415219097211579591006323212795821154",
        Some((
            "442122426178979412696527214662162907356372",
            "181956381333308600211034558481646048961365",
        )),
    );
    test(
        "124639303311149702787052300516199767377787124249888193079132854873829050421037",
        -3,
        "95252845906492492361570349669448111159210775278860461708444933326377737094282",
        None,
    );
    test(
        "14396706006316008730999564932057383526510686600431689381223001693750461562256739312134200\
        17765830719396828212992593",
        -4,
        "93183386908372435057880823260350664309302675194954141110702645870273270847267217295823497\
        2653980451501755522871608",
        Some((
            "2399725484826629808736178994574477241369506746600166021864",
            "280666844976787195191715238687",
        )),
    );
    // - b_squared >= four_n (only when n is a square, with b = 2 sqrt(n))
    test("81", -4, "9", None);
}

#[test]
fn cornacchia_properties() {
    ecpp_cornacchia_gen().test_properties(|(n, d, sqrt_d)| {
        let result = cornacchia(&n, d, &sqrt_d);
        if let Some((t, v)) = result {
            // a solution is a solution
            assert_eq!(
                (&t).square() + Natural::from(d.unsigned_abs()) * (&v).square(),
                &n << 2u32
            );
        }
    });

    // For a prime n and a square root of d modulo n, Cornacchia finds a solution exactly when
    // there is one.
    for (n, d, sqrt_d) in exhaustive_cornacchia_inputs().take(20000) {
        let n_64 = u64::try_from(&n).unwrap();
        if n_64.is_prime() {
            assert_eq!(
                cornacchia(&n, d, &sqrt_d).is_some(),
                cornacchia_solvable_naive(n_64, d.unsigned_abs())
            );
        }
    }
}
