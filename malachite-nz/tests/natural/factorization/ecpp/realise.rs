// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::oracle_row;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::candidate::EcppSearch;
use malachite_nz::natural::factorization::ecpp::realise::realise;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_realise_gen;
use malachite_nz::test_util::natural::factorization::ecpp::candidate_from_string;
use std::str::FromStr;

#[test]
fn test_realise() {
    // values from the demo, checked against FLINT by the oracle; Found(a, b, x, y) for a step,
    // whose n, D, m, and q are those of the input
    let test = |c: &str, n: &str, seed: u64, out: &str| {
        let c = candidate_from_string(c);
        let n = Natural::from_str(n).unwrap();
        let result = match realise(&n, &c, &mut EcppRng::new(seed)) {
            EcppSearch::Found(s) => {
                assert!(s.verify());
                assert_eq!((&s.n, s.d, &s.m, &s.q), (&n, c.d, &c.m, &c.q));
                format!("Found({}, {}, {}, {})", s.a, s.b, s.x, s.y)
            }
            EcppSearch::NotFound => "NotFound".to_string(),
            EcppSearch::Composite => "Composite".to_string(),
        };
        oracle_row!(
            "flint",
            "ecpp_realise",
            "ecpp_realise({}, {n}, {seed}) = {result}",
            malachite_nz::test_util::natural::factorization::ecpp::candidate_string(&c)
        );
        assert_eq!(result, out);
    };
    // - D = -3: six twists
    test(
        "-3, 1, 1, false, -3, [-3], [4294967356], 18446744580515696028, 4644195513724999",
        "18446744589105630739",
        0,
        "Found(0, 1, 5932802465273571364, 35613965448704744)",
    );
    // - D = -4: four twists
    test(
        "-4, 1, 1, false, -4, [-4], [18446744163903864946], 18446744176788766868, \
        4611686044197191717",
        "18446744168198832253",
        0,
        "Found(1, 0, 1900383378846508768, 2161273456543768976)",
    );
    // - the genus factor
    test(
        "-4187, 14, 7, false, -16748, [53, -79], [1107009376, 1021981853], 2343291568, 932839",
        "2343388381",
        10921412814240965902,
        "Found(1729255869, 1152837246, 1010234987, 456343089)",
    );
    // - the genus factor, for h > 4 o + 8
    test(
        "-11640, 40, 5, false, -11640, [-3, 5, 97, 8], [4491, 42429, 28891, 97596], 128604, 1531",
        "129289",
        6894603392334140824,
        "Found(114959, 74024, 14920, 15737)",
    );
    // - h = 1, two twists
    test(
        "-8, 1, 1, false, -8, [-8], [457706798746428], 656046464470914, 9940097946529",
        "656046413244107",
        14854244767023161824,
        "Found(287857099688737, 629269008621896, 152871542794181, 231388829304359)",
    );
    // - the class field tower on 4D (odd D, v even)
    test(
        "-103, 5, 5, true, -412, [-103], [44297784], 88623808, 15217",
        "88604981",
        6992471143084970206,
        "Found(57072158, 24095746, 73749268, 35388222)",
    );
    // - the class field tower
    test(
        "-3160, 16, 4, true, -3160, [5, -79, 8], [3932, 3540, 7538], 21104, 1319",
        "20921",
        14979075660750927223,
        "Found(12802, 1561, 3950, 7474)",
    );
    // - D = -3, a later twist
    test(
        "-3, 1, 1, false, -3, [-3], [4294967356], 18446744597695565452, 286154352397",
        "18446744589105630739",
        0,
        "Found(0, 9683954049422044429, 8340292819950368320, 6262376607522500215)",
    );
    // - D = -4, a later twist
    test(
        "-4, 1, 1, false, -4, [-4], [18446744163903864946], 18446744168198832258, 1629283180374389",
        "18446744168198832253",
        0,
        "Found(14937434937956811879, 0, 5761547957232984688, 7170348354989630264)",
    );
    // - no root of the class polynomial
    test(
        "-23, 3, 3, false, -23, [-23], [1], 7, 7",
        "29",
        0,
        "NotFound",
    );
    // - no twist has order m
    test(
        "-3, 1, 1, false, -3, [-3], [954474], 18446744597695565452, 286154352397",
        "1000003",
        0,
        "NotFound",
    );
}

#[test]
fn test_realise_not_checked() {
    // inputs for which FLINT would abort or not terminate; not checked against it
    let test = |c: &str, n: &str, seed: u64, out: &str| {
        let c = candidate_from_string(c);
        let n = Natural::from_str(n).unwrap();
        let result = match realise(&n, &c, &mut EcppRng::new(seed)) {
            EcppSearch::Found(s) => format!("Found({}, {}, {}, {})", s.a, s.b, s.x, s.y),
            EcppSearch::NotFound => "NotFound".to_string(),
            EcppSearch::Composite => "Composite".to_string(),
        };
        assert_eq!(result, out);
    };
    // - j = 1728 modulo n: 1728 - j is not invertible (FLINT aborts)
    test("-8, 1, 1, false, -8, [-8], [1], 7, 7", "7", 0, "NotFound");
    // - no non-residue for the twists: n = p^2 (FLINT does not terminate)
    test(
        "-3, 1, 1, false, -3, [-3], [4294967356], 18446744597695565452, 286154352397",
        "1000006000009",
        0,
        "NotFound",
    );
    // - n composite, found by find_point
    test(
        "-4, 1, 1, false, -4, [-4], [1], 100, 100",
        "11009",
        0,
        "Composite",
    );
}

#[test]
fn realise_properties() {
    ecpp_realise_gen().test_properties_with_limit(60, |(c, n, seed)| {
        match realise(&n, &c, &mut EcppRng::new(seed)) {
            EcppSearch::Found(s) => {
                assert!(s.verify());
                assert_eq!(s.n, n);
                assert_eq!(s.d, c.d);
                assert_eq!(s.m, c.m);
                assert_eq!(s.q, c.q);
            }
            // n is prime, and the candidates are realisable
            r => panic!("{r:?}"),
        }
    });
}
