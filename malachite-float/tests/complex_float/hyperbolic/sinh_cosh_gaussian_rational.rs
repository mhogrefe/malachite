// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_gen, gaussian_rational_sinh_with_cosh_part_precs_and_rms_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexFloat};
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
            ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::sinh_cosh_gaussian_rational_prec_round(x, prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(sinh.is_valid());
            assert!(cosh.is_valid());
            assert_eq!(ComparableComplexFloatRef(&sinh).to_string(), sinh_out);
            assert_eq!(ComparableComplexFloatRef(&cosh).to_string(), cosh_out);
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
        "0.50#1-0.50#1i",
        "0.50#1-0.25#1i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1-1.0#1i",
        "1.0#1-0.50#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Down,
        Up,
        "0.50#1-1.0#1i",
        "0.50#1-0.50#1i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Up,
        Down,
        "1.0#1-0.50#1i",
        "1.0#1-0.25#1i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.50#1-0.50#1i",
        "1.0#1-0.25#1i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1-0.64114014877231238020114517303534#100i",
        "0.50#1-0.34432403928322628826091999858105#100i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1-0.64114014877231238020114517303613#100i",
        "1.0#1-0.34432403928322628826091999858144#100i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.50#1-0.64114014877231238020114517303613#100i",
        "0.50#1-0.34432403928322628826091999858144#100i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "1.0#1-0.64114014877231238020114517303534#100i",
        "1.0#1-0.34432403928322628826091999858105#100i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.50#1-0.64114014877231238020114517303534#100i",
        "1.0#1-0.34432403928322628826091999858144#100i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.53550792677034262217468547210187#100-0.50#1i",
        "0.99712942655123990902802593513820#100-0.25#1i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.53550792677034262217468547210266#100-1.0#1i",
        "0.99712942655123990902802593513899#100-0.50#1i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.53550792677034262217468547210187#100-1.0#1i",
        "0.99712942655123990902802593513820#100-0.50#1i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.53550792677034262217468547210266#100-0.50#1i",
        "0.99712942655123990902802593513899#100-0.25#1i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.53550792677034262217468547210187#100-0.50#1i",
        "0.99712942655123990902802593513820#100-0.25#1i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.53550720#20-0.64114014877231229#53i",
        "0.99712849#20-0.34432403928322625#53i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.53550816#20-0.64114014877231240#53i",
        "0.99712944#20-0.34432403928322630#53i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.53550720#20-0.64114014877231240#53i",
        "0.99712849#20-0.34432403928322630#53i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.53550816#20-0.64114014877231229#53i",
        "0.99712944#20-0.34432403928322625#53i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.53550816#20-0.64114014877231240#53i",
        "0.99712944#20-0.34432403928322630#53i",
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
        "1.0000#10",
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
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1",
        10,
        5,
        Floor,
        Ceiling,
        "1.1738#10",
        "1.5430#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1",
        10,
        5,
        Nearest,
        Nearest,
        "1.1758#10",
        "1.5430#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1",
        10,
        5,
        Floor,
        Ceiling,
        "-1.1758#10",
        "1.5430#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1",
        10,
        5,
        Nearest,
        Nearest,
        "-1.1758#10",
        "1.5430#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "i",
        10,
        5,
        Floor,
        Ceiling,
        "0.844#5i",
        "0.54004#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "i",
        10,
        5,
        Nearest,
        Nearest,
        "0.844#5i",
        "0.54004#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-1+i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.63574#10+1.31#5i",
        "0.83301#10-0.969#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1+i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.63477#10+1.31#5i",
        "0.83398#10-1.00#5i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "-1-i",
        10,
        5,
        Floor,
        Ceiling,
        "-0.63574#10-1.25#5i",
        "0.83301#10+1.00#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1-i",
        10,
        5,
        Nearest,
        Nearest,
        "-0.63477#10-1.31#5i",
        "0.83398#10+1.00#5i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "-2",
        10,
        5,
        Floor,
        Ceiling,
        "-3.6289#10",
        "3.7617#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-2",
        10,
        5,
        Nearest,
        Nearest,
        "-3.6250#10",
        "3.7617#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "2",
        10,
        5,
        Floor,
        Ceiling,
        "3.6250#10",
        "3.7617#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "2",
        10,
        5,
        Nearest,
        Nearest,
        "3.6250#10",
        "3.7617#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "0.44336#10+0.875#5i",
        "0.82520#10+0.469#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.44336#10+0.844#5i",
        "0.82617#10+0.453#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-0.28662#10+0.781#5i",
        "0.75293#10-0.281#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.28613#10+0.781#5i",
        "0.75293#10-0.297#5i",
        (Greater, Greater),
        (Less, Less),
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Floor,
        Ceiling,
        "-1.6562#10-1.81#5i",
        "1.7949#10+1.75#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-1.6543#10-1.88#5i",
        "1.7949#10+1.69#5i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "1/3",
        10,
        5,
        Floor,
        Ceiling,
        "0.33936#10",
        "1.0547#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "1/3",
        10,
        5,
        Nearest,
        Nearest,
        "0.33936#10",
        "1.0566#10",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "-1/3",
        10,
        5,
        Floor,
        Ceiling,
        "-0.33984#10",
        "1.0547#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.33936#10",
        "1.0566#10",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-4/3",
        10,
        5,
        Floor,
        Ceiling,
        "-1.7656#10",
        "2.0273#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-4/3",
        10,
        5,
        Nearest,
        Nearest,
        "-1.7656#10",
        "2.0273#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "22/7-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "10.922#10-3.75#5i",
        "10.953#10-3.75#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "10.922#10-3.75#5i",
        "10.969#10-3.75#5i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.02e-10#5i",
        "0.99902#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.82e-11#5i",
        "1.0000#10",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Floor,
        Ceiling,
        "1.1738#10+1.60e-10#5i",
        "1.5430#10+1.24e-10#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "1.1758#10+1.53e-10#5i",
        "1.5430#10+1.16e-10#5i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-7.64e-31#5i",
        "0.99902#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-7.89e-31#5i",
        "1.0000#10",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "1.1738#10+1.23e-30#5i",
        "1.5430#10+9.37e-31#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.1758#10+1.23e-30#5i",
        "1.5430#10+9.37e-31#5i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "-7.9040e-31#10",
        "1.0000#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-7.8886e-31#10",
        "1.0000#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Floor,
        Ceiling,
        "2.0965e323228496#10-2.03e323228496#5i",
        "2.0965e323228496#10-2.03e323228496#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        "Infinity-Infinity*i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Floor,
        Ceiling,
        "-Infinity+Infinity*i",
        "2.0965e323228496#10-2.03e323228496#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "-Infinity+Infinity*i",
        "Infinity-Infinity*i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Floor,
        Ceiling,
        "0.44336#10+0.875#5i",
        "0.82520#10+0.469#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.44336#10+0.844#5i",
        "0.82617#10+0.453#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "10.016#10+8.28e-30#5i",
        "10.062#10+8.28e-30#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "10.016#10+7.89e-30#5i",
        "10.062#10+7.89e-30#5i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "3.3319e-31#10+1.05e-15#5i",
        "0.99902#10+3.39e-46#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "3.3319e-31#10+9.99e-16#5i",
        "1.0000#10+3.28e-46#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "9.9994e-31#10+1.04e-30#5i",
        "0.99902#10+1.01e-60#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "9.9994e-31#10+9.86e-31#5i",
        "1.0000#10+1.01e-60#5i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Floor,
        Ceiling,
        "3.45e-31#5i",
        "0.99902#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        Nearest,
        Nearest,
        "3.33e-31#5i",
        "1.0000#10",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Floor,
        Ceiling,
        "7.8809e-31#10+2.37e-30#5i",
        "0.99902#10+1.87e-60#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "7.8886e-31#10+2.37e-30#5i",
        "1.0000#10+1.87e-60#5i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.5274e-7#10+1.01e-6#5i",
        "0.99902#10+9.09e-13#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.5367e-7#10+9.54e-7#5i",
        "1.0000#10+9.09e-13#5i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "3/4",
        10,
        5,
        Floor,
        Ceiling,
        "0.82227#10",
        "1.2930#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "3/4",
        10,
        5,
        Nearest,
        Nearest,
        "0.82227#10",
        "1.2949#10",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "1.9073e-6#10+1.01e-6#5i",
        "1.0000#10+1.93e-12#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "1.9073e-6#10+9.54e-7#5i",
        "1.0000#10+1.82e-12#5i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Floor,
        Ceiling,
        "9.5367e-7#10+1.01e-6#5i",
        "1.0000#10+9.66e-13#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        Nearest,
        Nearest,
        "9.5367e-7#10+9.54e-7#5i",
        "1.0000#10+9.09e-13#5i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Floor,
        Ceiling,
        "0.000013202#10+8.11e-6#5i",
        "1.0000#10+1.02e-10#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        Nearest,
        Nearest,
        "0.000013217#10+7.63e-6#5i",
        "1.0000#10+1.02e-10#5i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "1/4+i/8",
        10,
        5,
        Floor,
        Ceiling,
        "0.25049#10+0.133#5i",
        "1.0215#10+0.0332#5i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "1/4+i/8",
        10,
        5,
        Nearest,
        Nearest,
        "0.25049#10+0.125#5i",
        "1.0234#10+0.0312#5i",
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
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1/3",
        10,
        1,
        Floor,
        Exact,
        "0.33936#10",
        "1.0547#10",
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
            ComplexFloat::sinh_cosh_gaussian_rational_prec_ref(&x, prec_re, prec_im),
            ComplexFloat::sinh_cosh_gaussian_rational_prec(x, prec_re, prec_im),
        ] {
            assert!(sinh.is_valid());
            assert!(cosh.is_valid());
            assert_eq!(ComparableComplexFloatRef(&sinh).to_string(), sinh_out);
            assert_eq!(ComparableComplexFloatRef(&cosh).to_string(), cosh_out);
            assert_eq!(os_sinh, os_sinh_out);
            assert_eq!(os_cosh, os_cosh_out);
        }
    };
    test(
        "3/5-4i/7",
        1,
        1,
        "0.50#1-0.50#1i",
        "1.0#1-0.25#1i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "3/5-4i/7",
        1,
        100,
        "0.50#1-0.64114014877231238020114517303534#100i",
        "1.0#1-0.34432403928322628826091999858144#100i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.53550792677034262217468547210187#100-0.50#1i",
        "0.99712942655123990902802593513820#100-0.25#1i",
        (Less, Greater),
        (Less, Greater),
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.53550816#20-0.64114014877231240#53i",
        "0.99712944#20-0.34432403928322630#53i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "0",
        10,
        5,
        "0.0",
        "1.0000#10",
        (Equal, Equal),
        (Equal, Equal),
    );
    test(
        "1",
        10,
        5,
        "1.1758#10",
        "1.5430#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "-1",
        10,
        5,
        "-1.1758#10",
        "1.5430#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "i",
        10,
        5,
        "0.844#5i",
        "0.54004#10",
        (Equal, Greater),
        (Less, Equal),
    );
    test(
        "-1+i",
        10,
        5,
        "-0.63477#10+1.31#5i",
        "0.83398#10-1.00#5i",
        (Greater, Greater),
        (Greater, Less),
    );
    test(
        "-1-i",
        10,
        5,
        "-0.63477#10-1.31#5i",
        "0.83398#10+1.00#5i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "-2",
        10,
        5,
        "-3.6250#10",
        "3.7617#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "2",
        10,
        5,
        "3.6250#10",
        "3.7617#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "3/5+4i/5",
        10,
        5,
        "0.44336#10+0.844#5i",
        "0.82617#10+0.453#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "-2/5+4i/5",
        10,
        5,
        "-0.28613#10+0.781#5i",
        "0.75293#10-0.297#5i",
        (Greater, Greater),
        (Less, Less),
    );
    test(
        "-8/5-4i/5",
        10,
        5,
        "-1.6543#10-1.88#5i",
        "1.7949#10+1.69#5i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "1/3",
        10,
        5,
        "0.33936#10",
        "1.0566#10",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "-1/3",
        10,
        5,
        "-0.33936#10",
        "1.0566#10",
        (Greater, Equal),
        (Greater, Equal),
    );
    test(
        "-4/3",
        10,
        5,
        "-1.7656#10",
        "2.0273#10",
        (Less, Equal),
        (Less, Equal),
    );
    test(
        "22/7-i/3",
        10,
        5,
        "10.922#10-3.75#5i",
        "10.969#10-3.75#5i",
        (Less, Greater),
        (Greater, Greater),
    );
    test(
        "i/10000000000",
        10,
        5,
        "9.82e-11#5i",
        "1.0000#10",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "1+i/10000000000",
        10,
        5,
        "1.1758#10+1.53e-10#5i",
        "1.5430#10+1.16e-10#5i",
        (Greater, Less),
        (Less, Less),
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "-7.89e-31#5i",
        "1.0000#10",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "1.1758#10+1.23e-30#5i",
        "1.5430#10+9.37e-31#5i",
        (Greater, Greater),
        (Less, Greater),
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-7.8886e-31#10",
        "1.0000#10",
        (Greater, Equal),
        (Less, Equal),
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "Infinity-Infinity*i",
        "Infinity-Infinity*i",
        (Greater, Less),
        (Greater, Less),
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "-Infinity+Infinity*i",
        "Infinity-Infinity*i",
        (Less, Greater),
        (Greater, Less),
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "0.44336#10+0.844#5i",
        "0.82617#10+0.453#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "3+i/1267650600228229401496703205376",
        10,
        5,
        "10.016#10+7.89e-30#5i",
        "10.062#10+7.89e-30#5i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "1/3000000000000000000000000000000+i/1000000000000000",
        10,
        5,
        "3.3319e-31#10+9.99e-16#5i",
        "1.0000#10+3.28e-46#5i",
        (Less, Less),
        (Greater, Less),
    );
    test(
        "1/1000000000000000000000000000000+i/1000000000000000000000000000000",
        10,
        5,
        "9.9994e-31#10+9.86e-31#5i",
        "1.0000#10+1.01e-60#5i",
        (Less, Less),
        (Greater, Greater),
    );
    test(
        "i/3000000000000000000000000000000",
        10,
        5,
        "3.33e-31#5i",
        "1.0000#10",
        (Equal, Less),
        (Greater, Equal),
    );
    test(
        "1/1267650600228229401496703205376+3i/1267650600228229401496703205376",
        10,
        5,
        "7.8886e-31#10+2.37e-30#5i",
        "1.0000#10+1.87e-60#5i",
        (Greater, Greater),
        (Greater, Greater),
    );
    test(
        "1/1048576+i/1048576",
        10,
        5,
        "9.5367e-7#10+9.54e-7#5i",
        "1.0000#10+9.09e-13#5i",
        (Greater, Less),
        (Greater, Greater),
    );
    test(
        "3/4",
        10,
        5,
        "0.82227#10",
        "1.2949#10",
        (Less, Equal),
        (Greater, Equal),
    );
    test(
        "1/524288+i/1048576",
        10,
        5,
        "1.9073e-6#10+9.54e-7#5i",
        "1.0000#10+1.82e-12#5i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "1099511627777/1152921504606846976+i/1048576",
        10,
        5,
        "9.5367e-7#10+9.54e-7#5i",
        "1.0000#10+9.09e-13#5i",
        (Less, Less),
        (Less, Less),
    );
    test(
        "59512812589/4503599627370496+i/131072",
        10,
        5,
        "0.000013217#10+7.63e-6#5i",
        "1.0000#10+1.02e-10#5i",
        (Greater, Less),
        (Less, Greater),
    );
    test(
        "1/4+i/8",
        10,
        5,
        "0.25049#10+0.125#5i",
        "1.0234#10+0.0312#5i",
        (Less, Less),
        (Greater, Less),
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::sinh_cosh_gaussian_rational_prec_round(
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
    ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(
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
    ComplexFloat::sinh_cosh_gaussian_rational_prec_round(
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
    ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(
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
    ComplexFloat::sinh_cosh_gaussian_rational_prec_round(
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
    ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(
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
    ComplexFloat::sinh_cosh_gaussian_rational_prec_round(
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
    ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(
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
    ComplexFloat::sinh_cosh_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::sinh_cosh_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_fail_2() {
    ComplexFloat::sinh_cosh_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn sinh_cosh_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::sinh_cosh_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn sinh_cosh_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (sinh, cosh, os_sinh, os_cosh) = ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(sinh.is_valid());
    assert!(cosh.is_valid());
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) =
        ComplexFloat::sinh_cosh_gaussian_rational_prec_round(
            x.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    // - agrees with the separate functions
    let (sinh_alt, o_re, o_im) =
        ComplexFloat::sinh_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!((o_re, o_im), os_sinh);
    let (cosh_alt, o_re, o_im) =
        ComplexFloat::cosh_gaussian_rational_prec_round_ref(&x, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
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
        ComplexFloat::sinh_cosh_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(sinh.is_valid());
    assert!(cosh.is_valid());
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) =
        ComplexFloat::sinh_cosh_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
    let (sinh_alt, cosh_alt, os_sinh_alt, os_cosh_alt) =
        ComplexFloat::sinh_cosh_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexFloatRef(&sinh_alt),
        ComparableComplexFloatRef(&sinh)
    );
    assert_eq!(
        ComparableComplexFloatRef(&cosh_alt),
        ComparableComplexFloatRef(&cosh)
    );
    assert_eq!(os_sinh_alt, os_sinh);
    assert_eq!(os_cosh_alt, os_cosh);
}

#[test]
fn sinh_cosh_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen().test_properties(sinh_cosh_gaussian_rational_prec_helper);
}
