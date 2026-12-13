// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::arithmetic::traits::{Conjugate, MulI};
use malachite_base::num::factorization::traits::{IsPrime, IsProbablePrime};
use malachite_nz::gaussian_integer::GaussianInteger;
use malachite_nz::integer::Integer;
use malachite_nz::test_util::generators::gaussian_integer_gen;
use std::str::FromStr;

#[test]
fn test_is_probable_prime() {
    let test = |s, out| {
        assert_eq!(
            GaussianInteger::from_str(s).unwrap().is_probable_prime(),
            out
        );
    };
    for s in [
        "1+i", "1-i", "-1+i", "3", "-3", "3i", "-3i", "7", "11i", "2+i", "2-i", "1+2i", "4+5i",
        "-1+54i", "5+2i",
    ] {
        test(s, true);
    }
    for s in [
        "0", "1", "-1", "i", "-i", "2", "2i", "5", "13", "1+3i", "4+6i", "6", "3+3i", "9", "15+20i",
    ] {
        test(s, false);
    }
}

// A Gaussian integer n with norm at least 2 is prime exactly when it is not a product d * e of two
// Gaussian integers with norms at least 2. If such a product exists, the norms of d and e are at
// most N(n) / 2, so for |Re(n)|, |Im(n)| <= 10 both factors lie in the same box.
#[test]
fn is_probable_prime_brute_force() {
    const B: i32 = 10;
    let side = usize::try_from(2 * B + 1).unwrap();
    let index =
        |a: i32, b: i32| usize::try_from(a + B).unwrap() * side + usize::try_from(b + B).unwrap();
    let mut composite = vec![false; side * side];
    for a in -B..=B {
        for b in -B..=B {
            for c in -B..=B {
                for d in -B..=B {
                    if a * a + b * b < 2 || c * c + d * d < 2 {
                        continue;
                    }
                    let (re, im) = (a * c - b * d, a * d + b * c);
                    if re.abs() <= B && im.abs() <= B {
                        composite[index(re, im)] = true;
                    }
                }
            }
        }
    }
    for a in -B..=B {
        for b in -B..=B {
            let n = GaussianInteger {
                real: Integer::from(a),
                imaginary: Integer::from(b),
            };
            assert_eq!(
                n.is_probable_prime(),
                a * a + b * b >= 2 && !composite[index(a, b)],
                "{n}"
            );
        }
    }
}

#[test]
fn is_probable_prime_properties() {
    gaussian_integer_gen().test_properties(|n| {
        let p = n.is_probable_prime();
        assert_eq!((-&n).is_probable_prime(), p);
        assert_eq!((&n).mul_i().is_probable_prime(), p);
        assert_eq!((&n).conjugate().is_probable_prime(), p);
        assert_eq!(n.is_prime(), p);
    });
}
