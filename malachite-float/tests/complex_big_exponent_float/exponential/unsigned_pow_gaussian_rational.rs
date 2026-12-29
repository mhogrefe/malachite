// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::Two;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_unsigned_base_part_precs_gen,
    gaussian_rational_unsigned_pow_part_precs_and_rms_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_unsigned_pow_gaussian_rational_prec_round() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round_ref(
                base, &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round(
                base, x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "3/5-4i/7", 3, 1, 1, Floor, Ceiling, "1.0-1.0i", Less, Greater,
    );
    test(
        "3/5-4i/7", 3, 1, 1, Ceiling, Floor, "2.0-2.0i", Greater, Less,
    );
    test("3/5-4i/7", 3, 1, 1, Down, Up, "1.0-2.0i", Less, Less);
    test("3/5-4i/7", 3, 1, 1, Up, Down, "2.0-1.0i", Greater, Greater);
    test(
        "3/5-4i/7", 3, 1, 1, Nearest, Nearest, "2.0-1.0i", Greater, Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Floor,
        Ceiling,
        "1.0-1.135451057481510340494700842203i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Ceiling,
        Floor,
        "2.0-1.1354510574815103404947008422044i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Down,
        Up,
        "1.0-1.1354510574815103404947008422044i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Up,
        Down,
        "2.0-1.135451057481510340494700842203i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        Nearest,
        Nearest,
        "2.0-1.135451057481510340494700842203i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Floor,
        Ceiling,
        "1.564590590189865573232759861370-1.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Ceiling,
        Floor,
        "1.5645905901898655732327598613720-2.0i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Down,
        Up,
        "1.564590590189865573232759861370-2.0i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Up,
        Down,
        "1.5645905901898655732327598613720-1.0i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        Nearest,
        Nearest,
        "1.564590590189865573232759861370-1.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "1.5645-1.1354504i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Ceiling,
        Floor,
        "1.566-1.135452i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Down,
        Up,
        "1.5645-1.135452i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Up,
        Down,
        "1.566-1.1354504i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "1.5645-1.1354504i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Floor,
        Ceiling,
        "1.564590590189865573232759861370-1.135451057481510340494700842203i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Ceiling,
        Floor,
        "1.5645905901898655732327598613720-1.1354510574815103404947008422044i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Down,
        Up,
        "1.564590590189865573232759861370-1.1354510574815103404947008422044i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Up,
        Down,
        "1.5645905901898655732327598613720-1.135451057481510340494700842203i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        Nearest,
        Nearest,
        "1.564590590189865573232759861370-1.135451057481510340494700842203i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        2,
        10,
        20,
        Floor,
        Ceiling,
        "1.3965-0.5847759i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        2,
        10,
        20,
        Nearest,
        Nearest,
        "1.398-0.58477688i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "1.613-1.635464i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "1.613-1.6354656i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        7,
        10,
        20,
        Floor,
        Ceiling,
        "1.422-2.881638i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        7,
        10,
        20,
        Nearest,
        Nearest,
        "1.4238-2.8816414i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        10,
        10,
        20,
        Floor,
        Ceiling,
        "1.004-3.852303i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        10,
        10,
        20,
        Nearest,
        Nearest,
        "1.004-3.852303i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        27,
        10,
        20,
        Floor,
        Ceiling,
        "-2.2227-6.874680i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        27,
        10,
        20,
        Nearest,
        Nearest,
        "-2.2227-6.874680i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        10,
        20,
        Floor,
        Ceiling,
        "-13.84-7.738007i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        10,
        20,
        Nearest,
        Nearest,
        "-13.828-7.7380142i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1000,
        10,
        20,
        Floor,
        Ceiling,
        "-43.75+45.511780i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1000,
        10,
        20,
        Nearest,
        Nearest,
        "-43.688+45.511780i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        20,
        Floor,
        Ceiling,
        "3.5380e11-7.7963330e10i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        20,
        Nearest,
        Nearest,
        "3.543e11-7.796346e10i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 0, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("3/5-4i/7", 0, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("3/5-4i/7", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("3/5-4i/7", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("0", 3, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("0", 3, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("0", 4, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("0", 4, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("1", 3, 10, 20, Floor, Ceiling, "3.0", Equal, Equal);
    test("1", 3, 10, 20, Nearest, Nearest, "3.0", Equal, Equal);
    test("1", 4, 10, 20, Floor, Ceiling, "4.0", Equal, Equal);
    test("1", 4, 10, 20, Nearest, Nearest, "4.0", Equal, Equal);
    test("-1", 3, 10, 20, Floor, Ceiling, "0.3330", Less, Equal);
    test("-1", 3, 10, 20, Nearest, Nearest, "0.33350", Greater, Equal);
    test("-1", 4, 10, 20, Floor, Ceiling, "0.25", Equal, Equal);
    test("-1", 4, 10, 20, Nearest, Nearest, "0.25", Equal, Equal);
    test("2", 3, 10, 20, Floor, Ceiling, "9.00", Equal, Equal);
    test("2", 3, 10, 20, Nearest, Nearest, "9.00", Equal, Equal);
    test("2", 4, 10, 20, Floor, Ceiling, "16.0", Equal, Equal);
    test("2", 4, 10, 20, Nearest, Nearest, "16.0", Equal, Equal);
    test("-3", 3, 10, 20, Floor, Ceiling, "0.03699", Less, Equal);
    test(
        "-3", 3, 10, 20, Nearest, Nearest, "0.037048", Greater, Equal,
    );
    test("-3", 4, 10, 20, Floor, Ceiling, "0.016", Equal, Equal);
    test("-3", 4, 10, 20, Nearest, Nearest, "0.016", Equal, Equal);
    test("1/2", 3, 10, 20, Floor, Ceiling, "1.730", Less, Equal);
    test("1/2", 3, 10, 20, Nearest, Nearest, "1.7324", Greater, Equal);
    test("1/2", 4, 10, 20, Floor, Ceiling, "2.0", Equal, Equal);
    test("1/2", 4, 10, 20, Nearest, Nearest, "2.0", Equal, Equal);
    test("-1/2", 3, 10, 20, Floor, Ceiling, "0.57715", Less, Equal);
    test("-1/2", 3, 10, 20, Nearest, Nearest, "0.57715", Less, Equal);
    test("-1/2", 4, 10, 20, Floor, Ceiling, "0.50", Equal, Equal);
    test("-1/2", 4, 10, 20, Nearest, Nearest, "0.50", Equal, Equal);
    test("3/2", 3, 10, 20, Floor, Ceiling, "5.1953", Less, Equal);
    test("3/2", 3, 10, 20, Nearest, Nearest, "5.1953", Less, Equal);
    test("3/2", 4, 10, 20, Floor, Ceiling, "8.0", Equal, Equal);
    test("3/2", 4, 10, 20, Nearest, Nearest, "8.0", Equal, Equal);
    test("2/3", 3, 10, 20, Floor, Ceiling, "2.078", Less, Equal);
    test("2/3", 3, 10, 20, Nearest, Nearest, "2.0820", Greater, Equal);
    test("2/3", 4, 10, 20, Floor, Ceiling, "2.5195", Less, Equal);
    test("2/3", 4, 10, 20, Nearest, Nearest, "2.5195", Less, Equal);
    test("-1/3", 3, 10, 20, Floor, Ceiling, "0.6934", Less, Equal);
    test("-1/3", 3, 10, 20, Nearest, Nearest, "0.6934", Less, Equal);
    test("-1/3", 4, 10, 20, Floor, Ceiling, "0.62988", Less, Equal);
    test("-1/3", 4, 10, 20, Nearest, Nearest, "0.62988", Less, Equal);
    test(
        "i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "0.45459+0.8905773i",
        Less,
        Greater,
    );
    test(
        "i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "0.45459+0.8905773i",
        Less,
        Greater,
    );
    test(
        "i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "0.18335+0.9830284i",
        Less,
        Greater,
    );
    test(
        "i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "0.18335+0.98302746i",
        Less,
        Less,
    );
    test(
        "-i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "0.45459-0.89057636i",
        Less,
        Greater,
    );
    test(
        "-i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "0.45459-0.8905773i",
        Less,
        Less,
    );
    test(
        "-i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "0.18335-0.98302746i",
        Less,
        Greater,
    );
    test(
        "-i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "0.18335-0.98302746i",
        Less,
        Greater,
    );
    test(
        "1/2+i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "0.7871+1.542526i",
        Less,
        Greater,
    );
    test(
        "1/2+i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "0.78809+1.5425243i",
        Greater,
        Less,
    );
    test(
        "1/2+i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "0.36670+1.966057i",
        Less,
        Greater,
    );
    test(
        "1/2+i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "0.36670+1.9660549i",
        Less,
        Less,
    );
    test(
        "20+i/3",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "3.255e9+1.24853e9i",
        Less,
        Greater,
    );
    test(
        "20+i/3",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "3.255e9+1.24853e9i",
        Less,
        Greater,
    );
    test(
        "20+i/3",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "9.835e11+4.901925e11i",
        Less,
        Greater,
    );
    test(
        "20+i/3",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "9.8462e11+4.9019198e11i",
        Greater,
        Less,
    );
    test(
        "-100+i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "8.820e-49+1.728010e-48i",
        Less,
        Greater,
    );
    test(
        "-100+i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "8.820e-49+1.728010e-48i",
        Less,
        Greater,
    );
    test(
        "-100+i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "1.1410e-61+6.117401e-61i",
        Less,
        Greater,
    );
    test(
        "-100+i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "1.1410e-61+6.1173949e-61i",
        Less,
        Less,
    );
    test(
        "-100+2i",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "-1.139e-48+1.571909e-48i",
        Less,
        Greater,
    );
    test(
        "-100+2i",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "-1.1373e-48+1.571909e-48i",
        Greater,
        Greater,
    );
    test(
        "-100+2i",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "-5.810e-61+2.2445593e-61i",
        Less,
        Greater,
    );
    test(
        "-100+2i",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "-5.8037e-61+2.2445593e-61i",
        Greater,
        Greater,
    );
    test("-100", 3, 10, 20, Floor, Ceiling, "1.9378e-48", Less, Equal);
    test(
        "-100",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "1.940e-48",
        Greater,
        Equal,
    );
    test("-100", 4, 10, 20, Floor, Ceiling, "6.2e-61", Equal, Equal);
    test("-100", 4, 10, 20, Nearest, Nearest, "6.2e-61", Equal, Equal);
    test(
        "1/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "1.0",
        Less,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "0.99902+8.666534e-31i",
        Less,
        Greater,
    );
    test(
        "i/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "1.0+8.6665192e-31i",
        Greater,
        Less,
    );
    test(
        "i/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "0.99902+1.093594e-30i",
        Less,
        Greater,
    );
    test(
        "i/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "1.0+1.0935927e-30i",
        Greater,
        Less,
    );
    test(
        "5+i/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "242.75+2.105966e-28i",
        Less,
        Greater,
    );
    test(
        "5+i/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "243.0+2.105966e-28i",
        Greater,
        Greater,
    );
    test(
        "5+i/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "1023.0+1.119840e-27i",
        Less,
        Greater,
    );
    test(
        "5+i/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "1.0e3+1.1198389e-27i",
        Greater,
        Less,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "0.1111-9.629462e-32i",
        Less,
        Greater,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "0.1111-9.6294710e-32i",
        Less,
        Less,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "0.062439-6.8349542e-32i",
        Less,
        Greater,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "0.062-6.8349542e-32i",
        Greater,
        Greater,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        3,
        10,
        20,
        Floor,
        Ceiling,
        "1.441+1.2499300e-30i",
        Less,
        Greater,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        3,
        10,
        20,
        Nearest,
        Nearest,
        "1.441+1.2499e-30i",
        Less,
        Less,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        4,
        10,
        20,
        Floor,
        Ceiling,
        "1.586+1.735973e-30i",
        Less,
        Greater,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        4,
        10,
        20,
        Nearest,
        Nearest,
        "1.5879+1.7359701e-30i",
        Greater,
        Less,
    );
    test("0", 0, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("0", 0, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("0", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("0", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("1", 0, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1", 0, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("1", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("-1", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("-1", 0, 10, 20, Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test("-1", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("-1", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("2", 0, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("2", 0, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("2", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("2", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("-3", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("-3", 0, 10, 20, Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test("-3", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("-3", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("1/2", 0, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1/2", 0, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1/2", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("1/2", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("-1/2", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test(
        "-1/2",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-1/2", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("-1/2", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("3/2", 0, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("3/2", 0, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("3/2", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("3/2", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("2/3", 0, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("2/3", 0, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("2/3", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("2/3", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("-1/3", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test(
        "-1/3",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-1/3", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("-1/3", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("i", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("i", 0, 10, 20, Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test("i", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("i", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("-i", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test("-i", 0, 10, 20, Nearest, Nearest, "NaN+NaN*i", Equal, Equal);
    test("-i", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("-i", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("1/2+i", 0, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("1/2+i", 0, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("1/2+i", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("1/2+i", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("20+i/3", 0, 10, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("20+i/3", 0, 10, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("20+i/3", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("20+i/3", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test(
        "-100+i",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-100+i",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-100+i", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("-100+i", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test(
        "-100+2i",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-100+2i",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-100+2i", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("-100+2i", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test("-100", 0, 10, 20, Floor, Ceiling, "NaN+NaN*i", Equal, Equal);
    test(
        "-100",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("-100", 1, 10, 20, Floor, Ceiling, "1.0", Equal, Equal);
    test("-100", 1, 10, 20, Nearest, Nearest, "1.0", Equal, Equal);
    test(
        "1/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        0,
        10,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        0,
        10,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        1,
        10,
        20,
        Floor,
        Ceiling,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        1,
        10,
        20,
        Nearest,
        Nearest,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-9/10+i",
        18446744073709551615,
        10,
        20,
        Floor,
        Ceiling,
        "4.2487e-18+1.6943289e-18i",
        Less,
        Greater,
    );
    test(
        "-9/10+i",
        18446744073709551615,
        10,
        20,
        Nearest,
        Nearest,
        "4.255e-18+1.6943289e-18i",
        Greater,
        Greater,
    );
    test(
        "-1/2-i",
        18446744073709551615,
        10,
        20,
        Floor,
        Ceiling,
        "2.1623e-10-8.6171847e-11i",
        Less,
        Greater,
    );
    test(
        "-1/2-i",
        18446744073709551615,
        10,
        20,
        Nearest,
        Nearest,
        "2.1623e-10-8.6171847e-11i",
        Less,
        Greater,
    );
    test("3/2", 4, 10, 20, Exact, Exact, "8.0", Equal, Equal);
    test("5", 3, 10, 20, Exact, Exact, "243.0", Equal, Equal);
    test("-3", 2, 10, 20, Exact, Exact, "0.12", Equal, Equal);
}

#[test]
fn test_unsigned_pow_gaussian_rational_prec() {
    let test = |s,
                base: u64,
                prec_re: u64,
                prec_im: u64,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_ref(
                base, &x, prec_re, prec_im,
            ),
            ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec(base, x, prec_re, prec_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("3/5-4i/7", 3, 1, 1, "2.0-1.0i", Greater, Greater);
    test(
        "3/5-4i/7",
        3,
        1,
        100,
        "2.0-1.135451057481510340494700842203i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        1,
        "1.564590590189865573232759861370-1.0i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        3,
        100,
        100,
        "1.564590590189865573232759861370-1.135451057481510340494700842203i",
        Less,
        Greater,
    );
    test("3/5-4i/7", 2, 10, 20, "1.398-0.58477688i", Greater, Less);
    test("3/5-4i/7", 4, 10, 20, "1.613-1.6354656i", Less, Less);
    test("3/5-4i/7", 7, 10, 20, "1.4238-2.8816414i", Greater, Less);
    test("3/5-4i/7", 10, 10, 20, "1.004-3.852303i", Less, Greater);
    test("3/5-4i/7", 27, 10, 20, "-2.2227-6.874680i", Less, Greater);
    test("3/5-4i/7", 100, 10, 20, "-13.828-7.7380142i", Greater, Less);
    test(
        "3/5-4i/7",
        1000,
        10,
        20,
        "-43.688+45.511780i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        20,
        "3.543e11-7.796346e10i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 0, 10, 20, "0.0", Equal, Equal);
    test("3/5-4i/7", 1, 10, 20, "1.0", Equal, Equal);
    test("0", 3, 10, 20, "1.0", Equal, Equal);
    test("0", 4, 10, 20, "1.0", Equal, Equal);
    test("1", 3, 10, 20, "3.0", Equal, Equal);
    test("1", 4, 10, 20, "4.0", Equal, Equal);
    test("-1", 3, 10, 20, "0.33350", Greater, Equal);
    test("-1", 4, 10, 20, "0.25", Equal, Equal);
    test("2", 3, 10, 20, "9.00", Equal, Equal);
    test("2", 4, 10, 20, "16.0", Equal, Equal);
    test("-3", 3, 10, 20, "0.037048", Greater, Equal);
    test("-3", 4, 10, 20, "0.016", Equal, Equal);
    test("1/2", 3, 10, 20, "1.7324", Greater, Equal);
    test("1/2", 4, 10, 20, "2.0", Equal, Equal);
    test("-1/2", 3, 10, 20, "0.57715", Less, Equal);
    test("-1/2", 4, 10, 20, "0.50", Equal, Equal);
    test("3/2", 3, 10, 20, "5.1953", Less, Equal);
    test("3/2", 4, 10, 20, "8.0", Equal, Equal);
    test("2/3", 3, 10, 20, "2.0820", Greater, Equal);
    test("2/3", 4, 10, 20, "2.5195", Less, Equal);
    test("-1/3", 3, 10, 20, "0.6934", Less, Equal);
    test("-1/3", 4, 10, 20, "0.62988", Less, Equal);
    test("i", 3, 10, 20, "0.45459+0.8905773i", Less, Greater);
    test("i", 4, 10, 20, "0.18335+0.98302746i", Less, Less);
    test("-i", 3, 10, 20, "0.45459-0.8905773i", Less, Less);
    test("-i", 4, 10, 20, "0.18335-0.98302746i", Less, Greater);
    test("1/2+i", 3, 10, 20, "0.78809+1.5425243i", Greater, Less);
    test("1/2+i", 4, 10, 20, "0.36670+1.9660549i", Less, Less);
    test("20+i/3", 3, 10, 20, "3.255e9+1.24853e9i", Less, Greater);
    test(
        "20+i/3",
        4,
        10,
        20,
        "9.8462e11+4.9019198e11i",
        Greater,
        Less,
    );
    test(
        "-100+i",
        3,
        10,
        20,
        "8.820e-49+1.728010e-48i",
        Less,
        Greater,
    );
    test("-100+i", 4, 10, 20, "1.1410e-61+6.1173949e-61i", Less, Less);
    test(
        "-100+2i",
        3,
        10,
        20,
        "-1.1373e-48+1.571909e-48i",
        Greater,
        Greater,
    );
    test(
        "-100+2i",
        4,
        10,
        20,
        "-5.8037e-61+2.2445593e-61i",
        Greater,
        Greater,
    );
    test("-100", 3, 10, 20, "1.940e-48", Greater, Equal);
    test("-100", 4, 10, 20, "6.2e-61", Equal, Equal);
    test(
        "1/1267650600228229401496703205376",
        3,
        10,
        20,
        "1.0",
        Less,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        4,
        10,
        20,
        "1.0",
        Less,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        3,
        10,
        20,
        "1.0+8.6665192e-31i",
        Greater,
        Less,
    );
    test(
        "i/1267650600228229401496703205376",
        4,
        10,
        20,
        "1.0+1.0935927e-30i",
        Greater,
        Less,
    );
    test(
        "5+i/1267650600228229401496703205376",
        3,
        10,
        20,
        "243.0+2.105966e-28i",
        Greater,
        Greater,
    );
    test(
        "5+i/1267650600228229401496703205376",
        4,
        10,
        20,
        "1.0e3+1.1198389e-27i",
        Greater,
        Less,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        3,
        10,
        20,
        "0.1111-9.6294710e-32i",
        Less,
        Less,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        4,
        10,
        20,
        "0.062-6.8349542e-32i",
        Greater,
        Greater,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        3,
        10,
        20,
        "1.441+1.2499e-30i",
        Less,
        Less,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        4,
        10,
        20,
        "1.5879+1.7359701e-30i",
        Greater,
        Less,
    );
    test("0", 0, 10, 20, "1.0", Equal, Equal);
    test("0", 1, 10, 20, "1.0", Equal, Equal);
    test("1", 0, 10, 20, "0.0", Equal, Equal);
    test("1", 1, 10, 20, "1.0", Equal, Equal);
    test("-1", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-1", 1, 10, 20, "1.0", Equal, Equal);
    test("2", 0, 10, 20, "0.0", Equal, Equal);
    test("2", 1, 10, 20, "1.0", Equal, Equal);
    test("-3", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-3", 1, 10, 20, "1.0", Equal, Equal);
    test("1/2", 0, 10, 20, "0.0", Equal, Equal);
    test("1/2", 1, 10, 20, "1.0", Equal, Equal);
    test("-1/2", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-1/2", 1, 10, 20, "1.0", Equal, Equal);
    test("3/2", 0, 10, 20, "0.0", Equal, Equal);
    test("3/2", 1, 10, 20, "1.0", Equal, Equal);
    test("2/3", 0, 10, 20, "0.0", Equal, Equal);
    test("2/3", 1, 10, 20, "1.0", Equal, Equal);
    test("-1/3", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-1/3", 1, 10, 20, "1.0", Equal, Equal);
    test("i", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("i", 1, 10, 20, "1.0", Equal, Equal);
    test("-i", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-i", 1, 10, 20, "1.0", Equal, Equal);
    test("1/2+i", 0, 10, 20, "0.0", Equal, Equal);
    test("1/2+i", 1, 10, 20, "1.0", Equal, Equal);
    test("20+i/3", 0, 10, 20, "0.0", Equal, Equal);
    test("20+i/3", 1, 10, 20, "1.0", Equal, Equal);
    test("-100+i", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-100+i", 1, 10, 20, "1.0", Equal, Equal);
    test("-100+2i", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-100+2i", 1, 10, 20, "1.0", Equal, Equal);
    test("-100", 0, 10, 20, "NaN+NaN*i", Equal, Equal);
    test("-100", 1, 10, 20, "1.0", Equal, Equal);
    test(
        "1/1267650600228229401496703205376",
        0,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/1267650600228229401496703205376",
        1,
        10,
        20,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        0,
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "i/1267650600228229401496703205376",
        1,
        10,
        20,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        0,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "5+i/1267650600228229401496703205376",
        1,
        10,
        20,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        0,
        10,
        20,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2-i/1267650600228229401496703205376",
        1,
        10,
        20,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        0,
        10,
        20,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "1/3+i/1267650600228229401496703205376",
        1,
        10,
        20,
        "1.0",
        Equal,
        Equal,
    );
    test(
        "-9/10+i",
        18446744073709551615,
        10,
        20,
        "4.255e-18+1.6943289e-18i",
        Greater,
        Greater,
    );
    test(
        "-1/2-i",
        18446744073709551615,
        10,
        20,
        "2.1623e-10-8.6171847e-11i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round(
        1,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round_ref(
        1,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_round_fail_3() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_round_fail_4() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round(
        1,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round_ref(
        1,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_round_fail_5() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_round_ref_fail_5() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_round_fail_6() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_round_ref_fail_6() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_fail_2() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec(
        1,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_ref_fail_2() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_ref(
        1,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_fail_3() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec(
        3,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_ref_fail_3() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_ref(
        3,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_fail_4() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec(
        1,
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn unsigned_pow_gaussian_rational_prec_ref_fail_4() {
    ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_ref(
        1,
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn unsigned_pow_gaussian_rational_prec_round_helper(
    (x, base, prec_re, prec_im, rm_re, rm_im): (
        GaussianRational,
        u64,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round_ref(
        base, &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round(
            base,
            x.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if base > 1 && x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round(
                base,
                (&x).conjugate(),
                prec_re,
                prec_im,
                rm_re,
                -rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `power_of_2_gaussian_rational`, if the base is 2
    if base == 2 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::power_of_2_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `power_of_10_gaussian_rational`, if the base is 10
    if base == 10 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::power_of_10_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - the power of the square of the base is the power of the base with twice the exponent
    if base > 1 && base < 0x1_0000_0000 && true && rm_re != Exact && rm_im != Exact {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round_ref(
                base * base,
                &x,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        let (z_alt_2, o_re_alt_2, o_im_alt_2) =
            ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round(
                base,
                &x * GaussianRational::TWO,
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        assert_eq!(z_alt, z_alt_2);
        assert_eq!(o_re_alt, o_re_alt_2);
        assert_eq!(o_im_alt, o_im_alt_2);
    }
    // - agrees with `gaussian_rational_pow_gaussian_rational`
    if true {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::gaussian_rational_pow_gaussian_rational_prec_round(
                GaussianRational::from(base),
                x.clone(),
                prec_re,
                prec_im,
                rm_re,
                rm_im,
            );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn unsigned_pow_gaussian_rational_prec_round_properties() {
    gaussian_rational_unsigned_pow_part_precs_and_rms_gen()
        .test_properties(unsigned_pow_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn unsigned_pow_gaussian_rational_prec_helper(
    (x, base, prec_re, prec_im): (GaussianRational, u64, u64, u64),
) {
    let (z, o_re, o_im) = ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_ref(
        base, &x, prec_re, prec_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec(
        base,
        x.clone(),
        prec_re,
        prec_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::unsigned_pow_gaussian_rational_prec_round_ref(
            base, &x, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn unsigned_pow_gaussian_rational_prec_properties() {
    gaussian_rational_unsigned_base_part_precs_gen()
        .test_properties(unsigned_pow_gaussian_rational_prec_helper);
}
