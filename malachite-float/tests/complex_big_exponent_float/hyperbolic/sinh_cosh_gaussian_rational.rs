// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_gen, gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_sinh_cosh_gaussian_rational_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                sinh_out: &str,
                cosh_out: &str,
                os_sinh_out: (Ordering, Ordering),
                os_cosh_out: (Ordering, Ordering)| {
        let x = GaussianRational::from_str(s).unwrap();
        for (sinh, cosh, os_sinh, os_cosh) in [
            ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(sinh.is_valid());
            assert!(cosh.is_valid());
            assert_eq!(sinh.to_string(), sinh_out);
            assert_eq!(cosh.to_string(), cosh_out);
            assert_eq!(os_sinh, os_sinh_out);
            assert_eq!(os_cosh, os_cosh_out);
        }
    };
    test(
        "3/5-4i/7",
        1,
        1,
        Floor,
        Ceiling,
        "0.50-0.50i",
        "0.50-0.25i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "1.0-1.0i",
        "1.0-0.50i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Down,
        Up,
        "0.50-1.0i",
        "0.50-0.50i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Up,
        Down,
        "1.0-0.50i",
        "1.0-0.25i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.50-0.50i",
        "1.0-0.25i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50-0.6411401487723123802011451730353i",
        "0.50-0.34432403928322628826091999858105i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0-0.64114014877231238020114517303613i",
        "1.0-0.3443240392832262882609199985814i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50-0.64114014877231238020114517303613i",
        "0.50-0.3443240392832262882609199985814i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0-0.6411401487723123802011451730353i",
        "1.0-0.34432403928322628826091999858105i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.50-0.6411401487723123802011451730353i",
        "1.0-0.3443240392832262882609199985814i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.5355079267703426221746854721019-0.50i",
        "0.99712942655123990902802593513820-0.25i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.53550792677034262217468547210266-1.0i",
        "0.9971294265512399090280259351390-0.50i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.5355079267703426221746854721019-1.0i",
        "0.99712942655123990902802593513820-0.50i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.53550792677034262217468547210266-0.50i",
        "0.9971294265512399090280259351390-0.25i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.5355079267703426221746854721019-0.50i",
        "0.99712942655123990902802593513820-0.25i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.535507-0.64114014877231229i",
        "0.99712849-0.34432403928322625i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.53550816-0.64114014877231240i",
        "0.9971294-0.34432403928322630i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.535507-0.64114014877231240i",
        "0.99712849-0.34432403928322630i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.53550816-0.64114014877231229i",
        "0.9971294-0.34432403928322625i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.53550816-0.64114014877231240i",
        "0.9971294-0.34432403928322630i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0",
        10,
        5,
        Floor,
        Ceiling,
        "0.0",
        "1.0",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "0",
        10,
        5,
        Nearest,
        Nearest,
        "0.0",
        "1.0",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1",
        10,
        5,
        Floor,
        Ceiling,
        "1.1738",
        "1.543",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1",
        10,
        5,
        Nearest,
        Nearest,
        "1.176",
        "1.543",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1",
        10,
        5,
        Floor,
        Ceiling,
        "-1.176",
        "1.543",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1",
        10,
        5,
        Nearest,
        Nearest,
        "-1.176",
        "1.543",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "i",
        10,
        5,
        Floor,
        Ceiling,
        "0.844i",
        "0.54004",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "i",
        10,
        5,
        Nearest,
        Nearest,
        "0.844i",
        "0.54004",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.63574+1.31i",
        "0.83301-0.969i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.6348+1.31i",
        "0.8340-1.0i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.63574-1.2i",
        "0.83301+1.0i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.6348-1.31i",
        "0.8340+1.0i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "-2",
        10,
        5,
        Floor,
        Ceiling,
        "-3.6289",
        "3.7617",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-2",
        10,
        5,
        Nearest,
        Nearest,
        "-3.62",
        "3.7617",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "2",
        10,
        5,
        Floor,
        Ceiling,
        "3.62",
        "3.7617",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "2",
        10,
        5,
        Nearest,
        Nearest,
        "3.62",
        "3.7617",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.4434+0.88i",
        "0.82520+0.469i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.4434+0.844i",
        "0.8262+0.453i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.28662+0.781i",
        "0.75293-0.281i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.2861+0.781i",
        "0.75293-0.297i",
        (Greater, Greater),
        (Less, Less),
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-1.66-1.81i",
        "1.7949+1.8i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-1.6543-1.88i",
        "1.7949+1.69i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "1/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.33936",
        "1.055",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1/3",
        10,
        5,
        Nearest,
        Nearest,
        "0.33936",
        "1.0566",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "-1/3",
        10,
        5,
        Floor,
        Ceiling,
        "-0.3398",
        "1.055",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.33936",
        "1.0566",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-4/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.766",
        "2.0273",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-4/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.766",
        "2.0273",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "10.922-3.75i",
        "10.953-3.75i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "10.922-3.75i",
        "10.97-3.75i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.0e-10i",
        "0.99902",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.82e-11i",
        "1.0",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.1738+1.60e-10i",
        "1.543+1.24e-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.176+1.53e-10i",
        "1.543+1.2e-10i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-7.64e-31i",
        "0.99902",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-7.9e-31i",
        "1.0",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "1.1738+1.23e-30i",
        "1.543+9.37e-31i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.176+1.23e-30i",
        "1.543+9.37e-31i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-7.9040e-31",
        "1.0",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-7.9e-31",
        "1.0",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "1.9011e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        "1.9011e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "1.903e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        "1.903e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.903e434294481903251827651128918916+6.8e434294481903251827651128918915i",
        "1.9011e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.903e434294481903251827651128918916+6.44e434294481903251827651128918915i",
        "1.903e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.4434+0.88i",
        "0.82520+0.469i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.4434+0.844i",
        "0.8262+0.453i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "10.016+8.28e-30i",
        "10.06+8.28e-30i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "10.016+7.9e-30i",
        "10.06+7.9e-30i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "3.3319e-31+1.05e-15i",
        "0.99902+3.39e-46i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "3.3319e-31+9.99e-16i",
        "1.0+3.28e-46i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "9.9994e-31+1.04e-30i",
        "0.99902+1.01e-60i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.9994e-31+9.9e-31i",
        "1.0+1.01e-60i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "3.5e-31i",
        "0.99902",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "3.33e-31i",
        "1.0",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "7.8809e-31+2.4e-30i",
        "0.99902+1.9e-60i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "7.9e-31+2.4e-30i",
        "1.0+1.9e-60i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.5274e-7+1.01e-6i",
        "0.99902+9.1e-13i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.5e-7+9.5e-7i",
        "1.0+9.1e-13i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "3/4",
        10,
        5,
        Floor,
        Ceiling,
        "0.8223",
        "1.293",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "3/4",
        10,
        5,
        Nearest,
        Nearest,
        "0.8223",
        "1.2949",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "1.9e-6+1.01e-6i",
        "1.0+1.93e-12i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.9e-6+9.5e-7i",
        "1.0+1.8e-12i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.5e-7+1.01e-6i",
        "1.0+9.66e-13i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.5e-7+9.5e-7i",
        "1.0+9.1e-13i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Floor,
        Ceiling,
        "0.00001320+8.11e-6i",
        "1.0+1.0e-10i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Nearest,
        Nearest,
        "0.000013217+7.6e-6i",
        "1.0+1.0e-10i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "1/4+i/8",
        10,
        5,
        Floor,
        Ceiling,
        "0.25049+0.133i",
        "1.0215+0.0332i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/4+i/8",
        10,
        5,
        Nearest,
        Nearest,
        "0.25049+0.12i",
        "1.023+0.031i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "0",
        10,
        1,
        Exact,
        Exact,
        "0.0",
        "1.0",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1/3",
        10,
        1,
        Floor,
        Exact,
        "0.33936",
        "1.055",
        (Less, Equal),
        (Less, Equal),
    );
}

