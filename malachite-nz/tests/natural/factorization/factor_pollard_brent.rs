// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::traits::{One, Zero};
use malachite_base::num::factorization::factor::FlintRandomState;
use malachite_base::num::modular::traits::DivisibleBy;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::factor_pollard_brent::{
    natural_factor_pollard_brent, natural_factor_pollard_brent_single, natural_random_below,
};
use malachite_nz::test_util::generators::natural_gen_var_2;

#[test]
fn test_natural_random_below() {
    // the first two values drawn from a newly initialized state
    let test = |m: &str, out_1: &str, out_2: &str| {
        let m = Natural::from_str(m).unwrap();
        let mut state = FlintRandomState::new();
        assert_eq!(natural_random_below(&mut state, &m).to_string(), out_1);
        assert_eq!(natural_random_below(&mut state, &m).to_string(), out_2);
    };
    // - m fits in a word in natural_random_below
    test("1", "0", "0");
    test("10", "8", "8");
    test(
        "18446744073709551614",
        "15737102703946861597",
        "15270288272499577576",
    );
    // - m power of 2 in natural_random_below
    // - bits multiple of 64 in random_bits
    test(
        "18446744073709551616",
        "15737102703946861599",
        "15270288272499577578",
    );
    // - bits not multiple of 64 in random_bits
    // - x >= m in natural_random_below
    // - x < m in natural_random_below
    test(
        "18446744073709551621",
        "7361879532400440943",
        "9423762021151652545",
    );
    test(
        "1267650600228229401496703205376",
        "1049366219705000045301357579295",
        "200672213826329169342256805487",
    );
    test(
        "717897987691852588770249",
        "191373884900195288905327",
        "58042880617911401036481",
    );
}

#[test]
#[should_panic]
fn natural_random_below_fail() {
    natural_random_below(&mut FlintRandomState::new(), &Natural::ZERO);
}

#[test]
fn natural_random_below_properties() {
    natural_gen_var_2().test_properties(|m| {
        let mut state = FlintRandomState::new();
        let x = natural_random_below(&mut state, &m);
        assert!(x < m);
        assert_eq!(natural_random_below(&mut FlintRandomState::new(), &m), x);
    });
}

// Checks that a factor found for n is a proper factor, or 2 for even n.
fn verify_factor(n: &Natural, factor: Option<&Natural>) {
    if n.even() {
        assert_eq!(factor.unwrap().to_string(), "2");
    } else if let Some(factor) = factor {
        assert!(*factor > 1u32);
        assert!(factor < n);
        assert!(n.divisible_by(factor));
    }
}

#[test]
fn test_natural_factor_pollard_brent_single() {
    let test = |n: &str, y: &str, a: &str, max_iters: u64, out: Option<&str>| {
        let n = Natural::from_str(n).unwrap();
        let y = Natural::from_str(y).unwrap();
        let a = Natural::from_str(a).unwrap();
        let factor = natural_factor_pollard_brent_single(&n, &y, &a, max_iters);
        assert_eq!(factor.as_ref().map(Natural::to_string).as_deref(), out);
        verify_factor(&n, factor.as_ref());
    };
    // - in natural_factor_pollard_brent_single
    // - n even in natural_factor_pollard_brent_single
    test("10", "8", "6", 10, Some("2"));
    test("10", "8", "6", 1000, Some("2"));
    test("10", "8", "6", 100000, Some("2"));
    // - n fits in a word in natural_factor_pollard_brent_single
    test(
        "1000000016000000063",
        "827803999221061955",
        "853110060662095477",
        10,
        None,
    );
    test(
        "1000000016000000063",
        "827803999221061955",
        "853110060662095477",
        1000,
        None,
    );
    test(
        "1000000016000000063",
        "827803999221061955",
        "853110060662095477",
        100000,
        Some("1000000009"),
    );
    // - k >= iter with gcd 1 in limbs_factor_pollard_brent_single
    // - iter > max_iters in limbs_factor_pollard_brent_single
    // - failure in limbs_factor_pollard_brent_single
    test(
        "18446744073709551617",
        "15270288272499577579",
        "15737102703946861598",
        10,
        None,
    );
    // - gcd != 1 in limbs_factor_pollard_brent_single
    // - success in limbs_factor_pollard_brent_single
    test(
        "18446744073709551617",
        "15270288272499577579",
        "15737102703946861598",
        1000,
        Some("274177"),
    );
    test(
        "18446744073709551617",
        "15270288272499577579",
        "15737102703946861598",
        100000,
        Some("274177"),
    );
    test(
        "732259359164285047152430577574187249",
        "63818946150478998383267250531449538",
        "210420067284674792471186464060896880",
        10,
        None,
    );
    // - k < iter, continue in limbs_factor_pollard_brent_single
    test(
        "732259359164285047152430577574187249",
        "63818946150478998383267250531449538",
        "210420067284674792471186464060896880",
        1000,
        Some("1040071"),
    );
    test(
        "732259359164285047152430577574187249",
        "63818946150478998383267250531449538",
        "210420067284674792471186464060896880",
        100000,
        Some("1040071"),
    );
    test(
        "618970019642690137449562111",
        "97984481748662169487177328",
        "512385854926543474732272672",
        10,
        None,
    );
    test(
        "618970019642690137449562111",
        "97984481748662169487177328",
        "512385854926543474732272672",
        1000,
        None,
    );
    test(
        "618970019642690137449562111",
        "97984481748662169487177328",
        "512385854926543474732272672",
        100000,
        None,
    );
    test(
        "253152011553808538399",
        "170526303156749182873",
        "44255367679819544176",
        10,
        None,
    );
    // - xs >= n in reduce_once
    // - q == 0 in gcd_or_n
    test(
        "253152011553808538399",
        "170526303156749182873",
        "44255367679819544176",
        1000,
        None,
    );
    test(
        "253152011553808538399",
        "170526303156749182873",
        "44255367679819544176",
        100000,
        None,
    );
    // - carry in square_and_add
    test(
        "340282366920938463463374607431768211297",
        "53867537224876744995344454037477160560",
        "281687099694568049318250221527734127648",
        10,
        None,
    );
    test(
        "340282366920938463463374607431768211297",
        "53867537224876744995344454037477160560",
        "281687099694568049318250221527734127648",
        1000,
        None,
    );
    test(
        "340282366920938463463374607431768211297",
        "53867537224876744995344454037477160560",
        "281687099694568049318250221527734127648",
        100000,
        None,
    );
}

