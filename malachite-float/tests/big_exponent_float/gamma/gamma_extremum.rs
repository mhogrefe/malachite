// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Abs, PowerOf2};
use malachite_base::num::basic::traits::One;
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::BigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::big_exponent_float::gamma::gamma_extremum::gamma_extremum_bracket;
use malachite_float::test_util::generators::natural_unsigned_rounding_mode_triple_gen_var_3;
use malachite_nz::natural::Natural;
use malachite_nz::test_util::generators::natural_unsigned_pair_gen_var_7;
use std::cmp::Ordering::{self, *};

#[test]
fn test_gamma_extremum_prec_round() {
    let test = |s, prec, rm: RoundingMode, out: &str, out_hex: &str, out_o: Ordering| {
        let n = Natural::from_str(s).unwrap();
        let (x_alt, o_alt) = BigExponentFloat::gamma_extremum_prec_round_ref(&n, prec, rm);
        let (x, o) = BigExponentFloat::gamma_extremum_prec_round(n, prec, rm);
        assert!(x_alt.is_valid());
        assert_eq!(
            ComparableBigExponentFloatRef(&x_alt),
            ComparableBigExponentFloatRef(&x)
        );
        assert_eq!(o_alt, o);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_gamma_extremum",
            "BigExponentFloat::gamma_extremum_prec_round({s}, {prec}, {rm}) = ({x:?}, {o:?})"
        );
        oracle_row!(
            "flint",
            "arf_gamma",
            "BigExponentFloat::gamma_extremum_prec_round({s}, {prec}, {rm}) = ({x:?}, {o:?})"
        );
        assert!(x.is_valid());
        assert_eq!(x.to_string(), out);
        assert_eq!(format!("{x:?}"), out_hex);
        assert_eq!(o, out_o);
    };
    test("0", 1, Floor, "0.50", "0x0.8", Less);
    test("0", 1, Ceiling, "1.0", "0x1.0", Greater);
    test("0", 1, Down, "0.50", "0x0.8", Less);
    test("0", 1, Up, "1.0", "0x1.0", Greater);
    test("0", 1, Nearest, "1.0", "0x1.0", Greater);
    test("0", 10, Floor, "0.8848", "0x0.e28", Less);
    test("0", 10, Ceiling, "0.88574", "0x0.e2c", Greater);
    test("0", 10, Down, "0.8848", "0x0.e28", Less);
    test("0", 10, Up, "0.88574", "0x0.e2c", Greater);
    test("0", 10, Nearest, "0.88574", "0x0.e2c", Greater);
    test(
        "0",
        100,
        Floor,
        "0.885603194410888700278815900582",
        "0x0.e2b6e4153a57746c428ab36a",
        Less,
    );
    test(
        "0",
        100,
        Ceiling,
        "0.88560319441088870027881590058300",
        "0x0.e2b6e4153a57746c428ab36a1",
        Greater,
    );
    test(
        "0",
        100,
        Down,
        "0.885603194410888700278815900582",
        "0x0.e2b6e4153a57746c428ab36a",
        Less,
    );
    test(
        "0",
        100,
        Up,
        "0.88560319441088870027881590058300",
        "0x0.e2b6e4153a57746c428ab36a1",
        Greater,
    );
    test(
        "0",
        100,
        Nearest,
        "0.885603194410888700278815900582",
        "0x0.e2b6e4153a57746c428ab36a",
        Less,
    );
    test("1", 1, Floor, "-4.0", "-0x4.0", Less);
    test("1", 1, Ceiling, "-2.0", "-0x2.0", Greater);
    test("1", 1, Down, "-2.0", "-0x2.0", Greater);
    test("1", 1, Up, "-4.0", "-0x4.0", Less);
    test("1", 1, Nearest, "-4.0", "-0x4.0", Less);
    test("1", 10, Floor, "-3.547", "-0x3.8c", Less);
    test("1", 10, Ceiling, "-3.5430", "-0x3.8b", Greater);
    test("1", 10, Down, "-3.5430", "-0x3.8b", Greater);
    test("1", 10, Up, "-3.547", "-0x3.8c", Less);
    test("1", 10, Nearest, "-3.5430", "-0x3.8b", Greater);
    test(
        "1",
        100,
        Floor,
        "-3.5446436111550050891219639932782",
        "-0x3.8b6dc381e2d6a3ce7c0a85a8c",
        Less,
    );
    test(
        "1",
        100,
        Ceiling,
        "-3.544643611155005089121963993275",
        "-0x3.8b6dc381e2d6a3ce7c0a85a88",
        Greater,
    );
    test(
        "1",
        100,
        Down,
        "-3.544643611155005089121963993275",
        "-0x3.8b6dc381e2d6a3ce7c0a85a88",
        Greater,
    );
    test(
        "1",
        100,
        Up,
        "-3.5446436111550050891219639932782",
        "-0x3.8b6dc381e2d6a3ce7c0a85a8c",
        Less,
    );
    test(
        "1",
        100,
        Nearest,
        "-3.544643611155005089121963993275",
        "-0x3.8b6dc381e2d6a3ce7c0a85a88",
        Greater,
    );
    test("2", 1, Floor, "2.0", "0x2.0", Less);
    test("2", 1, Ceiling, "4.0", "0x4.0", Greater);
    test("2", 1, Down, "2.0", "0x2.0", Less);
    test("2", 1, Up, "4.0", "0x4.0", Greater);
    test("2", 1, Nearest, "2.0", "0x2.0", Less);
    test("2", 10, Floor, "2.3008", "0x2.4d", Less);
    test("2", 10, Ceiling, "2.305", "0x2.4e", Greater);
    test("2", 10, Down, "2.3008", "0x2.4d", Less);
    test("2", 10, Up, "2.305", "0x2.4e", Greater);
    test("2", 10, Nearest, "2.3008", "0x2.4d", Less);
    test(
        "2",
        100,
        Floor,
        "2.302407258339680135823582039621",
        "0x2.4d6a8fe4a456cc7510861e3e",
        Less,
    );
    test(
        "2",
        100,
        Ceiling,
        "2.3024072583396801358235820396244",
        "0x2.4d6a8fe4a456cc7510861e3e4",
        Greater,
    );
    test(
        "2",
        100,
        Down,
        "2.302407258339680135823582039621",
        "0x2.4d6a8fe4a456cc7510861e3e",
        Less,
    );
    test(
        "2",
        100,
        Up,
        "2.3024072583396801358235820396244",
        "0x2.4d6a8fe4a456cc7510861e3e4",
        Greater,
    );
    test(
        "2",
        100,
        Nearest,
        "2.3024072583396801358235820396244",
        "0x2.4d6a8fe4a456cc7510861e3e4",
        Greater,
    );
    test("3", 1, Floor, "-1.0", "-0x1.0", Less);
    test("3", 1, Ceiling, "-0.50", "-0x0.8", Greater);
    test("3", 1, Down, "-0.50", "-0x0.8", Greater);
    test("3", 1, Up, "-1.0", "-0x1.0", Less);
    test("3", 1, Nearest, "-1.0", "-0x1.0", Less);
    test("3", 10, Floor, "-0.8887", "-0x0.e38", Less);
    test("3", 10, Ceiling, "-0.88770", "-0x0.e34", Greater);
    test("3", 10, Down, "-0.88770", "-0x0.e34", Greater);
    test("3", 10, Up, "-0.8887", "-0x0.e38", Less);
    test("3", 10, Nearest, "-0.88770", "-0x0.e34", Greater);
    test(
        "3",
        100,
        Floor,
        "-0.88813635840124192009552802939441",
        "-0x0.e35ce785b8cc6655b17aa4e57",
        Less,
    );
    test(
        "3",
        100,
        Ceiling,
        "-0.8881363584012419200955280293936",
        "-0x0.e35ce785b8cc6655b17aa4e56",
        Greater,
    );
    test(
        "3",
        100,
        Down,
        "-0.8881363584012419200955280293936",
        "-0x0.e35ce785b8cc6655b17aa4e56",
        Greater,
    );
    test(
        "3",
        100,
        Up,
        "-0.88813635840124192009552802939441",
        "-0x0.e35ce785b8cc6655b17aa4e57",
        Less,
    );
    test(
        "3",
        100,
        Nearest,
        "-0.88813635840124192009552802939441",
        "-0x0.e35ce785b8cc6655b17aa4e57",
        Less,
    );
    test("10", 1, Floor, "1.9e-6", "0x0.00002", Less);
    test("10", 1, Ceiling, "3.8e-6", "0x0.00004", Greater);
    test("10", 1, Down, "1.9e-6", "0x0.00002", Less);
    test("10", 1, Up, "3.8e-6", "0x0.00004", Greater);
    test("10", 1, Nearest, "1.9e-6", "0x0.00002", Less);
    test("10", 10, Floor, "2.1569e-6", "0x0.0000243", Less);
    test("10", 10, Ceiling, "2.161e-6", "0x0.0000244", Greater);
    test("10", 10, Down, "2.1569e-6", "0x0.0000243", Less);
    test("10", 10, Up, "2.161e-6", "0x0.0000244", Greater);
    test("10", 10, Nearest, "2.1569e-6", "0x0.0000243", Less);
    test(
        "10",
        100,
        Floor,
        "2.157416104522850540503137020629e-6",
        "0x0.000024320817c6987095b689d029c8",
        Less,
    );
    test(
        "10",
        100,
        Ceiling,
        "2.1574161045228505405031370206321e-6",
        "0x0.000024320817c6987095b689d029cc",
        Greater,
    );
    test(
        "10",
        100,
        Down,
        "2.157416104522850540503137020629e-6",
        "0x0.000024320817c6987095b689d029c8",
        Less,
    );
    test(
        "10",
        100,
        Up,
        "2.1574161045228505405031370206321e-6",
        "0x0.000024320817c6987095b689d029cc",
        Greater,
    );
    test(
        "10",
        100,
        Nearest,
        "2.1574161045228505405031370206321e-6",
        "0x0.000024320817c6987095b689d029cc",
        Greater,
    );
    test("101", 1, Floor, "-2.3e-159", "-0x2.0E-132", Less);
    test("101", 1, Ceiling, "-1.1e-159", "-0x1.0E-132", Greater);
    test("101", 1, Down, "-1.1e-159", "-0x1.0E-132", Greater);
    test("101", 1, Up, "-2.3e-159", "-0x2.0E-132", Less);
    test("101", 1, Nearest, "-1.1e-159", "-0x1.0E-132", Greater);
    test("101", 10, Floor, "-1.427e-159", "-0x1.41E-132", Less);
    test("101", 10, Ceiling, "-1.4248e-159", "-0x1.408E-132", Greater);
    test("101", 10, Down, "-1.4248e-159", "-0x1.408E-132", Greater);
    test("101", 10, Up, "-1.427e-159", "-0x1.41E-132", Less);
    test("101", 10, Nearest, "-1.427e-159", "-0x1.41E-132", Less);
    test(
        "101",
        100,
        Floor,
        "-1.426184006652030289101988960626e-159",
        "-0x1.40d05eb3fc77705677b217a14E-132",
        Less,
    );
    test(
        "101",
        100,
        Ceiling,
        "-1.4261840066520302891019889606245e-159",
        "-0x1.40d05eb3fc77705677b217a12E-132",
        Greater,
    );
    test(
        "101",
        100,
        Down,
        "-1.4261840066520302891019889606245e-159",
        "-0x1.40d05eb3fc77705677b217a12E-132",
        Greater,
    );
    test(
        "101",
        100,
        Up,
        "-1.426184006652030289101988960626e-159",
        "-0x1.40d05eb3fc77705677b217a14E-132",
        Less,
    );
    test(
        "101",
        100,
        Nearest,
        "-1.426184006652030289101988960626e-159",
        "-0x1.40d05eb3fc77705677b217a14E-132",
        Less,
    );
    test("1000", 1, Floor, "2.6e-2567", "0x4.0E-2132", Less);
    test("1000", 1, Ceiling, "5.2e-2567", "0x8.0E-2132", Greater);
    test("1000", 1, Down, "2.6e-2567", "0x4.0E-2132", Less);
    test("1000", 1, Up, "5.2e-2567", "0x8.0E-2132", Greater);
    test("1000", 1, Nearest, "5.2e-2567", "0x8.0E-2132", Greater);
    test("1000", 10, Floor, "4.820e-2567", "0x7.5cE-2132", Less);
    test("1000", 10, Ceiling, "4.8250e-2567", "0x7.5eE-2132", Greater);
    test("1000", 10, Down, "4.820e-2567", "0x7.5cE-2132", Less);
    test("1000", 10, Up, "4.8250e-2567", "0x7.5eE-2132", Greater);
    test("1000", 10, Nearest, "4.820e-2567", "0x7.5cE-2132", Less);
    test(
        "1000",
        100,
        Floor,
        "4.820995856313731884232865486812e-2567",
        "0x7.5c6dc98484bf4f1791fb0d82E-2132",
        Less,
    );
    test(
        "1000",
        100,
        Ceiling,
        "4.8209958563137318842328654868166e-2567",
        "0x7.5c6dc98484bf4f1791fb0d828E-2132",
        Greater,
    );
    test(
        "1000",
        100,
        Down,
        "4.820995856313731884232865486812e-2567",
        "0x7.5c6dc98484bf4f1791fb0d82E-2132",
        Less,
    );
    test(
        "1000",
        100,
        Up,
        "4.8209958563137318842328654868166e-2567",
        "0x7.5c6dc98484bf4f1791fb0d828E-2132",
        Greater,
    );
    test(
        "1000",
        100,
        Nearest,
        "4.820995856313731884232865486812e-2567",
        "0x7.5c6dc98484bf4f1791fb0d82E-2132",
        Less,
    );
    test("1000000", 1, Floor, "3.4e-5565708", "0x1.0E-4622220", Less);
    test(
        "1000000",
        1,
        Ceiling,
        "6.8e-5565708",
        "0x2.0E-4622220",
        Greater,
    );
    test("1000000", 1, Down, "3.4e-5565708", "0x1.0E-4622220", Less);
    test("1000000", 1, Up, "6.8e-5565708", "0x2.0E-4622220", Greater);
    test(
        "1000000",
        1,
        Nearest,
        "3.4e-5565708",
        "0x1.0E-4622220",
        Less,
    );
    test(
        "1000000",
        10,
        Floor,
        "4.580e-5565708",
        "0x1.57E-4622220",
        Less,
    );
    test(
        "1000000",
        10,
        Ceiling,
        "4.5862e-5565708",
        "0x1.578E-4622220",
        Greater,
    );
    test(
        "1000000",
        10,
        Down,
        "4.580e-5565708",
        "0x1.57E-4622220",
        Less,
    );
    test(
        "1000000",
        10,
        Up,
        "4.5862e-5565708",
        "0x1.578E-4622220",
        Greater,
    );
    test(
        "1000000",
        10,
        Nearest,
        "4.5862e-5565708",
        "0x1.578E-4622220",
        Greater,
    );
    test(
        "1000000",
        100,
        Floor,
        "4.5831161468812608207203945711397e-5565708",
        "0x1.57447b69b05b1c7e65bb7e6aaE-4622220",
        Less,
    );
    test(
        "1000000",
        100,
        Ceiling,
        "4.583116146881260820720394571145e-5565708",
        "0x1.57447b69b05b1c7e65bb7e6acE-4622220",
        Greater,
    );
    test(
        "1000000",
        100,
        Down,
        "4.5831161468812608207203945711397e-5565708",
        "0x1.57447b69b05b1c7e65bb7e6aaE-4622220",
        Less,
    );
    test(
        "1000000",
        100,
        Up,
        "4.583116146881260820720394571145e-5565708",
        "0x1.57447b69b05b1c7e65bb7e6acE-4622220",
        Greater,
    );
    test(
        "1000000",
        100,
        Nearest,
        "4.583116146881260820720394571145e-5565708",
        "0x1.57447b69b05b1c7e65bb7e6acE-4622220",
        Greater,
    );
    test(
        "100000000000000000000",
        1,
        Floor,
        "3.8e-1956570551809674817244",
        "0x8.0E-1624896671421457088759",
        Less,
    );
    test(
        "100000000000000000000",
        1,
        Ceiling,
        "7.6e-1956570551809674817244",
        "0x1.0E-1624896671421457088758",
        Greater,
    );
    test(
        "100000000000000000000",
        1,
        Down,
        "3.8e-1956570551809674817244",
        "0x8.0E-1624896671421457088759",
        Less,
    );
    test(
        "100000000000000000000",
        1,
        Up,
        "7.6e-1956570551809674817244",
        "0x1.0E-1624896671421457088758",
        Greater,
    );
    test(
        "100000000000000000000",
        1,
        Nearest,
        "7.6e-1956570551809674817244",
        "0x1.0E-1624896671421457088758",
        Greater,
    );
    test(
        "100000000000000000000",
        10,
        Floor,
        "6.4764e-1956570551809674817244",
        "0xd.b4E-1624896671421457088759",
        Less,
    );
    test(
        "100000000000000000000",
        10,
        Ceiling,
        "6.484e-1956570551809674817244",
        "0xd.b8E-1624896671421457088759",
        Greater,
    );
    test(
        "100000000000000000000",
        10,
        Down,
        "6.4764e-1956570551809674817244",
        "0xd.b4E-1624896671421457088759",
        Less,
    );
    test(
        "100000000000000000000",
        10,
        Up,
        "6.484e-1956570551809674817244",
        "0xd.b8E-1624896671421457088759",
        Greater,
    );
    test(
        "100000000000000000000",
        10,
        Nearest,
        "6.484e-1956570551809674817244",
        "0xd.b8E-1624896671421457088759",
        Greater,
    );
    test(
        "100000000000000000000",
        100,
        Floor,
        "6.48154451778142044212528874223e-1956570551809674817244",
        "0xd.b6c73bbcceea1087a55e532E-1624896671421457088759",
        Less,
    );
    test(
        "100000000000000000000",
        100,
        Ceiling,
        "6.4815445177814204421252887422338e-1956570551809674817244",
        "0xd.b6c73bbcceea1087a55e5321E-1624896671421457088759",
        Greater,
    );
    test(
        "100000000000000000000",
        100,
        Down,
        "6.48154451778142044212528874223e-1956570551809674817244",
        "0xd.b6c73bbcceea1087a55e532E-1624896671421457088759",
        Less,
    );
    test(
        "100000000000000000000",
        100,
        Up,
        "6.4815445177814204421252887422338e-1956570551809674817244",
        "0xd.b6c73bbcceea1087a55e5321E-1624896671421457088759",
        Greater,
    );
    test(
        "100000000000000000000",
        100,
        Nearest,
        "6.48154451778142044212528874223e-1956570551809674817244",
        "0xd.b6c73bbcceea1087a55e532E-1624896671421457088759",
        Less,
    );
    test(
        "0",
        1000,
        Floor,
        "0.8856031944108887002788159005825887332079515336699034488712001658751362274173963466647982\
        8021420359476751878157009704592336252233453643984811153671177846670829890565442671644249663\
        4340421413765951058166107942739619403037759968710297541821169996651016050764252703255276960\
        979205197448656167028368027921886",
        "0x0.e2b6e4153a57746c428ab36a079963b661a15d0b0d4f395795e51a1bdcd06aa2d498fd452f4337e3e7d49a\
        b37c36e6c5805ccca5da264685a41743e291653d041096d542a071ef48b94ef70cd562ecbd33ba270e31117e1ae\
        0a92feca342f4f1f9466b9ff904ede713b113e293b40a88e4ff7faa9801e359b4a153a33f",
        Less,
    );
    test(
        "1",
        1000,
        Floor,
        "-3.544643611155005089121963993275582375201679325678189482631603155483359899848942985195367\
        6611592676133118259761982866718623601838866112069896228535185561006054563167620908053065614\
        1680938906297639930634990739274821202093150324800019862077451719816729742858896396536389524\
        84749263254695180681813336519328",
        "-0x3.8b6dc381e2d6a3ce7c0a85a88b23a14e4edca600e6bf255b18594788b5dee39b37570b990f109fc6acd50\
        fe2ea267c1f977c7a1f45a7d4b65f68d9c38c32dc6038dd68683fca78cdf605632cb4827f137e1a790dccf16fdc\
        a1cc54fef7d10de53a3ea0d9975d74a78ec62ceb4e6fb3b6b5db8fb79debdb5812b33979b8",
        Less,
    );
    test(
        "7",
        1000,
        Floor,
        "-0.001397396608949767301307488668798578517048780989756322803737406394929838229689319857042\
        5288525513397354000066946558945013744041873908250976634301340871598720693841508387383270871\
        5381211518581030133702245710329084642327221169705753778488751810787215912196558304765630334\
        972348251694320488739019910840314339",
        "-0x0.005b946cbc27af77be00947709c02b38c6f285e1f49c8084459ec127ecee8709100380705079f0fb23873\
        b3b5a1dba2404982debfdc63f251bf175935ddd84e781985dcf036f0543c6a403e15326b1f6f8084038cf5a41fa\
        52419a8f065dad929585f71a33db71c4f19c1f4cad08d840e211d701f72cc0381bf1316e0dce8",
        Less,
    );
}