#[test]
fn test_sinh_cosh_gaussian_rational_prec() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                sinh_out: &str,
                cosh_out: &str,
                os_sinh_out: (Ordering, Ordering),
                os_cosh_out: (Ordering, Ordering)| {
        let x = GaussianRational::from_str(s).unwrap();
        for (sinh, cosh, os_sinh, os_cosh) in [
            ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec(x, prec_re, prec_im),
        ] {
            assert!(sinh.is_valid());
            assert!(cosh.is_valid());
            assert_eq!(sinh.to_string(), sinh_out);
            assert_eq!(cosh.to_string(), cosh_out);
            assert_eq!(os_sinh, os_sinh_out);
            assert_eq!(os_cosh, os_cosh_out);
        }
    };
    test(
        "3/5-4i/7",
        1,
        1,
        "0.50-0.50i",
        "1.0-0.25i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        "0.50-0.6411401487723123802011451730353i",
        "1.0-0.3443240392832262882609199985814i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.5355079267703426221746854721019-0.50i",
        "0.99712942655123990902802593513820-0.25i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.53550816-0.64114014877231240i",
        "0.9971294-0.34432403928322630i",
        (Greater, Less),
        (Greater, Less),
    );
    test("0", 10, 5, "0.0", "1.0", (Equal, Equal), (Equal, Equal));
    test(
        "1",
        10,
        5,
        "1.176",
        "1.543",
        (Greater, Equal),
        (Less, Equal),
    );
    test("-1", 10, 5, "-1.176", "1.543", (Less, Equal), (Less, Equal));
    test(
        "i",
        10,
        5,
        "0.844i",
        "0.54004",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-1+i",
        10,
        5,
        "-0.6348+1.31i",
        "0.8340-1.0i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "-1-i",
        10,
        5,
        "-0.6348-1.31i",
        "0.8340+1.0i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "-2",
        10,
        5,
        "-3.62",
        "3.7617",
        (Greater, Equal),
        (Less, Equal),
    );
    test("2", 10, 5, "3.62", "3.7617", (Less, Equal), (Less, Equal));
    test(
        "3/5+4i/5",
        10,
        5,
        "0.4434+0.844i",
        "0.8262+0.453i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        "-0.2861+0.781i",
        "0.75293-0.297i",
        (Greater, Greater),
        (Less, Less),
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        "-1.6543-1.88i",
        "1.7949+1.69i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "1/3",
        10,
        5,
        "0.33936",
        "1.0566",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "-1/3",
        10,
        5,
        "-0.33936",
        "1.0566",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-4/3",
        10,
        5,
        "-1.766",
        "2.0273",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "22/7-i/3",
        10,
        5,
        "10.922-3.75i",
        "10.97-3.75i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "i/10000000000",
        10,
        5,
        "9.82e-11i",
        "1.0",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "1+i/10000000000",
        10,
        5,
        "1.176+1.53e-10i",
        "1.543+1.2e-10i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "-7.9e-31i",
        "1.0",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "1.176+1.23e-30i",
        "1.543+9.37e-31i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-7.9e-31",
        "1.0",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "1.903e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        "1.903e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "-1.903e434294481903251827651128918916+6.44e434294481903251827651128918915i",
        "1.903e434294481903251827651128918916-6.44e434294481903251827651128918915i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "0.4434+0.844i",
        "0.8262+0.453i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "10.016+7.9e-30i",
        "10.06+7.9e-30i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "3.3319e-31+9.99e-16i",
        "1.0+3.28e-46i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        "9.9994e-31+9.9e-31i",
        "1.0+1.01e-60i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        "3.33e-31i",
        "1.0",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        "7.9e-31+2.4e-30i",
        "1.0+1.9e-60i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        "9.5e-7+9.5e-7i",
        "1.0+9.1e-13i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "3/4",
        10,
        5,
        "0.8223",
        "1.2949",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        "1.9e-6+9.5e-7i",
        "1.0+1.8e-12i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        "9.5e-7+9.5e-7i",
        "1.0+9.1e-13i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        "0.000013217+7.6e-6i",
        "1.0+1.0e-10i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "1/4+i/8",
        10,
        5,
        "0.25049+0.12i",
        "1.023+0.031i",
        (Less, Less),
        (Greater, Less),
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn sinh_cosh_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (sinh, cosh, os_sinh, os_cosh) =
        ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
    assert!(sinh.is_valid());
    assert!(cosh.is_valid());
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) =
        ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round(
            x.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sinh_alt),
        ComparableComplexBigExponentFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cosh_alt),
        ComparableComplexBigExponentFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    // - agrees with the separate functions
    let (sinh_alt, o_re, o_im) = ComplexBigExponentFloat::sinh_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sinh_alt),
        ComparableComplexBigExponentFloatRef(&sinh)
    );
    assert_eq!((o_re, o_im), os_sinh);
    let (cosh_alt, o_re, o_im) = ComplexBigExponentFloat::cosh_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cosh_alt),
        ComparableComplexBigExponentFloatRef(&cosh)
    );
    assert_eq!((o_re, o_im), os_cosh);
}

#[test]
fn sinh_cosh_gaussian_rational_prec_round_properties() {
    gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen()
        .test_properties(sinh_cosh_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn sinh_cosh_gaussian_rational_prec_helper((x, prec_re, prec_im): (GaussianRational, u64, u64)) {
    let (sinh, cosh, os_sinh, os_cosh) =
        ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(sinh.is_valid());
    assert!(cosh.is_valid());
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) =
        ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sinh_alt),
        ComparableComplexBigExponentFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cosh_alt),
        ComparableComplexBigExponentFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) =
        ComplexBigExponentFloat::sinh_cosh_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&sinh_alt),
        ComparableComplexBigExponentFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&cosh_alt),
        ComparableComplexBigExponentFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
}

#[test]
fn sinh_cosh_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(sinh_cosh_gaussian_rational_prec_helper);
}
