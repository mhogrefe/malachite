// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::traits::Zero;
use malachite_nz::natural::Natural;
use malachite_nz::natural::factorization::ecpp::fn2::fn2_mul;
use malachite_nz::natural::factorization::ecpp::fn2_cbrt::fn2_cbrt;
use malachite_nz::natural::factorization::ecpp::rng::EcppRng;
use malachite_nz::test_util::generators::ecpp_cbrt_mod_gen;
use std::str::FromStr;

#[test]
fn test_fn2_cbrt() {
    // values from Python
    let test = |za: &str, zb: &str, n: &str, out: &str| {
        let za = Natural::from_str(za).unwrap();
        let zb = Natural::from_str(zb).unwrap();
        let n = Natural::from_str(n).unwrap();
        assert_eq!(format!("{:?}", fn2_cbrt(&za, &zb, &n)), out);
    };
    // - z is a cube
    test("0", "0", "11", "Some((0, 0))");
    test("1", "0", "11", "Some((1, 0))");
    test("2", "0", "11", "Some((7, 0))");
    test("3", "5", "11", "Some((5, 10))");
    test("0", "1", "11", "Some((0, 6))");
    test("2", "20", "23", "Some((22, 10))");
    test(
        "11726416367191281835",
        "7513037126193306824",
        "18446744073709551629",
        "Some((18446744072166341753, 18446744073277452863))",
    );
    test("125", "0", "18446744073709551629", "Some((5, 0))");
    test(
        "2",
        "3",
        "18446744073709551629",
        "Some((14476400870164470105, 13847350508258146008))",
    );
    // - z is not a cube
    test("1", "1", "11", "None");
    test("1", "1", "18446744073709551629", "None");
}

// u^3 in F_{n^2} = F_n[s] / (s^2 + 3).
fn cube(a: &Natural, b: &Natural, n: &Natural) -> (Natural, Natural) {
    let c = n - Natural::from(3u32);
    let (sa, sb) = fn2_mul(a, b, a, b, &c, n);
    fn2_mul(&sa, &sb, a, b, &c, n)
}

#[test]
fn fn2_cbrt_properties() {
    ecpp_cbrt_mod_gen().test_properties(|(z, n, seed)| {
        let n9 = &n % Natural::from(9u32);
        if n9 != 2u32 && n9 != 5u32 {
            return;
        }
        let w = EcppRng::new(seed).random_mod(&n);
        if let Some((ua, ub)) = fn2_cbrt(&z, &w, &n) {
            assert!(ua < n && ub < n);
            assert_eq!(cube(&ua, &ub, &n), (z.clone(), w.clone()));
        }
        // a cube always has a cube root
        let (ca, cb) = cube(&z, &w, &n);
        let (ua, ub) = fn2_cbrt(&ca, &cb, &n).unwrap();
        assert_eq!(cube(&ua, &ub, &n), (ca, cb));
        // a cube in F_n has a cube root in F_n (cubing is a bijection there, since n = 2 mod 3)
        let (ca, cb) = cube(&z, &Natural::ZERO, &n);
        assert_eq!(cb, 0u32);
        assert_eq!(fn2_cbrt(&ca, &cb, &n), Some((z, Natural::ZERO)));
    });
}
