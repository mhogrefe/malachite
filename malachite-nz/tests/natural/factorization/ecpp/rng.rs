// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::Zero;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_cbrt_mod_gen;
use std::str::FromStr;

#[test]
fn test_ecpp_rng_next_u64() {
    // values from a Python implementation of splitmix64 and xoshiro256**, checked against the
    // reference vectors of both
    let test = |seed: u64, out: &[u64]| {
        let mut rng = EcppRng::new(seed);
        let xs: Vec<u64> = (0..out.len()).map(|_| rng.next_u64()).collect();
        assert_eq!(xs, out);
    };
    test(
        0,
        &[11091344671253066420, 13793997310169335082, 1900383378846508768],
    );
    test(
        1,
        &[12966619160104079557, 9600361134598540522, 10590380919521690900],
    );
    test(
        18446744073709551615,
        &[10328197420357168392, 14156678507024973869, 9357971779955476126],
    );
}

#[test]
fn test_ecpp_rng_random_mod() {
    let test = |seed: u64, n: &str, out: &[&str]| {
        let n = Natural::from_str(n).unwrap();
        let mut rng = EcppRng::new(seed);
        let xs: Vec<String> = (0..out.len())
            .map(|_| rng.random_mod(&n).to_string())
            .collect();
        assert_eq!(xs, out);
    };
    // - a partial top word
    test(0, "1", &["0", "0", "0"]);
    // - a rejected draw
    test(0, "2", &["0", "0", "0"]);
    test(1, "10", &["5", "4", "7"]);
    test(
        2,
        "18446744073709551616",
        &["1884871951439679575", "12657228522535264308", "11232916006005996538"],
    );
    test(
        3,
        "18446744073709551617",
        &["12740027877540924608", "4026230140863905105", "3876908467532493398"],
    );
    test(
        4,
        "1361129467683753853853498429727072845823",
        &[
            "990742437377414650834312024078618999315",
            "757407522443149651302121349357148253394",
            "926968954400795381676141961799182960595",
        ],
    );
    test(
        5,
        "10000000000000000000000000000000000000000",
        &[
            "4968831138292580064422174672563165515625",
            "2557805202092043013517791802705617042373",
            "8782232454634589380550354193905367689791",
        ],
    );
    // - a full top word
    test(
        6,
        "18446744073709551615",
        &["14149230350423225221", "17337090794476772603", "16211474775949027400"],
    );
}

#[test]
#[should_panic]
fn ecpp_rng_random_mod_fail() {
    EcppRng::new(0).random_mod(&Natural::ZERO);
}

#[test]
fn ecpp_rng_properties() {
    ecpp_cbrt_mod_gen().test_properties(|(_, n, seed)| {
        let mut rng = EcppRng::new(seed);
        let mut rng_2 = EcppRng::new(seed);
        for _ in 0..4 {
            let x = rng.random_mod(&n);
            assert!(x < n);
            assert!(x.significant_bits() <= n.significant_bits());
            assert_eq!(rng_2.random_mod(&n), x);
        }
    });
}
