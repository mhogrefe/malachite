// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::modular::traits::{Mod, ModNeg};
use malachite_base::oracle_row;
use malachite_base::polynomial::Polynomial;
use malachite_base::polynomial::modular::traits::ModDivisibleBy;
use malachite_base::strings::ToDebugString;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::genus_poly::{
    class_poly_genus, class_poly_genus_from_precision,
};
use malachite_nz::natural::factorization::ecpp::hilbert_class_poly::hilbert_class_poly;
use malachite_nz::natural_polynomial::NaturalPolynomial;
use malachite_nz::test_util::generators::ecpp_class_poly_genus_gen;
use std::str::FromStr;

fn genus_string(f: Option<NaturalPolynomial>) -> String {
    f.map_or_else(
        || "None".to_string(),
        |f| f.coefficients_asc().to_debug_string(),
    )
}

#[test]
fn test_class_poly_genus() {
    let test = |d: i64, pstar: &[i64], sqrts: &[&str], n: &str, out: &str| {
        let sqrts: Vec<Natural> = sqrts
            .iter()
            .map(|s| Natural::from_str(s).unwrap())
            .collect();
        let n = Natural::from_str(n).unwrap();
        let f = genus_string(class_poly_genus(d, pstar, &sqrts, &n));
        oracle_row!(
            "flint",
            "ecpp_class_poly_genus",
            "ecpp_class_poly_genus({d}, {pstar:?}, {sqrts:?}, {n}) = {f}"
        );
        assert_eq!(f, out);
    };
    // - a genus character -1
    // - a genus character 1
    // - chi_gamma(S) = -1
    // - chi_gamma(S) = 1
    // - i in S
    // - i not in S
    // - identified
    // - p_i does not divide a in form_genus
    // - p_i^* < 0 in b_S
    // - p_i^* < 0 in sqrt(D)
    // - p_i^* > 0 in sqrt(D)
    // - p_i^* odd in form_genus
    test(
        -15,
        &[-3, 5],
        &["1987675719977213857", "5481786286731738705"],
        "18446744073709551709",
        "[9056833960992877857, 1]",
    );
    // - p_i divides a in form_genus
    // - p_i^* > 0 in b_S
    // - |p_i^*| = 4 or 8 in form_genus
    test(
        -20,
        &[5, -4],
        &["7562574061564804959", "4741036151112220792"],
        "18446744073709551629",
        "[4853180792094084468, 1]",
    );
    test(
        -24,
        &[-3, 8],
        &["7486075605942345464", "6832148284705472542"],
        "18446744073709551697",
        "[648518383634685201, 1]",
    );
    test(
        -35,
        &[5, -7],
        &["7562574061564804959", "6494187761904104278"],
        "18446744073709551629",
        "[5109266935179139003, 1]",
    );
    test(
        -40,
        &[5, -8],
        &["5829035662789357311", "12002895712448039108"],
        "18446744073709552009",
        "[1950336325335721585, 1]",
    );
    test(
        -51,
        &[-3, 17],
        &["3725742441669018676", "1338388532296445747"],
        "18446744073709551667",
        "[13567639169895974377, 1]",
    );
    test(
        -52,
        &[13, -4],
        &["5992637689064912595", "4741036151112220792"],
        "18446744073709551629",
        "[13336994994523805559, 1]",
    );
    test(
        -84,
        &[-3, -7, -4],
        &["1987675719977213857", "6575196051433774605", "14680455459256933550"],
        "18446744073709551709",
        "[5874530664502522685, 1]",
    );
    test(
        -12331,
        &[-11, -19, -59],
        &["111560907515973979875", "45210974508115306621164", "33623931084939401404115"],
        "102400108754985355905397",
        "[32018714588824554725475, 77002776277577712631730, 1104757077839390454157, \
        17081472271898661377325, 86763805161764601547872, 1]",
    );
    test(
        -1419,
        &[-3, -11, -43],
        &["11108222768396460721643717", "6441849174420894180828173", "1508281932429709605154274"],
        "22573972399363156848955591",
        "[716331560295527870333515, 7443281188487837459892027, 8344914464580426157197805, 1]",
    );
    test(
        -13668,
        &[-3, 17, -67, -4],
        &[
            "31370135298019739393675081",
            "5400383762433740464809917",
            "21085241653796111272540271",
            "55449203338517437291019548",
        ],
        "64417965353046145956650281",
        "[19728915719541310541254642, 1162144328466457170067385, 608418744416565478279694, 1]",
    );
    test(
        -1239,
        &[-3, -7, -59],
        &["38912811115284551161", "841184371530746572", "15860065186751654189"],
        "144163838101289794351",
        "[141617525706883968049, 33928121987438855244, 10827517694183212494, 70553593516115270903, \
        25478615403258076708, 55239400807364626684, 123355719267665158701, 93905070472251266926, \
        1]",
    );
    test(
        -19947,
        &[-3, 61, 109],
        &["34608904744513152112", "31019504325076487113", "32787158493731803593"],
        "76212905845329647701",
        "[3655032100335779688, 41191876310706832612, 6304550426064094886, 954245128269404077, 1]",
    );
    test(
        -564,
        &[-3, -47, -4],
        &["7726426239246348898261659", "5590677878191845453332580", "18126231052592448410653164"],
        "19679939858740594546826701",
        "[17096373827330259023749005, 2411920997198856324706975, 1]",
    );
    test(
        -5959,
        &[-59, 101],
        &["22", "61"],
        "181",
        "[56, 109, 121, 79, 14, 57, 177, 117, 173, 10, 108, 161, 160, 10, 130, 42, 40, 34, 55, 76, \
        134, 1]",
    );
    test(
        -9047,
        &[-83, 109],
        &["1", "2"],
        "7",
        "[1, 6, 2, 2, 0, 2, 4, 5, 0, 4, 3, 0, 3, 5, 2, 6, 0, 0, 4, 3, 4, 0, 5, 5, 6, 4, 4, 3, 5, \
        2, 1, 1, 3, 5, 3, 1, 2, 3, 0, 5, 5, 4, 0, 4, 1]",
    );
    test(
        -703,
        &[-19, 37],
        &["197", "83"],
        "571",
        "[42, 60, 201, 186, 69, 344, 500, 1]",
    );
    test(-435, &[-3, 5, 29], &["31", "103", "92"], "241", "[72, 1]");
    test(
        -6132,
        &[-3, -7, 73, -4],
        &[
            "1313958420421079010121816",
            "1290496513737070558701350",
            "962014537696319736146167",
            "2440660207407873337264282",
        ],
        "3610907738975701633296277",
        "[2583508117984374902712262, 1815130531004091099462609, 2360795200694736519869620, 1]",
    );
    test(
        -707,
        &[-7, 101],
        &["16833983954243184164361533933", "90715043042547058360347942966"],
        "192716647117012016208384620657",
        "[189121539948716454720056626810, 113119277064838023863194926718, \
        47070177855387413364562872144, 1]",
    );
}

