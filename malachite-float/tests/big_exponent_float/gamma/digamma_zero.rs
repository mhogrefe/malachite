// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::basic::traits::OneHalf;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::BigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::big_exponent_float::gamma::digamma_zero::digamma_zero_bracket;
use malachite_float::test_util::generators::{
    unsigned_pair_gen_var_57, unsigned_unsigned_rounding_mode_triple_gen_var_12,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_digamma_zero_prec_round() {
    let test = |n, prec, rm: RoundingMode, out: &str, out_hex: &str, out_o: Ordering| {
        let (x, o) = BigExponentFloat::digamma_zero_prec_round(n, prec, rm);
        oracle_row!(
            "azurite",
            "az_big_exponent_float_digamma_zero",
            "BigExponentFloat::digamma_zero_prec_round({n}, {prec}, {rm}) = ({x:?}, {o:?})"
        );
        oracle_row!(
            "flint",
            "arf_gamma",
            "BigExponentFloat::digamma_zero_prec_round({n}, {prec}, {rm}) = ({x:?}, {o:?})"
        );
        assert!(x.is_valid());
        assert_eq!(x.to_string(), out);
        assert_eq!(format!("{x:?}"), out_hex);
        assert_eq!(o, out_o);
    };
    test(0, 1, Floor, "1.0", "0x1.0", Less);
    test(0, 1, Ceiling, "2.0", "0x2.0", Greater);
    test(0, 1, Down, "1.0", "0x1.0", Less);
    test(0, 1, Up, "2.0", "0x2.0", Greater);
    test(0, 1, Nearest, "1.0", "0x1.0", Less);
    test(0, 10, Floor, "1.461", "0x1.76", Less);
    test(0, 10, Ceiling, "1.4629", "0x1.768", Greater);
    test(0, 10, Down, "1.461", "0x1.76", Less);
    test(0, 10, Up, "1.4629", "0x1.768", Greater);
    test(0, 10, Nearest, "1.461", "0x1.76", Less);
    test(
        0,
        100,
        Floor,
        "1.46163214496836234126265954233",
        "0x1.762d86356be3f6e1a9c8865e",
        Less,
    );
    test(
        0,
        100,
        Ceiling,
        "1.4616321449683623412626595423268",
        "0x1.762d86356be3f6e1a9c8865e2",
        Greater,
    );
    test(
        0,
        100,
        Down,
        "1.46163214496836234126265954233",
        "0x1.762d86356be3f6e1a9c8865e",
        Less,
    );
    test(
        0,
        100,
        Up,
        "1.4616321449683623412626595423268",
        "0x1.762d86356be3f6e1a9c8865e2",
        Greater,
    );
    test(
        0,
        100,
        Nearest,
        "1.46163214496836234126265954233",
        "0x1.762d86356be3f6e1a9c8865e",
        Less,
    );
    test(1, 1, Floor, "-1.0", "-0x1.0", Less);
    test(1, 1, Ceiling, "-0.50", "-0x0.8", Greater);
    test(1, 1, Down, "-0.50", "-0x0.8", Greater);
    test(1, 1, Up, "-1.0", "-0x1.0", Less);
    test(1, 1, Nearest, "-0.50", "-0x0.8", Greater);
    test(1, 10, Floor, "-0.50488", "-0x0.814", Less);
    test(1, 10, Ceiling, "-0.5039", "-0x0.81", Greater);
    test(1, 10, Down, "-0.5039", "-0x0.81", Greater);
    test(1, 10, Up, "-0.50488", "-0x0.814", Less);
    test(1, 10, Nearest, "-0.5039", "-0x0.81", Greater);
    test(
        1,
        100,
        Floor,
        "-0.504083008264455409258269304533",
        "-0x0.810b9582f71300966b82202e",
        Less,
    );
    test(
        1,
        100,
        Ceiling,
        "-0.50408300826445540925826930453253",
        "-0x0.810b9582f71300966b82202df",
        Greater,
    );
    test(
        1,
        100,
        Down,
        "-0.50408300826445540925826930453253",
        "-0x0.810b9582f71300966b82202df",
        Greater,
    );
    test(
        1,
        100,
        Up,
        "-0.504083008264455409258269304533",
        "-0x0.810b9582f71300966b82202e",
        Less,
    );
    test(
        1,
        100,
        Nearest,
        "-0.504083008264455409258269304533",
        "-0x0.810b9582f71300966b82202e",
        Less,
    );
    test(2, 1, Floor, "-2.0", "-0x2.0", Less);
    test(2, 1, Ceiling, "-1.0", "-0x1.0", Greater);
    test(2, 1, Down, "-1.0", "-0x1.0", Greater);
    test(2, 1, Up, "-2.0", "-0x2.0", Less);
    test(2, 1, Nearest, "-2.0", "-0x2.0", Less);
    test(2, 10, Floor, "-1.574", "-0x1.93", Less);
    test(2, 10, Ceiling, "-1.5723", "-0x1.928", Greater);
    test(2, 10, Down, "-1.5723", "-0x1.928", Greater);
    test(2, 10, Up, "-1.574", "-0x1.93", Less);
    test(2, 10, Nearest, "-1.574", "-0x1.93", Less);
    test(
        2,
        100,
        Floor,
        "-1.5734984731623904587782860436913",
        "-0x1.92d0cbc289d4a12262d144a32",
        Less,
    );
    test(
        2,
        100,
        Ceiling,
        "-1.573498473162390458778286043690",
        "-0x1.92d0cbc289d4a12262d144a3",
        Greater,
    );
    test(
        2,
        100,
        Down,
        "-1.573498473162390458778286043690",
        "-0x1.92d0cbc289d4a12262d144a3",
        Greater,
    );
    test(
        2,
        100,
        Up,
        "-1.5734984731623904587782860436913",
        "-0x1.92d0cbc289d4a12262d144a32",
        Less,
    );
    test(
        2,
        100,
        Nearest,
        "-1.573498473162390458778286043690",
        "-0x1.92d0cbc289d4a12262d144a3",
        Greater,
    );
    test(3, 1, Floor, "-4.0", "-0x4.0", Less);
    test(3, 1, Ceiling, "-2.0", "-0x2.0", Greater);
    test(3, 1, Down, "-2.0", "-0x2.0", Greater);
    test(3, 1, Up, "-4.0", "-0x4.0", Less);
    test(3, 1, Nearest, "-2.0", "-0x2.0", Greater);
    test(3, 10, Floor, "-2.6133", "-0x2.9d", Less);
    test(3, 10, Ceiling, "-2.609", "-0x2.9c", Greater);
    test(3, 10, Down, "-2.609", "-0x2.9c", Greater);
    test(3, 10, Up, "-2.6133", "-0x2.9d", Less);
    test(3, 10, Nearest, "-2.609", "-0x2.9c", Greater);
    test(
        3,
        100,
        Floor,
        "-2.6107208684441446500015377157196",
        "-0x2.9c5833ecf3cb38e119990bac4",
        Less,
    );
    test(
        3,
        100,
        Ceiling,
        "-2.61072086844414465000153771572",
        "-0x2.9c5833ecf3cb38e119990bac",
        Greater,
    );
    test(
        3,
        100,
        Down,
        "-2.61072086844414465000153771572",
        "-0x2.9c5833ecf3cb38e119990bac",
        Greater,
    );
    test(
        3,
        100,
        Up,
        "-2.6107208684441446500015377157196",
        "-0x2.9c5833ecf3cb38e119990bac4",
        Less,
    );
    test(
        3,
        100,
        Nearest,
        "-2.6107208684441446500015377157196",
        "-0x2.9c5833ecf3cb38e119990bac4",
        Less,
    );
    test(10, 1, Floor, "-16.0", "-0x1.0E+1", Less);
    test(10, 1, Ceiling, "-8.0", "-0x8.0", Greater);
    test(10, 1, Down, "-8.0", "-0x8.0", Greater);
    test(10, 1, Up, "-16.0", "-0x1.0E+1", Less);
    test(10, 1, Nearest, "-8.0", "-0x8.0", Greater);
    test(10, 10, Floor, "-9.7031", "-0x9.b4", Less);
    test(10, 10, Ceiling, "-9.688", "-0x9.b", Greater);
    test(10, 10, Down, "-9.688", "-0x9.b", Greater);
    test(10, 10, Up, "-9.7031", "-0x9.b4", Less);
    test(10, 10, Nearest, "-9.7031", "-0x9.b4", Less);
    test(
        10,
        100,
        Floor,
        "-9.702672540001863736084426764903",
        "-0x9.b3e258fb1af21776d89f6e1a",
        Less,
    );
    test(
        10,
        100,
        Ceiling,
        "-9.7026725400018637360844267648903",
        "-0x9.b3e258fb1af21776d89f6e19",
        Greater,
    );
    test(
        10,
        100,
        Down,
        "-9.7026725400018637360844267648903",
        "-0x9.b3e258fb1af21776d89f6e19",
        Greater,
    );
    test(
        10,
        100,
        Up,
        "-9.702672540001863736084426764903",
        "-0x9.b3e258fb1af21776d89f6e1a",
        Less,
    );
    test(
        10,
        100,
        Nearest,
        "-9.7026725400018637360844267648903",
        "-0x9.b3e258fb1af21776d89f6e19",
        Greater,
    );
    test(1000, 1, Floor, "-1.0e3", "-0x4.0E+2", Less);
    test(1000, 1, Ceiling, "-5.1e2", "-0x2.0E+2", Greater);
    test(1000, 1, Down, "-5.1e2", "-0x2.0E+2", Greater);
    test(1000, 1, Up, "-1.0e3", "-0x4.0E+2", Less);
    test(1000, 1, Nearest, "-1.0e3", "-0x4.0E+2", Less);
    test(1000, 10, Floor, "-1000.0", "-0x3e8.0", Less);
    test(1000, 10, Ceiling, "-999.00", "-0x3e7.0", Greater);
    test(1000, 10, Down, "-999.00", "-0x3e7.0", Greater);
    test(1000, 10, Up, "-1000.0", "-0x3e8.0", Less);
    test(1000, 10, Nearest, "-1000.0", "-0x3e8.0", Less);
    test(
        1000,
        100,
        Floor,
        "-999.86414150894356586566899762749",
        "-0x3e7.dd3860c0075955e823666f4",
        Less,
    );
    test(
        1000,
        100,
        Ceiling,
        "-999.8641415089435658656689976267",
        "-0x3e7.dd3860c0075955e823666f",
        Greater,
    );
    test(
        1000,
        100,
        Down,
        "-999.8641415089435658656689976267",
        "-0x3e7.dd3860c0075955e823666f",
        Greater,
    );
    test(
        1000,
        100,
        Up,
        "-999.86414150894356586566899762749",
        "-0x3e7.dd3860c0075955e823666f4",
        Less,
    );
    test(
        1000,
        100,
        Nearest,
        "-999.86414150894356586566899762749",
        "-0x3e7.dd3860c0075955e823666f4",
        Less,
    );
    test(1000000, 1, Floor, "-1.0e6", "-0x1.0E+5", Less);
    test(1000000, 1, Ceiling, "-5.2e5", "-0x8.0E+4", Greater);
    test(1000000, 1, Down, "-5.2e5", "-0x8.0E+4", Greater);
    test(1000000, 1, Up, "-1.0e6", "-0x1.0E+5", Less);
    test(1000000, 1, Nearest, "-1.0e6", "-0x1.0E+5", Less);
    test(1000000, 10, Floor, "-1.0004e6", "-0xf.44E+4", Less);
    test(1000000, 10, Ceiling, "-9.99e5", "-0xf.4E+4", Greater);
    test(1000000, 10, Down, "-9.99e5", "-0xf.4E+4", Greater);
    test(1000000, 10, Up, "-1.0004e6", "-0xf.44E+4", Less);
    test(1000000, 10, Nearest, "-1.0004e6", "-0xf.44E+4", Less);
    test(
        1000000,
        100,
        Floor,
        "-999999.9288278621356414873585133",
        "-0xf423f.edc7a9ab7c7616ef8c38",
        Less,
    );
    test(
        1000000,
        100,
        Ceiling,
        "-999999.92882786213564148735851248",
        "-0xf423f.edc7a9ab7c7616ef8c37",
        Greater,
    );
    test(
        1000000,
        100,
        Down,
        "-999999.92882786213564148735851248",
        "-0xf423f.edc7a9ab7c7616ef8c37",
        Greater,
    );
    test(
        1000000,
        100,
        Up,
        "-999999.9288278621356414873585133",
        "-0xf423f.edc7a9ab7c7616ef8c38",
        Less,
    );
    test(
        1000000,
        100,
        Nearest,
        "-999999.9288278621356414873585133",
        "-0xf423f.edc7a9ab7c7616ef8c38",
        Less,
    );
    test(
        18446744073709551615,
        1,
        Floor,
        "-1.8e19",
        "-0x1.0E+16",
        Less,
    );
    test(
        18446744073709551615,
        1,
        Ceiling,
        "-9.2e18",
        "-0x8.0E+15",
        Greater,
    );
    test(
        18446744073709551615,
        1,
        Down,
        "-9.2e18",
        "-0x8.0E+15",
        Greater,
    );
    test(18446744073709551615, 1, Up, "-1.8e19", "-0x1.0E+16", Less);
    test(
        18446744073709551615,
        1,
        Nearest,
        "-1.8e19",
        "-0x1.0E+16",
        Less,
    );
    test(
        18446744073709551615,
        10,
        Floor,
        "-1.8e19",
        "-0x1.0E+16",
        Less,
    );
    test(
        18446744073709551615,
        10,
        Ceiling,
        "-1.8429e19",
        "-0xf.fcE+15",
        Greater,
    );
    test(
        18446744073709551615,
        10,
        Down,
        "-1.8429e19",
        "-0xf.fcE+15",
        Greater,
    );
    test(18446744073709551615, 10, Up, "-1.8e19", "-0x1.0E+16", Less);
    test(
        18446744073709551615,
        10,
        Nearest,
        "-1.8e19",
        "-0x1.0E+16",
        Less,
    );
    test(
        18446744073709551615,
        100,
        Floor,
        "-18446744073709551614.977495461455",
        "-0xfffffffffffffffe.fa3d247ef",
        Less,
    );
    test(
        18446744073709551615,
        100,
        Ceiling,
        "-18446744073709551614.97749546144",
        "-0xfffffffffffffffe.fa3d247ee",
        Greater,
    );
    test(
        18446744073709551615,
        100,
        Down,
        "-18446744073709551614.97749546144",
        "-0xfffffffffffffffe.fa3d247ee",
        Greater,
    );
    test(
        18446744073709551615,
        100,
        Up,
        "-18446744073709551614.977495461455",
        "-0xfffffffffffffffe.fa3d247ef",
        Less,
    );
    test(
        18446744073709551615,
        100,
        Nearest,
        "-18446744073709551614.97749546144",
        "-0xfffffffffffffffe.fa3d247ee",
        Greater,
    );
    test(
        0,
        1000,
        Floor,
        "1.4616321449683623412626595423257213284681962040064463512959884085987864403538018102430749\
        9273372559275055679336553305334161736577846698582917716838164502465254261879204438438197833\
        3559773961976074719431934937175414059451930109963724166527772172791673250880463960076932978\
        14490147518580341430653681063094",
        "0x1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f183c220ffee24d4bb6bd0e6d0da21322e54d8\
        9d8b413275c775a70ed12167b429e1c263c4df92ac529230bf7df991655d271d2885a3dd8066311fbcae5f20b20\
        f6350a19c181e2e06cffa92e29bb72f712421909e48146f485fe39962411fde2f6ac4f65a",
        Less,
    );
    test(
        1,
        1000,
        Floor,
        "-0.504083008264455409258269304533302498955385182368579845177269584509593833713478864625644\
        7938151365254680192096227490330003661686647595405533729442852932788045823297420218521087627\
        7214353029729973487516711058773831596239648631526331699399417089845297625302164356963665156\
        454777977237168127923510382081144",
        "-0x0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c7341dec6fb3806cd3df8c3b089b09630a27\
        336fc13bc7a825ff8c3cb42cbe8ce67ea2476d956601e67685820b71457c70d7eaf431b68bad262eb068c54f33d\
        554a208d3a9b21f4e118a58e50c4b09859c06815d9cfa00930dae7f435a2d9207828e5df6e",
        Less,
    );
    test(
        7,
        1000,
        Floor,
        "-6.678418213073426742829855888602200099204686010150760143397501319834956182290587266620156\
        2265889748160673180385646081546746740018392572690763159943320229437921425416135558237266885\
        3559572061201589881573733998875245413218378150016386750756747360804087217879415150709039885\
        196303684106199683460050095258786",
        "-0x6.adacd0e6293fa6fd81a4d91dc9493fbf94032c0b3266b5344b2073ed067d54eb26ae9b19688997e8057ef\
        d28e4d384018e132ad7f36138ba234762cf7d763c63e62d7d304baf4e4a3f4193715078b097c87604eb047c2121\
        405771b2f88310ef65b2384d6c159a6fd51a3d9ed43c4c56f4fc7eead6dee18b9f2db32d28",
        Less,
    );
}

#[test]
fn test_digamma_zero_prec() {
    let test = |n, prec, out: &str, out_hex: &str, out_o: Ordering| {
        let (x, o) = BigExponentFloat::digamma_zero_prec(n, prec);
        assert!(x.is_valid());
        assert_eq!(x.to_string(), out);
        assert_eq!(format!("{x:?}"), out_hex);
        assert_eq!(o, out_o);
    };
    test(0, 1, "1.0", "0x1.0", Less);
    test(0, 10, "1.461", "0x1.76", Less);
    test(0, 53, "1.4616321449683622", "0x1.762d86356be3f", Less);
    test(
        0,
        100,
        "1.46163214496836234126265954233",
        "0x1.762d86356be3f6e1a9c8865e",
        Less,
    );
    test(1, 1, "-0.50", "-0x0.8", Greater);
    test(1, 10, "-0.5039", "-0x0.81", Greater);
    test(1, 53, "-0.5040830082644554", "-0x0.810b9582f713", Greater);
    test(
        1,
        100,
        "-0.504083008264455409258269304533",
        "-0x0.810b9582f71300966b82202e",
        Less,
    );
    test(2, 1, "-2.0", "-0x2.0", Less);
    test(2, 10, "-1.574", "-0x1.93", Less);
    test(2, 53, "-1.5734984731623904", "-0x1.92d0cbc289d4a", Greater);
    test(
        2,
        100,
        "-1.573498473162390458778286043690",
        "-0x1.92d0cbc289d4a12262d144a3",
        Greater,
    );
    test(3, 1, "-2.0", "-0x2.0", Greater);
    test(3, 10, "-2.609", "-0x2.9c", Greater);
    test(3, 53, "-2.6107208684441447", "-0x2.9c5833ecf3cb4", Less);
    test(
        3,
        100,
        "-2.6107208684441446500015377157196",
        "-0x2.9c5833ecf3cb38e119990bac4",
        Less,
    );
    test(10, 1, "-8.0", "-0x8.0", Greater);
    test(10, 10, "-9.7031", "-0x9.b4", Less);
    test(10, 53, "-9.7026725400018634", "-0x9.b3e258fb1af2", Greater);
    test(
        10,
        100,
        "-9.7026725400018637360844267648903",
        "-0x9.b3e258fb1af21776d89f6e19",
        Greater,
    );
    test(1000, 1, "-1.0e3", "-0x4.0E+2", Less);
    test(1000, 10, "-1000.0", "-0x3e8.0", Less);
    test(1000, 53, "-999.86414150894359", "-0x3e7.dd3860c0076", Less);
    test(
        1000,
        100,
        "-999.86414150894356586566899762749",
        "-0x3e7.dd3860c0075955e823666f4",
        Less,
    );
    test(1000000, 1, "-1.0e6", "-0x1.0E+5", Less);
    test(1000000, 10, "-1.0004e6", "-0xf.44E+4", Less);
    test(
        1000000,
        53,
        "-999999.92882786214",
        "-0xf423f.edc7a9ab8",
        Less,
    );
    test(
        1000000,
        100,
        "-999999.9288278621356414873585133",
        "-0xf423f.edc7a9ab7c7616ef8c38",
        Less,
    );
    test(18446744073709551615, 1, "-1.8e19", "-0x1.0E+16", Less);
    test(18446744073709551615, 10, "-1.8e19", "-0x1.0E+16", Less);
    test(18446744073709551615, 53, "-1.8e19", "-0x1.0E+16", Less);
    test(
        18446744073709551615,
        100,
        "-18446744073709551614.97749546144",
        "-0xfffffffffffffffe.fa3d247ee",
        Greater,
    );
}

#[test]
#[should_panic]
fn digamma_zero_prec_fail() {
    BigExponentFloat::digamma_zero_prec(1, 0);
}

#[test]
#[should_panic]
fn digamma_zero_prec_round_fail_1() {
    BigExponentFloat::digamma_zero_prec_round(1, 0, Floor);
}

#[test]
#[should_panic]
fn digamma_zero_prec_round_fail_2() {
    BigExponentFloat::digamma_zero_prec_round(1, 10, Exact);
}

// The enclosure is correct and narrow, no matter how bad the first number and the approximation of
// the derivative are.
#[test]
fn test_digamma_zero_bracket() {
    for (n, xs) in [
        (
            0,
            [
                "1.5",
                "1.00001",
                "1.99999",
                "1.4616321449683623",
                "1.4616321449683623412626595423257213284682",
            ],
        ),
        (
            1,
            [
                "-0.5",
                "-0.9999999",
                "-0.0000001",
                "-0.50408300826445541",
                "-0.5040830082644554092582693045333024989554",
            ],
        ),
        (
            2,
            [
                "-1.5",
                "-1.9999999",
                "-1.0000001",
                "-1.5734984731623905",
                "-1.5734984731623904587782860436904346126550",
            ],
        ),
        (
            100,
            ["-99.5", "-99.99999", "-99.00001", "-99.8095365021877677", "-99.80953650218776770"],
        ),
    ] {
        for x in xs {
            let x = BigExponentFloat::from_str(x).unwrap();
            for slope in ["1.0", "10.0", "1.0e-10", "1.0e10", "-1.0"] {
                let slope = BigExponentFloat::from_str(slope).unwrap();
                for w in [10, 50, 100, 200] {
                    let (lo, hi) = digamma_zero_bracket(n, x.clone(), slope.clone(), w);
                    let floor = BigExponentFloat::digamma_zero_prec_round(n, w + 50, Floor).0;
                    let ceiling = BigExponentFloat::digamma_zero_prec_round(n, w + 50, Ceiling).0;
                    assert!(lo <= floor);
                    assert!(hi >= ceiling);
                    assert!(hi.sub_prec(lo, 10).0 <= BigExponentFloat::ONE_HALF >> (w - 3));
                }
            }
        }
    }
}

#[test]
fn digamma_zero_prec_round_properties() {
    unsigned_unsigned_rounding_mode_triple_gen_var_12().test_properties(|(n, prec, rm)| {
        let (x, o) = BigExponentFloat::digamma_zero_prec_round(n, prec, rm);
        assert!(x.is_valid());
        assert_ne!(o, Equal);

        // - the precision is at most `prec`
        assert!(x.get_prec().unwrap() <= prec);

        // - rounding a more precise value gives the same result
        let y = BigExponentFloat::digamma_zero_prec_round(n, prec + 100, Floor).0;
        let (y, y_o) = y.round_to_prec_round(prec, rm);
        // The more precise value may round exactly.
        if y_o != Equal {
            assert_eq!(x, y);
            assert_eq!(o, y_o);
        }
    });
}

#[test]
fn digamma_zero_prec_properties() {
    unsigned_pair_gen_var_57().test_properties(|(n, prec)| {
        let (x, o) = BigExponentFloat::digamma_zero_prec(n, prec);
        assert!(x.is_valid());
        let (x_alt, o_alt) = BigExponentFloat::digamma_zero_prec_round(n, prec, Nearest);
        assert_eq!(
            ComparableBigExponentFloatRef(&x),
            ComparableBigExponentFloatRef(&x_alt)
        );
        assert_eq!(o, o_alt);
    });
}