#[test]
fn test_gamma_extremum_prec() {
    let test = |s, prec, out: &str, out_hex: &str, out_o: Ordering| {
        let n = Natural::from_str(s).unwrap();
        let (x_alt, o_alt) = BigExponentFloat::gamma_extremum_prec_ref(&n, prec);
        let (x, o) = BigExponentFloat::gamma_extremum_prec(n, prec);
        assert!(x_alt.is_valid());
        assert_eq!(
            ComparableBigExponentFloatRef(&x_alt),
            ComparableBigExponentFloatRef(&x)
        );
        assert_eq!(o_alt, o);
        assert!(x.is_valid());
        assert_eq!(x.to_string(), out);
        assert_eq!(format!("{x:?}"), out_hex);
        assert_eq!(o, out_o);
    };
    test("0", 1, "1.0", "0x1.0", Greater);
    test("0", 10, "0.88574", "0x0.e2c", Greater);
    test(
        "0",
        53,
        "0.88560319441088875",
        "0x0.e2b6e4153a5778",
        Greater,
    );
    test(
        "0",
        100,
        "0.885603194410888700278815900582",
        "0x0.e2b6e4153a57746c428ab36a",
        Less,
    );
    test("1", 1, "-4.0", "-0x4.0", Less);
    test("1", 10, "-3.5430", "-0x3.8b", Greater);
    test(
        "1",
        53,
        "-3.5446436111550050",
        "-0x3.8b6dc381e2d6a",
        Greater,
    );
    test(
        "1",
        100,
        "-3.544643611155005089121963993275",
        "-0x3.8b6dc381e2d6a3ce7c0a85a88",
        Greater,
    );
    test("2", 1, "2.0", "0x2.0", Less);
    test("2", 10, "2.3008", "0x2.4d", Less);
    test("2", 53, "2.3024072583396800", "0x2.4d6a8fe4a456c", Less);
    test(
        "2",
        100,
        "2.3024072583396801358235820396244",
        "0x2.4d6a8fe4a456cc7510861e3e4",
        Greater,
    );
    test("3", 1, "-1.0", "-0x1.0", Less);
    test("3", 10, "-0.88770", "-0x0.e34", Greater);
    test("3", 53, "-0.88813635840124194", "-0x0.e35ce785b8cc68", Less);
    test(
        "3",
        100,
        "-0.88813635840124192009552802939441",
        "-0x0.e35ce785b8cc6655b17aa4e57",
        Less,
    );
    test("10", 1, "1.9e-6", "0x0.00002", Less);
    test("10", 10, "2.1569e-6", "0x0.0000243", Less);
    test(
        "10",
        53,
        "2.1574161045228504e-6",
        "0x0.000024320817c6987",
        Less,
    );
    test(
        "10",
        100,
        "2.1574161045228505405031370206321e-6",
        "0x0.000024320817c6987095b689d029cc",
        Greater,
    );
    test("101", 1, "-1.1e-159", "-0x1.0E-132", Greater);
    test("101", 10, "-1.427e-159", "-0x1.41E-132", Less);
    test(
        "101",
        53,
        "-1.4261840066520303e-159",
        "-0x1.40d05eb3fc777E-132",
        Greater,
    );
    test(
        "101",
        100,
        "-1.426184006652030289101988960626e-159",
        "-0x1.40d05eb3fc77705677b217a14E-132",
        Less,
    );
    test("1000", 1, "5.2e-2567", "0x8.0E-2132", Greater);
    test("1000", 10, "4.820e-2567", "0x7.5cE-2132", Less);
    test(
        "1000",
        53,
        "4.8209958563137317e-2567",
        "0x7.5c6dc98484bf4E-2132",
        Less,
    );
    test(
        "1000",
        100,
        "4.820995856313731884232865486812e-2567",
        "0x7.5c6dc98484bf4f1791fb0d82E-2132",
        Less,
    );
    test("1000000", 1, "3.4e-5565708", "0x1.0E-4622220", Less);
    test(
        "1000000",
        10,
        "4.5862e-5565708",
        "0x1.578E-4622220",
        Greater,
    );
    test(
        "1000000",
        53,
        "4.5831161468812610e-5565708",
        "0x1.57447b69b05b2E-4622220",
        Greater,
    );
    test(
        "1000000",
        100,
        "4.583116146881260820720394571145e-5565708",
        "0x1.57447b69b05b1c7e65bb7e6acE-4622220",
        Greater,
    );
}

