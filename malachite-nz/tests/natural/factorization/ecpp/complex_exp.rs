// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::Zero;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::natural::factorization::ecpp::fixed::{complex_one, complex_set_prec};
use malachite_nz::natural::factorization::ecpp::fixed_exp::{
    complex_exp, complex_exp_split, exp_i,
};
use malachite_nz::test_util::generators::ecpp_complex_exp_gen;
use malachite_nz::test_util::natural::factorization::ecpp::complex_ulp_distance;
use std::str::FromStr;

#[test]
fn test_complex_exp() {
    let test = |zr: &str, zi: &str, p: u64, out_r: &str, out_i: &str| {
        let z = GaussianInteger {
            real: Integer::from_str(zr).unwrap(),
            imaginary: Integer::from_str(zi).unwrap(),
        };
        let e = complex_exp(&z, p);
        oracle_row!(
            "flint",
            "ecpp_complex_exp",
            "ecpp_complex_exp({zr}, {zi}, {p}) = ({}, {})",
            e.real,
            e.imaginary
        );
        assert_eq!(e.real.to_string(), out_r);
        assert_eq!(e.imaginary.to_string(), out_i);
    };
    // - z.real <= 0
    // - s > 0
    // - a Horner step in exp_taylor
    // - a full top block in exp_taylor
    // - an even power in exp_taylor
    // - an odd power in exp_taylor
    test("0", "-3", 1, "0", "-2");
    // - z.real > 0
    // - s == 0
    test("1", "0", 64, "18446744073709551617", "0");
    test("0", "-12288", 16, "64387", "-12216");
    test(
        "0",
        "-3458764513820540928",
        64,
        "18123433766028369197",
        "-3438533909869324843",
    );
    test(
        "0",
        "-301300883298560676664117892313967987972913061334273656619008",
        200,
        "1578773744291581731484121196518107546389388155591310475233691",
        "-299538549142590142473097713349627306256958138728384902919980",
    );
    test("0", "-7", 1, "-2", "1");
    test("0", "-28672", 16, "59363", "-27766");
    test(
        "0",
        "-8070450532247928832",
        64,
        "16709313196622412567",
        "-7815447486748187218",
    );
    test(
        "0",
        "-703035394363308245549608415399258638603463809779971865444352",
        200,
        "1455586468907506426279717521276575915406353659198456431838787",
        "-680821496150265086061691307488863447453599581727493338478135",
    );
    test("1", "-2", 1, "2", "-3");
    test("4096", "-8192", 16, "69218", "-8698");
    test(
        "1152921504606846976",
        "-2305843009213693952",
        64,
        "19483246680747045107",
        "-2448170022596237054",
    );
    test(
        "100433627766186892221372630771322662657637687111424552206336",
        "-200867255532373784442745261542645325315275374222849104412672",
        200,
        "1697230155732255338990828434639213080491943702977631152583281",
        "-213265687017967346240828632362543464923332636375061566400372",
    );
    test("-1", "-2", 1, "1", "-1");
    test("-4096", "-8192", 16, "61085", "-7676");
    test(
        "-1152921504606846976",
        "-2305843009213693952",
        64,
        "17193904848050866795",
        "-2160502461941638137",
    );
    test(
        "-100433627766186892221372630771322662657637687111424552206336",
        "-200867255532373784442745261542645325315275374222849104412672",
        200,
        "1497800355406885824777107341190850525384588499798431287867976",
        "-188206308220931941614219233093557672000888373078975622528141",
    );
    // - a partial top block in exp_taylor
    test(
        "-36183116260148470242218229743737151464533895628007679490598683312875",
        "76248921190380068414968208938728116508971026641747375782378217490585",
        215,
        "0",
        "0",
    );
    test(
        "-10531529277415602697573533441708778434502199",
        "-6302009018045415906448258720047348564428684",
        135,
        "0",
        "0",
    );
    test(
        "139672035898453862746530839",
        "-5971589376496622672975088903",
        82,
        "-16394873370198815577705049676024661719",
        "4183272654655646334714885377845300638",
    );
    test(
        "-271102675027070113175014574722240115966537008918821165669",
        "-117539900503449816084152431600337983056739174554068943887",
        179,
        "0",
        "0",
    );
    test(
        "-5845722399034061807317411566034470644533087706809107407935827031209",
        "5224893987833733387354458460556136063710698818144468184756268046686",
        212,
        "0",
        "0",
    );
    test("-99965", "639091", 9, "0", "0");
    test(
        "-836794318459372811303328228368205758672859665433689172633427632302148",
        "573080194958573973259168486656484145766954790361158836886640153659305",
        219,
        "0",
        "0",
    );
    test(
        "-779306211665531110913496722032767823031956276630321249423642807098167",
        "916264231716290512715982289524961269357662152187126757038855632254217",
        219,
        "0",
        "0",
    );
}

#[test]
fn complex_exp_properties() {
    ecpp_complex_exp_gen().test_properties(|(z, p)| {
        let e = complex_exp(&z, p);
        // exp(conj(z)) = conj(exp(z)), exactly, since the computation is symmetric
        assert_eq!(complex_exp(&(&z).conjugate(), p), (&e).conjugate());
        // more precision, rounded, agrees to within one unit
        let e_more = complex_set_prec(&complex_exp(&(&z << 20u32), p + 20), p + 20, p);
        assert!(complex_ulp_distance(&e, &e_more) <= 1u32);
    });

    for p in [0, 1, 10, 100, 1000] {
        assert_eq!(complex_exp(&GaussianInteger::ZERO, p), complex_one(p));
    }
}

#[test]
fn complex_exp_split_properties() {
    // the split exponential agrees with the general one to within the rounding of each
    ecpp_complex_exp_gen().test_properties(|(z, p)| {
        if z.real.significant_bits() > p + 60 || z.imaginary.significant_bits() > p + 60 {
            return;
        }
        let e = complex_exp_split(&z, p);
        assert!(complex_ulp_distance(&e, &complex_exp(&z, p)) <= 2u32);
        if z.real == 0u32 {
            assert!(complex_ulp_distance(&exp_i(&z.imaginary, p), &complex_exp(&z, p)) <= 2u32);
        }
    });
}
