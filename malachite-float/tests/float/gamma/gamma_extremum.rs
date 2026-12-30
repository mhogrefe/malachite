// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Parity;
use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::basic::traits::{One, OneHalf};
use malachite_base::num::comparison::traits::{EqAbs, PartialOrdAbs};
use malachite_base::num::conversion::traits::{ExactFrom, FromSciString, RoundingFrom};
use malachite_base::num::float::NiceFloat;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::float::gamma::gamma_extremum::primitive_float_gamma_extremum;
use malachite_float::test_util::common::{
    assert_rounding_ordering_consistent, test_constant, to_hex_string,
};
use malachite_float::test_util::generators::natural_unsigned_rounding_mode_triple_gen_var_3;
use malachite_float::{BigExponentFloat, ComparableFloatRef, Float};
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::{natural_gen, natural_unsigned_pair_gen_var_7};
use malachite_q::Rational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_gamma_extremum_prec() {
    let test = |s, prec, out: &str, out_hex: &str, out_o: Ordering| {
        let n = Natural::from_str(s).unwrap();
        let (x_alt, o_alt) = Float::gamma_extremum_prec_ref(&n, prec);
        let (x, o) = Float::gamma_extremum_prec(n, prec);
        assert!(x_alt.is_valid());
        assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&x));
        assert_eq!(o_alt, o);
        assert!(x.is_valid());
        assert_eq!(x.to_string(), out);
        assert_eq!(to_hex_string(&x), out_hex);
        assert_eq!(o, out_o);
    };
    test("0", 1, "1.0", "0x1.0#1", Greater);
    test("0", 10, "0.88574", "0x0.e2c#10", Greater);
    test(
        "0",
        53,
        "0.88560319441088875",
        "0x0.e2b6e4153a5778#53",
        Greater,
    );
    test(
        "0",
        100,
        "0.88560319441088870027881590058221",
        "0x0.e2b6e4153a57746c428ab36a0#100",
        Less,
    );
    test("1", 1, "-4.0", "-0x4.0#1", Less);
    test("1", 10, "-3.5430", "-0x3.8b#10", Greater);
    test(
        "1",
        53,
        "-3.5446436111550050",
        "-0x3.8b6dc381e2d6a#53",
        Greater,
    );
    test(
        "1",
        100,
        "-3.5446436111550050891219639932750",
        "-0x3.8b6dc381e2d6a3ce7c0a85a88#100",
        Greater,
    );
    test("2", 1, "2.0", "0x2.0#1", Less);
    test("2", 10, "2.3008", "0x2.4d#10", Less);
    test("2", 53, "2.3024072583396800", "0x2.4d6a8fe4a456c#53", Less);
    test(
        "2",
        100,
        "2.3024072583396801358235820396244",
        "0x2.4d6a8fe4a456cc7510861e3e4#100",
        Greater,
    );
    test("3", 1, "-1.0", "-0x1.0#1", Less);
    test("3", 10, "-0.88770", "-0x0.e34#10", Greater);
    test(
        "3",
        53,
        "-0.88813635840124194",
        "-0x0.e35ce785b8cc68#53",
        Less,
    );
    test(
        "3",
        100,
        "-0.88813635840124192009552802939441",
        "-0x0.e35ce785b8cc6655b17aa4e57#100",
        Less,
    );
    test("10", 1, "1.9e-6", "0x0.00002#1", Less);
    test("10", 10, "2.1569e-6", "0x0.0000243#10", Less);
    test(
        "10",
        53,
        "2.1574161045228504e-6",
        "0x0.000024320817c69870#53",
        Less,
    );
    test(
        "10",
        100,
        "2.1574161045228505405031370206321e-6",
        "0x0.000024320817c6987095b689d029cc#100",
        Greater,
    );
    test("101", 1, "-1.1e-159", "-0x1.0E-132#1", Greater);
    test("101", 10, "-1.4270e-159", "-0x1.410E-132#10", Less);
    test(
        "101",
        53,
        "-1.4261840066520303e-159",
        "-0x1.40d05eb3fc777E-132#53",
        Greater,
    );
    test(
        "101",
        100,
        "-1.4261840066520302891019889606263e-159",
        "-0x1.40d05eb3fc77705677b217a14E-132#100",
        Less,
    );
    test("1000", 1, "5.2e-2567", "0x8.0E-2132#1", Greater);
    test("1000", 10, "4.8199e-2567", "0x7.5cE-2132#10", Less);
    test(
        "1000",
        53,
        "4.8209958563137317e-2567",
        "0x7.5c6dc98484bf4E-2132#53",
        Less,
    );
    test(
        "1000",
        100,
        "4.8209958563137318842328654868125e-2567",
        "0x7.5c6dc98484bf4f1791fb0d820E-2132#100",
        Less,
    );
    test("1000000", 1, "3.4e-5565708", "0x1.0E-4622220#1", Less);
    test(
        "1000000",
        10,
        "4.5862e-5565708",
        "0x1.578E-4622220#10",
        Greater,
    );
    test(
        "1000000",
        53,
        "4.5831161468812610e-5565708",
        "0x1.57447b69b05b2E-4622220#53",
        Greater,
    );
    test(
        "1000000",
        100,
        "4.5831161468812608207203945711451e-5565708",
        "0x1.57447b69b05b1c7e65bb7e6acE-4622220#100",
        Greater,
    );
    test(
        "0",
        1000,
        "0.8856031944108887002788159005825887332079515336699034488712001658751362274173963466647982\
        8021420359476751878157009704592336252233453643984811153671177846670829890565442671644249663\
        4340421413765951058166107942739619403037759968710297541821169996651016050764252703255276960\
        979205197448656167028368027921979",
        "0x0.e2b6e4153a57746c428ab36a079963b661a15d0b0d4f395795e51a1bdcd06aa2d498fd452f4337e3e7d49a\
        b37c36e6c5805ccca5da264685a41743e291653d041096d542a071ef48b94ef70cd562ecbd33ba270e31117e1ae\
        0a92feca342f4f1f9466b9ff904ede713b113e293b40a88e4ff7faa9801e359b4a153a340#1000",
        Greater,
    );
    test(
        "1",
        1000,
        "-3.544643611155005089121963993275582375201679325678189482631603155483359899848942985195367\
        6611592676133118259761982866718623601838866112069896228535185561006054563167620908053065614\
        1680938906297639930634990739274821202093150324800019862077451719816729742858896396536389524\
        847492632546951806818133365193245",
        "-0x3.8b6dc381e2d6a3ce7c0a85a88b23a14e4edca600e6bf255b18594788b5dee39b37570b990f109fc6acd50\
        fe2ea267c1f977c7a1f45a7d4b65f68d9c38c32dc6038dd68683fca78cdf605632cb4827f137e1a790dccf16fdc\
        a1cc54fef7d10de53a3ea0d9975d74a78ec62ceb4e6fb3b6b5db8fb79debdb5812b33979b4#1000",
        Greater,
    );
    test(
        "7",
        1000,
        "-0.001397396608949767301307488668798578517048780989756322803737406394929838229689319857042\
        5288525513397354000066946558945013744041873908250976634301340871598720693841508387383270871\
        5381211518581030133702245710329084642327221169705753778488751810787215912196558304765630334\
        972348251694320488739019910840314321",
        "-0x0.005b946cbc27af77be00947709c02b38c6f285e1f49c8084459ec127ecee8709100380705079f0fb23873\
        b3b5a1dba2404982debfdc63f251bf175935ddd84e781985dcf036f0543c6a403e15326b1f6f8084038cf5a41fa\
        52419a8f065dad929585f71a33db71c4f19c1f4cad08d840e211d701f72cc0381bf1316e0dce0#1000",
        Greater,
    );
}