#[test]
#[should_panic]
fn gamma_extremum_prec_fail() {
    BigExponentFloat::gamma_extremum_prec(Natural::ONE, 0);
}

#[test]
#[should_panic]
fn gamma_extremum_prec_ref_fail() {
    BigExponentFloat::gamma_extremum_prec_ref(&Natural::ONE, 0);
}

#[test]
#[should_panic]
fn gamma_extremum_prec_round_fail_1() {
    BigExponentFloat::gamma_extremum_prec_round(Natural::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn gamma_extremum_prec_round_ref_fail_1() {
    BigExponentFloat::gamma_extremum_prec_round_ref(&Natural::ONE, 0, Floor);
}

#[test]
#[should_panic]
fn gamma_extremum_prec_round_fail_2() {
    BigExponentFloat::gamma_extremum_prec_round(Natural::ONE, 10, Exact);
}

#[test]
#[should_panic]
fn gamma_extremum_prec_round_ref_fail_2() {
    BigExponentFloat::gamma_extremum_prec_round_ref(&Natural::ONE, 10, Exact);
}

// This bound is what `Float`'s function uses to find that the result underflows.
#[test]
fn test_gamma_extremum_underflow_bound() {
    let x = BigExponentFloat::gamma_extremum_prec_round(Natural::power_of_2(26), 10, Up).0;
    assert!(x > 0u32);
    assert!(x < BigExponentFloat::power_of_2(-0x6000_0000i64));
}

// The enclosure is correct and narrow.
#[test]
fn test_gamma_extremum_bracket() {
    for n in ["0", "1", "2", "3", "10", "1001", "1000000"] {
        let n = Natural::from_str(n).unwrap();
        for w in (10..150).chain(500..510) {
            let (lo, hi) = gamma_extremum_bracket(&n, w);
            let floor = BigExponentFloat::gamma_extremum_prec_round_ref(&n, w + 100, Floor).0;
            let ceiling = BigExponentFloat::gamma_extremum_prec_round_ref(&n, w + 100, Ceiling).0;
            assert!(lo <= floor);
            assert!(hi >= ceiling);
            assert!(hi.sub_prec(lo, 10).0 <= floor.abs() >> (w - 2));
        }
    }
}

#[test]
fn gamma_extremum_prec_round_properties() {
    natural_unsigned_rounding_mode_triple_gen_var_3().test_properties(|(n, prec, rm)| {
        let (x, o) = BigExponentFloat::gamma_extremum_prec_round_ref(&n, prec, rm);
        let (x_alt, o_alt) = BigExponentFloat::gamma_extremum_prec_round(n.clone(), prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&x),
            ComparableBigExponentFloatRef(&x_alt)
        );
        assert_eq!(o, o_alt);
        assert!(x.is_valid());
        assert_ne!(o, Equal);

        // - the precision is at most `prec`
        assert!(x.get_prec().unwrap() <= prec);

        // - rounding a more precise value gives the same result
        let y = BigExponentFloat::gamma_extremum_prec_round_ref(&n, prec + 100, Floor).0;
        let (y, y_o) = y.round_to_prec_round(prec, rm);
        // The more precise value may round exactly.
        if y_o != Equal {
            assert_eq!(x, y);
            assert_eq!(o, y_o);
        }

        // - the result is the gamma function at the corresponding zero of the digamma function, and
        //   small changes of the argument don't matter
        let zero_prec = prec + n.significant_bits() + 100;
        for rm_2 in [Floor, Ceiling] {
            let zero = BigExponentFloat::digamma_zero_prec_round_ref(&n, zero_prec, rm_2).0;
            assert_eq!(zero.gamma_prec_round(prec, rm), (x.clone(), o));
        }
    });
}

#[test]
fn gamma_extremum_prec_properties() {
    natural_unsigned_pair_gen_var_7().test_properties(|(n, prec)| {
        let (x, o) = BigExponentFloat::gamma_extremum_prec_ref(&n, prec);
        let (x_alt, o_alt) = BigExponentFloat::gamma_extremum_prec(n.clone(), prec);
        assert_eq!(
            ComparableBigExponentFloatRef(&x),
            ComparableBigExponentFloatRef(&x_alt)
        );
        assert_eq!(o, o_alt);
        assert!(x.is_valid());
        let (x_alt, o_alt) = BigExponentFloat::gamma_extremum_prec_round(n, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&x),
            ComparableBigExponentFloatRef(&x_alt)
        );
        assert_eq!(o, o_alt);
    });
}