// A starting value in [1, n - 1] and an increment in [1, n - 3], drawn as FLINT's
// fmpz_factor_pollard_brent draws them, from a newly initialized state.
fn start_and_increment(n: &Natural) -> (Natural, Natural) {
    let mut state = FlintRandomState::new();
    let a =
        natural_random_below(&mut state, &(n - const { Natural::const_from(3) })) + Natural::ONE;
    let y = natural_random_below(&mut state, &(n - Natural::ONE)) + Natural::ONE;
    (y, a)
}

#[test]
fn natural_factor_pollard_brent_single_properties() {
    natural_gen_var_2().test_properties(|n| {
        if n < 5u32 {
            return;
        }
        let (y, a) = start_and_increment(&n);
        let factor = natural_factor_pollard_brent_single(&n, &y, &a, 100);
        verify_factor(&n, factor.as_ref());
    });
}

#[test]
fn test_natural_factor_pollard_brent() {
    // each call uses a newly initialized state
    let test = |n: &str, max_tries: u64, max_iters: u64, out: Option<&str>| {
        let n = Natural::from_str(n).unwrap();
        let factor =
            natural_factor_pollard_brent(&mut FlintRandomState::new(), &n, max_tries, max_iters);
        assert_eq!(factor.as_ref().map(Natural::to_string).as_deref(), out);
        verify_factor(&n, factor.as_ref());
    };
    // - in natural_factor_pollard_brent
    // - n even in natural_factor_pollard_brent
    test("10", 1, 10, Some("2"));
    test("10", 3, 1000, Some("2"));
    // - n fits in a word in natural_factor_pollard_brent
    test("1000000016000000063", 1, 10, None);
    test("1000000016000000063", 3, 1000, None);
    // - m fits in a word in natural_random_below
    // - m power of 2 in natural_random_below
    // - bits multiple of 64 in random_bits
    // - k >= iter with gcd 1 in limbs_factor_pollard_brent_single
    // - iter > max_iters in limbs_factor_pollard_brent_single
    // - failure in limbs_factor_pollard_brent_single
    // - try fails in natural_factor_pollard_brent
    // - all tries fail in natural_factor_pollard_brent
    test("18446744073709551617", 1, 10, None);
    // - gcd != 1 in limbs_factor_pollard_brent_single
    // - success in limbs_factor_pollard_brent_single
    // - try succeeds in natural_factor_pollard_brent
    test("18446744073709551617", 3, 1000, Some("274177"));
    // - bits not multiple of 64 in random_bits
    // - x >= m in natural_random_below
    // - x < m in natural_random_below
    test("732259359164285047152430577574187249", 1, 10, None);
    // - k < iter, continue in limbs_factor_pollard_brent_single
    test(
        "732259359164285047152430577574187249",
        3,
        1000,
        Some("1040071"),
    );
    test("618970019642690137449562111", 1, 10, None);
    test("618970019642690137449562111", 3, 1000, None);
    test("253152011553808538399", 1, 10, None);
    // - xs >= n in reduce_once
    // - q == 0 in gcd_or_n
    test("253152011553808538399", 3, 1000, Some("10061"));
    // - carry in square_and_add
    test("340282366920938463463374607431768211297", 1, 10, None);
    test("340282366920938463463374607431768211297", 3, 1000, None);
}

#[test]
fn natural_factor_pollard_brent_properties() {
    natural_gen_var_2().test_properties(|n| {
        if n < 5u32 {
            return;
        }
        let factor = natural_factor_pollard_brent(&mut FlintRandomState::new(), &n, 2, 100);
        verify_factor(&n, factor.as_ref());
    });
}