// Table 5.4.1 of the DLMF, https://dlmf.nist.gov/5.4#T1
#[test]
fn test_gamma_extremum_table() {
    for (n, out) in [
        (0u32, "0.885603194410889"),
        (1, "-3.544643611155005"),
        (2, "2.302407258339680"),
        (3, "-0.888136358401241"),
        (4, "0.245127539834366"),
        (5, "-0.052779639587319"),
        (6, "0.009324594482614"),
        (7, "-0.001397396608949"),
        (8, "0.000181878444909"),
        (9, "-0.000020925290446"),
        (10, "0.000002157416104"),
    ] {
        let x = Rational::exact_from(&Float::gamma_extremum_prec(Natural::from(n), 100).0);
        // The table is rounded to 15 digits after the point.
        let difference = x - Rational::from_sci_string(out).unwrap();
        assert!(difference.lt_abs(&Rational::from_sci_string("1.0e-15").unwrap()));
    }
}

#[test]
fn test_gamma_extremum_prec_round() {
    let test = |s, prec, rm, out: &str, out_hex: &str, out_o: Ordering| {
        let n = Natural::from_str(s).unwrap();
        let (x_alt, o_alt) = Float::gamma_extremum_prec_round_ref(&n, prec, rm);
        let (x, o) = Float::gamma_extremum_prec_round(n, prec, rm);
        assert!(x_alt.is_valid());
        assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&x));
        assert_eq!(o_alt, o);
        assert!(x.is_valid());
        assert_eq!(x.to_string(), out);
        assert_eq!(to_hex_string(&x), out_hex);
        assert_eq!(o, out_o);
    };
    test("0", 1, Floor, "0.50", "0x0.8#1", Less);
    test("0", 1, Ceiling, "1.0", "0x1.0#1", Greater);
    test("0", 1, Down, "0.50", "0x0.8#1", Less);
    test("0", 1, Up, "1.0", "0x1.0#1", Greater);
    test("0", 1, Nearest, "1.0", "0x1.0#1", Greater);
    test("0", 10, Floor, "0.88477", "0x0.e28#10", Less);
    test("0", 10, Ceiling, "0.88574", "0x0.e2c#10", Greater);
    test("0", 10, Down, "0.88477", "0x0.e28#10", Less);
    test("0", 10, Up, "0.88574", "0x0.e2c#10", Greater);
    test("0", 10, Nearest, "0.88574", "0x0.e2c#10", Greater);
    test(
        "0",
        100,
        Floor,
        "0.88560319441088870027881590058221",
        "0x0.e2b6e4153a57746c428ab36a0#100",
        Less,
    );
    test(
        "0",
        100,
        Ceiling,
        "0.88560319441088870027881590058300",
        "0x0.e2b6e4153a57746c428ab36a1#100",
        Greater,
    );
    test(
        "0",
        100,
        Down,
        "0.88560319441088870027881590058221",
        "0x0.e2b6e4153a57746c428ab36a0#100",
        Less,
    );
    test(
        "0",
        100,
        Up,
        "0.88560319441088870027881590058300",
        "0x0.e2b6e4153a57746c428ab36a1#100",
        Greater,
    );
    test(
        "0",
        100,
        Nearest,
        "0.88560319441088870027881590058221",
        "0x0.e2b6e4153a57746c428ab36a0#100",
        Less,
    );
    test("1", 1, Floor, "-4.0", "-0x4.0#1", Less);
    test("1", 1, Ceiling, "-2.0", "-0x2.0#1", Greater);
    test("1", 1, Down, "-2.0", "-0x2.0#1", Greater);
    test("1", 1, Up, "-4.0", "-0x4.0#1", Less);
    test("1", 1, Nearest, "-4.0", "-0x4.0#1", Less);
    test("1", 10, Floor, "-3.5469", "-0x3.8c#10", Less);
    test("1", 10, Ceiling, "-3.5430", "-0x3.8b#10", Greater);
    test("1", 10, Down, "-3.5430", "-0x3.8b#10", Greater);
    test("1", 10, Up, "-3.5469", "-0x3.8c#10", Less);
    test("1", 10, Nearest, "-3.5430", "-0x3.8b#10", Greater);
    test(
        "1",
        100,
        Floor,
        "-3.5446436111550050891219639932782",
        "-0x3.8b6dc381e2d6a3ce7c0a85a8c#100",
        Less,
    );
    test(
        "1",
        100,
        Ceiling,
        "-3.5446436111550050891219639932750",
        "-0x3.8b6dc381e2d6a3ce7c0a85a88#100",
        Greater,
    );
    test(
        "1",
        100,
        Down,
        "-3.5446436111550050891219639932750",
        "-0x3.8b6dc381e2d6a3ce7c0a85a88#100",
        Greater,
    );
    test(
        "1",
        100,
        Up,
        "-3.5446436111550050891219639932782",
        "-0x3.8b6dc381e2d6a3ce7c0a85a8c#100",
        Less,
    );
    test(
        "1",
        100,
        Nearest,
        "-3.5446436111550050891219639932750",
        "-0x3.8b6dc381e2d6a3ce7c0a85a88#100",
        Greater,
    );
    test("2", 1, Floor, "2.0", "0x2.0#1", Less);
    test("2", 1, Ceiling, "4.0", "0x4.0#1", Greater);
    test("2", 1, Down, "2.0", "0x2.0#1", Less);
    test("2", 1, Up, "4.0", "0x4.0#1", Greater);
    test("2", 1, Nearest, "2.0", "0x2.0#1", Less);
    test("2", 10, Floor, "2.3008", "0x2.4d#10", Less);
    test("2", 10, Ceiling, "2.3047", "0x2.4e#10", Greater);
    test("2", 10, Down, "2.3008", "0x2.4d#10", Less);
    test("2", 10, Up, "2.3047", "0x2.4e#10", Greater);
    test("2", 10, Nearest, "2.3008", "0x2.4d#10", Less);
    test(
        "2",
        100,
        Floor,
        "2.3024072583396801358235820396212",
        "0x2.4d6a8fe4a456cc7510861e3e0#100",
        Less,
    );
    test(
        "2",
        100,
        Ceiling,
        "2.3024072583396801358235820396244",
        "0x2.4d6a8fe4a456cc7510861e3e4#100",
        Greater,
    );
    test(
        "2",
        100,
        Down,
        "2.3024072583396801358235820396212",
        "0x2.4d6a8fe4a456cc7510861e3e0#100",
        Less,
    );
    test(
        "2",
        100,
        Up,
        "2.3024072583396801358235820396244",
        "0x2.4d6a8fe4a456cc7510861e3e4#100",
        Greater,
    );
    test(
        "2",
        100,
        Nearest,
        "2.3024072583396801358235820396244",
        "0x2.4d6a8fe4a456cc7510861e3e4#100",
        Greater,
    );
    test("3", 1, Floor, "-1.0", "-0x1.0#1", Less);
    test("3", 1, Ceiling, "-0.50", "-0x0.8#1", Greater);
    test("3", 1, Down, "-0.50", "-0x0.8#1", Greater);
    test("3", 1, Up, "-1.0", "-0x1.0#1", Less);
    test("3", 1, Nearest, "-1.0", "-0x1.0#1", Less);
    test("3", 10, Floor, "-0.88867", "-0x0.e38#10", Less);
    test("3", 10, Ceiling, "-0.88770", "-0x0.e34#10", Greater);
    test("3", 10, Down, "-0.88770", "-0x0.e34#10", Greater);
    test("3", 10, Up, "-0.88867", "-0x0.e38#10", Less);
    test("3", 10, Nearest, "-0.88770", "-0x0.e34#10", Greater);
    test(
        "3",
        100,
        Floor,
        "-0.88813635840124192009552802939441",
        "-0x0.e35ce785b8cc6655b17aa4e57#100",
        Less,
    );
    test(
        "3",
        100,
        Ceiling,
        "-0.88813635840124192009552802939362",
        "-0x0.e35ce785b8cc6655b17aa4e56#100",
        Greater,
    );
    test(
        "3",
        100,
        Down,
        "-0.88813635840124192009552802939362",
        "-0x0.e35ce785b8cc6655b17aa4e56#100",
        Greater,
    );
    test(
        "3",
        100,
        Up,
        "-0.88813635840124192009552802939441",
        "-0x0.e35ce785b8cc6655b17aa4e57#100",
        Less,
    );
    test(
        "3",
        100,
        Nearest,
        "-0.88813635840124192009552802939441",
        "-0x0.e35ce785b8cc6655b17aa4e57#100",
        Less,
    );
    test("10", 1, Floor, "1.9e-6", "0x0.00002#1", Less);
    test("10", 1, Ceiling, "3.8e-6", "0x0.00004#1", Greater);
    test("10", 1, Down, "1.9e-6", "0x0.00002#1", Less);
    test("10", 1, Up, "3.8e-6", "0x0.00004#1", Greater);
    test("10", 1, Nearest, "1.9e-6", "0x0.00002#1", Less);
    test("10", 10, Floor, "2.1569e-6", "0x0.0000243#10", Less);
    test("10", 10, Ceiling, "2.1607e-6", "0x0.0000244#10", Greater);
    test("10", 10, Down, "2.1569e-6", "0x0.0000243#10", Less);
    test("10", 10, Up, "2.1607e-6", "0x0.0000244#10", Greater);
    test("10", 10, Nearest, "2.1569e-6", "0x0.0000243#10", Less);
    test(
        "10",
        100,
        Floor,
        "2.1574161045228505405031370206291e-6",
        "0x0.000024320817c6987095b689d029c8#100",
        Less,
    );
    test(
        "10",
        100,
        Ceiling,
        "2.1574161045228505405031370206321e-6",
        "0x0.000024320817c6987095b689d029cc#100",
        Greater,
    );
    test(
        "10",
        100,
        Down,
        "2.1574161045228505405031370206291e-6",
        "0x0.000024320817c6987095b689d029c8#100",
        Less,
    );
    test(
        "10",
        100,
        Up,
        "2.1574161045228505405031370206321e-6",
        "0x0.000024320817c6987095b689d029cc#100",
        Greater,
    );
    test(
        "10",
        100,
        Nearest,
        "2.1574161045228505405031370206321e-6",
        "0x0.000024320817c6987095b689d029cc#100",
        Greater,
    );
    test("101", 1, Floor, "-2.3e-159", "-0x2.0E-132#1", Less);
    test("101", 1, Ceiling, "-1.1e-159", "-0x1.0E-132#1", Greater);
    test("101", 1, Down, "-1.1e-159", "-0x1.0E-132#1", Greater);
    test("101", 1, Up, "-2.3e-159", "-0x2.0E-132#1", Less);
    test("101", 1, Nearest, "-1.1e-159", "-0x1.0E-132#1", Greater);
    test("101", 10, Floor, "-1.4270e-159", "-0x1.410E-132#10", Less);
    test(
        "101",
        10,
        Ceiling,
        "-1.4248e-159",
        "-0x1.408E-132#10",
        Greater,
    );
    test("101", 10, Down, "-1.4248e-159", "-0x1.408E-132#10", Greater);
    test("101", 10, Up, "-1.4270e-159", "-0x1.410E-132#10", Less);
    test("101", 10, Nearest, "-1.4270e-159", "-0x1.410E-132#10", Less);
    test(
        "101",
        100,
        Floor,
        "-1.4261840066520302891019889606263e-159",
        "-0x1.40d05eb3fc77705677b217a14E-132#100",
        Less,
    );
    test(
        "101",
        100,
        Ceiling,
        "-1.4261840066520302891019889606245e-159",
        "-0x1.40d05eb3fc77705677b217a12E-132#100",
        Greater,
    );
    test(
        "101",
        100,
        Down,
        "-1.4261840066520302891019889606245e-159",
        "-0x1.40d05eb3fc77705677b217a12E-132#100",
        Greater,
    );
    test(
        "101",
        100,
        Up,
        "-1.4261840066520302891019889606263e-159",
        "-0x1.40d05eb3fc77705677b217a14E-132#100",
        Less,
    );
    test(
        "101",
        100,
        Nearest,
        "-1.4261840066520302891019889606263e-159",
        "-0x1.40d05eb3fc77705677b217a14E-132#100",
        Less,
    );
    test("1000", 1, Floor, "2.6e-2567", "0x4.0E-2132#1", Less);
    test("1000", 1, Ceiling, "5.2e-2567", "0x8.0E-2132#1", Greater);
    test("1000", 1, Down, "2.6e-2567", "0x4.0E-2132#1", Less);
    test("1000", 1, Up, "5.2e-2567", "0x8.0E-2132#1", Greater);
    test("1000", 1, Nearest, "5.2e-2567", "0x8.0E-2132#1", Greater);
    test("1000", 10, Floor, "4.8199e-2567", "0x7.5cE-2132#10", Less);
    test(
        "1000",
        10,
        Ceiling,
        "4.8250e-2567",
        "0x7.5eE-2132#10",
        Greater,
    );
    test("1000", 10, Down, "4.8199e-2567", "0x7.5cE-2132#10", Less);
    test("1000", 10, Up, "4.8250e-2567", "0x7.5eE-2132#10", Greater);
    test("1000", 10, Nearest, "4.8199e-2567", "0x7.5cE-2132#10", Less);
    test(
        "1000",
        100,
        Floor,
        "4.8209958563137318842328654868125e-2567",
        "0x7.5c6dc98484bf4f1791fb0d820E-2132#100",
        Less,
    );
    test(
        "1000",
        100,
        Ceiling,
        "4.8209958563137318842328654868166e-2567",
        "0x7.5c6dc98484bf4f1791fb0d828E-2132#100",
        Greater,
    );
    test(
        "1000",
        100,
        Down,
        "4.8209958563137318842328654868125e-2567",
        "0x7.5c6dc98484bf4f1791fb0d820E-2132#100",
        Less,
    );
    test(
        "1000",
        100,
        Up,
        "4.8209958563137318842328654868166e-2567",
        "0x7.5c6dc98484bf4f1791fb0d828E-2132#100",
        Greater,
    );
    test(
        "1000",
        100,
        Nearest,
        "4.8209958563137318842328654868125e-2567",
        "0x7.5c6dc98484bf4f1791fb0d820E-2132#100",
        Less,
    );
    test(
        "1000000",
        1,
        Floor,
        "3.4e-5565708",
        "0x1.0E-4622220#1",
        Less,
    );
    test(
        "1000000",
        1,
        Ceiling,
        "6.8e-5565708",
        "0x2.0E-4622220#1",
        Greater,
    );
    test("1000000", 1, Down, "3.4e-5565708", "0x1.0E-4622220#1", Less);
    test(
        "1000000",
        1,
        Up,
        "6.8e-5565708",
        "0x2.0E-4622220#1",
        Greater,
    );
    test(
        "1000000",
        1,
        Nearest,
        "3.4e-5565708",
        "0x1.0E-4622220#1",
        Less,
    );
    test(
        "1000000",
        10,
        Floor,
        "4.5795e-5565708",
        "0x1.570E-4622220#10",
        Less,
    );
    test(
        "1000000",
        10,
        Ceiling,
        "4.5862e-5565708",
        "0x1.578E-4622220#10",
        Greater,
    );
    test(
        "1000000",
        10,
        Down,
        "4.5795e-5565708",
        "0x1.570E-4622220#10",
        Less,
    );
    test(
        "1000000",
        10,
        Up,
        "4.5862e-5565708",
        "0x1.578E-4622220#10",
        Greater,
    );
    test(
        "1000000",
        10,
        Nearest,
        "4.5862e-5565708",
        "0x1.578E-4622220#10",
        Greater,
    );
    test(
        "1000000",
        100,
        Floor,
        "4.5831161468812608207203945711397e-5565708",
        "0x1.57447b69b05b1c7e65bb7e6aaE-4622220#100",
        Less,
    );
    test(
        "1000000",
        100,
        Ceiling,
        "4.5831161468812608207203945711451e-5565708",
        "0x1.57447b69b05b1c7e65bb7e6acE-4622220#100",
        Greater,
    );
    test(
        "1000000",
        100,
        Down,
        "4.5831161468812608207203945711397e-5565708",
        "0x1.57447b69b05b1c7e65bb7e6aaE-4622220#100",
        Less,
    );
    test(
        "1000000",
        100,
        Up,
        "4.5831161468812608207203945711451e-5565708",
        "0x1.57447b69b05b1c7e65bb7e6acE-4622220#100",
        Greater,
    );
    test(
        "1000000",
        100,
        Nearest,
        "4.5831161468812608207203945711451e-5565708",
        "0x1.57447b69b05b1c7e65bb7e6acE-4622220#100",
        Greater,
    );
    // underflow
    test("100000000000000000000", 10, Floor, "0.0", "0x0.0", Less);
    test(
        "100000000000000000000",
        10,
        Ceiling,
        "2.3826e-323228497",
        "0x1.000E-268435456#10",
        Greater,
    );
    test("100000000000000000000", 10, Down, "0.0", "0x0.0", Less);
    test(
        "100000000000000000000",
        10,
        Up,
        "2.3826e-323228497",
        "0x1.000E-268435456#10",
        Greater,
    );
    test("100000000000000000000", 10, Nearest, "0.0", "0x0.0", Less);
    test(
        "67108863",
        10,
        Floor,
        "-2.3826e-323228497",
        "-0x1.000E-268435456#10",
        Less,
    );
    test("67108863", 10, Ceiling, "-0.0", "-0x0.0", Greater);
    test("67108863", 10, Down, "-0.0", "-0x0.0", Greater);
    test(
        "67108863",
        10,
        Up,
        "-2.3826e-323228497",
        "-0x1.000E-268435456#10",
        Less,
    );
    test("67108863", 10, Nearest, "-0.0", "-0x0.0", Greater);
    test("67108864", 10, Floor, "0.0", "0x0.0", Less);
    test(
        "67108864",
        10,
        Ceiling,
        "2.3826e-323228497",
        "0x1.000E-268435456#10",
        Greater,
    );
    test("67108864", 10, Down, "0.0", "0x0.0", Less);
    test(
        "67108864",
        10,
        Up,
        "2.3826e-323228497",
        "0x1.000E-268435456#10",
        Greater,
    );
    test("67108864", 10, Nearest, "0.0", "0x0.0", Less);
    test(
        "67108865",
        10,
        Floor,
        "-2.3826e-323228497",
        "-0x1.000E-268435456#10",
        Less,
    );
    test("67108865", 10, Ceiling, "-0.0", "-0x0.0", Greater);
    test("67108865", 10, Down, "-0.0", "-0x0.0", Greater);
    test(
        "67108865",
        10,
        Up,
        "-2.3826e-323228497",
        "-0x1.000E-268435456#10",
        Less,
    );
    test("67108865", 10, Nearest, "-0.0", "-0x0.0", Greater);
}