#[test]
fn test_class_poly_genus_one_character() {
    // with a single genus character there is only one genus, and no factor to take
    // - g < 2
    let n = Natural::from(31u32);
    assert_eq!(
        class_poly_genus(-23, &[-23], &[Natural::from(4u32)], &n),
        None
    );
}

#[test]
fn test_class_poly_genus_from_precision() {
    // too low a starting precision: some kappa_S is not identified, and the precision is raised
    let test = |d: i64, pstar: &[i64], sqrts: &[&str], n: &str, p: u64| {
        let sqrts: Vec<Natural> = sqrts
            .iter()
            .map(|s| Natural::from_str(s).unwrap())
            .collect();
        let n = Natural::from_str(n).unwrap();
        assert_eq!(
            class_poly_genus_from_precision(d, pstar, &sqrts, &n, Some(p)),
            class_poly_genus(d, pstar, &sqrts, &n)
        );
    };
    // - U not identified
    // - precision raised
    test(-5959, &[-59, 101], &["22", "61"], "181", 32);
    test(-703, &[-19, 37], &["197", "83"], "571", 32);
    test(-9047, &[-83, 109], &["571", "1277"], "9059", 40);
    // - V not identified
    test(-435, &[-3, 5, 29], &["31", "103", "92"], "241", 32);
}

#[test]
fn class_poly_genus_properties() {
    ecpp_class_poly_genus_gen().test_properties_with_limit(200, |(d, pstar, sqrts, n)| {
        let f = class_poly_genus(d, &pstar, &sqrts, &n).unwrap();
        let h = hilbert_class_poly(d).mod_op(&n);
        // monic, of degree h / 2^{g-1}, and a factor of H_D modulo n
        assert_eq!(*f.coefficients_asc().last().unwrap(), 1u32);
        assert_eq!(
            f.degree().unwrap() << (pstar.len() - 1),
            h.degree().unwrap()
        );
        assert!(h.clone().mod_divisible_by(&f, &n));
        // the other choice of the square roots gives another factor of H_D
        let neg: Vec<Natural> = sqrts.iter().map(|s| s.mod_neg(&n)).collect();
        let f_neg = class_poly_genus(d, &pstar, &neg, &n).unwrap();
        assert!(h.mod_divisible_by(&f_neg, &n));
    });
}