// Approximations that are rounded down are prefixes of one another.
#[test]
fn test_gamma_extremum_prefixes() {
    for n in ["0", "2", "1000"] {
        let n = Natural::from_str(n).unwrap();
        test_constant(
            |prec, rm| Float::gamma_extremum_prec_round_ref(&n, prec, rm),
            300,
        );
    }
    // The extrema with odd indices are negative.
    for n in ["1", "3", "1001"] {
        let n = Natural::from_str(n).unwrap();
        test_constant(
            |prec, rm| {
                let (x, o) = Float::gamma_extremum_prec_round_ref(&n, prec, -rm);
                (-x, o.reverse())
            },
            300,
        );
    }
}

#[test]
#[should_panic]
fn gamma_extremum_prec_fail() {
    Float::gamma_extremum_prec(Natural::ONE, 0);
}

#[test]
#[should_panic]
fn gamma_extremum_prec_ref_fail() {
    Float::gamma_extremum_prec_ref(&Natural::ONE, 0);
}

#[test]
#[should_panic]
fn gamma_extremum_prec_round_fail_1() {
    Float::gamma_extremum_prec_round(Natural::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn gamma_extremum_prec_round_ref_fail_1() {
    Float::gamma_extremum_prec_round_ref(&Natural::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn gamma_extremum_prec_round_fail_2() {
    Float::gamma_extremum_prec_round(Natural::ONE, 10, Exact);
}

#[test]
#[should_panic]
fn gamma_extremum_prec_round_ref_fail_2() {
    Float::gamma_extremum_prec_round_ref(&Natural::ONE, 10, Exact);
}

#[allow(clippy::type_repetition_in_bounds)]
fn verify_primitive_float_gamma_extremum<T: PrimitiveFloat>(n: &Natural)
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    let x = primitive_float_gamma_extremum::<T>(n);
    if x.is_normal() {
        let y = Float::gamma_extremum_prec_ref(n, T::MANTISSA_WIDTH + 1).0;
        assert_eq!(NiceFloat(x), NiceFloat(T::exact_from(&y)));
    } else {
        assert!(x.abs() <= T::MIN_POSITIVE_NORMAL);
    }
    assert_eq!(x.is_sign_negative(), n.odd());
}

#[test]
#[allow(clippy::type_repetition_in_bounds)]
fn test_primitive_float_gamma_extremum() {
    fn test<T: PrimitiveFloat>(s: &str, out: T)
    where
        Float: PartialOrd<T>,
        for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
    {
        let n = Natural::from_str(s).unwrap();
        assert_eq!(
            NiceFloat(primitive_float_gamma_extremum::<T>(&n)),
            NiceFloat(out)
        );
    }
    test::<f32>("0", 0.8856032);
    test::<f32>("1", -3.5446436);
    test::<f32>("2", 2.3024073);
    test::<f32>("3", -0.8881364);
    test::<f32>("10", 0.000002157416);
    test::<f32>("33", -1.225871e-36);
    test::<f32>("34", 3.6302702e-38);
    test::<f32>("35", -1.0441e-39);
    test::<f32>("36", 2.9189e-41);
    test::<f32>("37", -7.93e-43);
    test::<f32>("38", 2.1e-44);
    test::<f32>("1000", 0.0);
    test::<f32>("1001", -0.0);
    test::<f64>("0", 0.8856031944108887);
    test::<f64>("1", -3.544643611155005);
    test::<f64>("2", 2.30240725833968);
    test::<f64>("3", -0.8881363584012419);
    test::<f64>("10", 2.1574161045228504e-6);
    test::<f64>("100", 1.4377317593398912e-157);
    test::<f64>("170", 2.0360802730082798e-306);
    test::<f64>("171", -1.191907307529519e-308);
    test::<f64>("172", 6.936729270626e-311);
    test::<f64>("177", -4.25e-322);
    test::<f64>("178", 0.0);
    test::<f64>("100000000000000000000", 0.0);
    test::<f64>("100000000000000000001", -0.0);
}

#[allow(clippy::needless_pass_by_value)]
fn gamma_extremum_prec_round_helper(n: Natural, prec: u64, rm: RoundingMode) {
    let (x, o) = Float::gamma_extremum_prec_round_ref(&n, prec, rm);
    assert!(x.is_valid());
    let (x_alt, o_alt) = Float::gamma_extremum_prec_round(n.clone(), prec, rm);
    assert_eq!(ComparableFloatRef(&x_alt), ComparableFloatRef(&x));
    assert_eq!(o_alt, o);
    assert_rounding_ordering_consistent(&x, rm, o);

    // - the sign is that of (-1)^n
    assert_eq!(x.is_sign_negative(), n.odd());

    // - the result agrees with that of `BigExponentFloat`
    if n < 40000000u32 {
        assert_eq!(x.get_prec(), Some(prec));
        let (y, y_o) = BigExponentFloat::gamma_extremum_prec_round(n, prec, rm);
        assert_eq!(BigExponentFloat::from(&x), y);
        assert_eq!(o, y_o);
    } else if n > 50000000u32 {
        // - the result underflows if n is large
        assert!(x == 0u32 || x.eq_abs(&Float::MIN_POSITIVE));
    }
}

#[test]
fn gamma_extremum_prec_round_properties() {
    natural_unsigned_rounding_mode_triple_gen_var_3()
        .test_properties(|(n, prec, rm)| gamma_extremum_prec_round_helper(n, prec, rm));
}

#[test]
fn gamma_extremum_prec_properties() {
    natural_unsigned_pair_gen_var_7().test_properties(|(n, prec)| {
        let (x, o) = Float::gamma_extremum_prec_ref(&n, prec);
        assert!(x.is_valid());
        let (x_alt, o_alt) = Float::gamma_extremum_prec(n.clone(), prec);
        assert_eq!(ComparableFloatRef(&x), ComparableFloatRef(&x_alt));
        assert_eq!(o, o_alt);
        let (x_alt, o_alt) = Float::gamma_extremum_prec_round_ref(&n, prec, Nearest);
        assert_eq!(ComparableFloatRef(&x), ComparableFloatRef(&x_alt));
        assert_eq!(o, o_alt);

        // - the absolute value is at most that of the gamma function in the middle of the interval
        if n != 0u32 && n < 40000000u32 {
            let middle = Float::ONE_HALF - Float::from_natural_prec(n, 100).0;
            let y = middle.gamma_prec_round(prec, Up).0;
            assert!(x.le_abs(&y));
        }
    });
}

#[test]
fn primitive_float_gamma_extremum_properties() {
    natural_gen().test_properties(|n| {
        verify_primitive_float_gamma_extremum::<f32>(&n);
        verify_primitive_float_gamma_extremum::<f64>(&n);
    });
}
