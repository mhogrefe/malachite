// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::basic::floats::PrimitiveFloat;
use malachite_base::num::conversion::traits::{ExactFrom, RoundingFrom};
use malachite_base::num::float::NiceFloat;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_base::test_util::generators::{unsigned_gen, unsigned_gen_var_5};
use malachite_float::float::gamma::digamma_zero::primitive_float_digamma_zero;
use malachite_float::test_util::common::{
    assert_rounding_ordering_consistent, test_constant, to_hex_string,
};
use malachite_float::test_util::generators::{
    unsigned_pair_gen_var_57, unsigned_unsigned_rounding_mode_triple_gen_var_12,
};
use malachite_float::{BigExponentFloat, ComparableFloatRef, Float};
use std::cmp::Ordering::{self, *};

#[test]
fn test_digamma_zero_prec() {
    let test = |n, prec, out: &str, out_hex: &str, out_o: Ordering| {
        let (x, o) = Float::digamma_zero_prec(n, prec);
        assert!(x.is_valid());
        assert_eq!(x.to_string(), out);
        assert_eq!(to_hex_string(&x), out_hex);
        assert_eq!(o, out_o);
    };
    test(0, 1, "1.0", "0x1.0#1", Less);
    test(0, 10, "1.4609", "0x1.760#10", Less);
    test(0, 53, "1.4616321449683622", "0x1.762d86356be3f#53", Less);
    test(
        0,
        100,
        "1.4616321449683623412626595423252",
        "0x1.762d86356be3f6e1a9c8865e0#100",
        Less,
    );
    test(1, 1, "-0.50", "-0x0.8#1", Greater);
    test(1, 10, "-0.50391", "-0x0.810#10", Greater);
    test(
        1,
        53,
        "-0.50408300826445540",
        "-0x0.810b9582f71300#53",
        Greater,
    );
    test(
        1,
        100,
        "-0.50408300826445540925826930453332",
        "-0x0.810b9582f71300966b82202e0#100",
        Less,
    );
    test(2, 1, "-2.0", "-0x2.0#1", Less);
    test(2, 10, "-1.5742", "-0x1.930#10", Less);
    test(
        2,
        53,
        "-1.5734984731623904",
        "-0x1.92d0cbc289d4a#53",
        Greater,
    );
    test(
        2,
        100,
        "-1.5734984731623904587782860436897",
        "-0x1.92d0cbc289d4a12262d144a30#100",
        Greater,
    );
    test(3, 1, "-2.0", "-0x2.0#1", Greater);
    test(3, 10, "-2.6094", "-0x2.9c#10", Greater);
    test(3, 53, "-2.6107208684441447", "-0x2.9c5833ecf3cb4#53", Less);
    test(
        3,
        100,
        "-2.6107208684441446500015377157196",
        "-0x2.9c5833ecf3cb38e119990bac4#100",
        Less,
    );
    test(10, 1, "-8.0", "-0x8.0#1", Greater);
    test(10, 10, "-9.7031", "-0x9.b4#10", Less);
    test(
        10,
        53,
        "-9.7026725400018634",
        "-0x9.b3e258fb1af20#53",
        Greater,
    );
    test(
        10,
        100,
        "-9.7026725400018637360844267648903",
        "-0x9.b3e258fb1af21776d89f6e19#100",
        Greater,
    );
    test(1000, 1, "-1.0e3", "-0x4.0E+2#1", Less);
    test(1000, 10, "-1000.0", "-0x3e8.0#10", Less);
    test(
        1000,
        53,
        "-999.86414150894359",
        "-0x3e7.dd3860c0076#53",
        Less,
    );
    test(
        1000,
        100,
        "-999.86414150894356586566899762749",
        "-0x3e7.dd3860c0075955e823666f4#100",
        Less,
    );
    test(1000000, 1, "-1.0e6", "-0x1.0E+5#1", Less);
    test(1000000, 10, "-1.0004e6", "-0xf.44E+4#10", Less);
    test(
        1000000,
        53,
        "-999999.92882786214",
        "-0xf423f.edc7a9ab8#53",
        Less,
    );
    test(
        1000000,
        100,
        "-999999.92882786213564148735851331",
        "-0xf423f.edc7a9ab7c7616ef8c38#100",
        Less,
    );
    test(18446744073709551615, 1, "-1.8e19", "-0x1.0E+16#1", Less);
    test(
        18446744073709551615,
        10,
        "-1.8447e19",
        "-0x1.000E+16#10",
        Less,
    );
    test(
        18446744073709551615,
        53,
        "-1.8446744073709552e19",
        "-0x1.0000000000000E+16#53",
        Less,
    );
    test(
        18446744073709551615,
        100,
        "-18446744073709551614.977495461440",
        "-0xfffffffffffffffe.fa3d247ee#100",
        Greater,
    );
    test(
        0,
        1000,
        "1.4616321449683623412626595423257213284681962040064463512959884085987864403538018102430749\
        9273372559275055679336553305334161736577846698582917716838164502465254261879204438438197833\
        3559773961976074719431934937175414059451930109963724166527772172791673250880463960076932978\
        14490147518580341430653681063094",
        "0x1.762d86356be3f6e1a9c8865e0a4f06b1535f48637884c0e9f183c220ffee24d4bb6bd0e6d0da21322e54d8\
        9d8b413275c775a70ed12167b429e1c263c4df92ac529230bf7df991655d271d2885a3dd8066311fbcae5f20b20\
        f6350a19c181e2e06cffa92e29bb72f712421909e48146f485fe39962411fde2f6ac4f65a#1000",
        Less,
    );
    test(
        1,
        1000,
        "-0.504083008264455409258269304533302498955385182368579845177269584509593833713478864625644\
        7938151365254680192096227490330003661686647595405533729442852932788045823297420218521087627\
        7214353029729973487516711058773831596239648631526331699399417089845297625302164356963665156\
        4547779772371681279235103820811436",
        "-0x0.810b9582f71300966b82202dffae0af5021a42a72a15e76f0c7341dec6fb3806cd3df8c3b089b09630a27\
        336fc13bc7a825ff8c3cb42cbe8ce67ea2476d956601e67685820b71457c70d7eaf431b68bad262eb068c54f33d\
        554a208d3a9b21f4e118a58e50c4b09859c06815d9cfa00930dae7f435a2d9207828e5df6e#1000",
        Less,
    );
    test(
        7,
        1000,
        "-6.678418213073426742829855888602200099204686010150760143397501319834956182290587266620156\
        2265889748160673180385646081546746740018392572690763159943320229437921425416135558237266885\
        3559572061201589881573733998875245413218378150016386750756747360804087217879415150709039885\
        196303684106199683460050095258786",
        "-0x6.adacd0e6293fa6fd81a4d91dc9493fbf94032c0b3266b5344b2073ed067d54eb26ae9b19688997e8057ef\
        d28e4d384018e132ad7f36138ba234762cf7d763c63e62d7d304baf4e4a3f4193715078b097c87604eb047c2121\
        405771b2f88310ef65b2384d6c159a6fd51a3d9ed43c4c56f4fc7eead6dee18b9f2db32d28#1000",
        Less,
    );
}

// Table 5.4.1 of the DLMF, https://dlmf.nist.gov/5.4#T1
#[test]
fn test_digamma_zero_table() {
    for (n, out) in [
        (0, "1.46163214496836"),
        (1, "-0.50408300826445"),
        (2, "-1.57349847316239"),
        (3, "-2.61072086844414"),
        (4, "-3.63529336643690"),
        (5, "-4.65323776174314"),
        (6, "-5.66716244155688"),
        (7, "-6.67841821307342"),
        (8, "-7.68778832503162"),
        (9, "-8.69576416381640"),
        (10, "-9.70267254000186"),
    ] {
        assert!(
            Float::digamma_zero_prec(n, 100)
                .0
                .to_string()
                .starts_with(out)
        );
    }
}

#[test]
fn test_digamma_zero_prec_round() {
    let test = |n, prec, rm, out: &str, out_hex: &str, out_o: Ordering| {
        let (x, o) = Float::digamma_zero_prec_round(n, prec, rm);
        assert!(x.is_valid());
        assert_eq!(x.to_string(), out);
        assert_eq!(to_hex_string(&x), out_hex);
        assert_eq!(o, out_o);
    };
    test(0, 1, Floor, "1.0", "0x1.0#1", Less);
    test(0, 1, Ceiling, "2.0", "0x2.0#1", Greater);
    test(0, 1, Down, "1.0", "0x1.0#1", Less);
    test(0, 1, Up, "2.0", "0x2.0#1", Greater);
    test(0, 1, Nearest, "1.0", "0x1.0#1", Less);
    test(0, 10, Floor, "1.4609", "0x1.760#10", Less);
    test(0, 10, Ceiling, "1.4629", "0x1.768#10", Greater);
    test(0, 10, Down, "1.4609", "0x1.760#10", Less);
    test(0, 10, Up, "1.4629", "0x1.768#10", Greater);
    test(0, 10, Nearest, "1.4609", "0x1.760#10", Less);
    test(
        0,
        100,
        Floor,
        "1.4616321449683623412626595423252",
        "0x1.762d86356be3f6e1a9c8865e0#100",
        Less,
    );
    test(
        0,
        100,
        Ceiling,
        "1.4616321449683623412626595423268",
        "0x1.762d86356be3f6e1a9c8865e2#100",
        Greater,
    );
    test(
        0,
        100,
        Down,
        "1.4616321449683623412626595423252",
        "0x1.762d86356be3f6e1a9c8865e0#100",
        Less,
    );
    test(
        0,
        100,
        Up,
        "1.4616321449683623412626595423268",
        "0x1.762d86356be3f6e1a9c8865e2#100",
        Greater,
    );
    test(
        0,
        100,
        Nearest,
        "1.4616321449683623412626595423252",
        "0x1.762d86356be3f6e1a9c8865e0#100",
        Less,
    );
    test(1, 1, Floor, "-1.0", "-0x1.0#1", Less);
    test(1, 1, Ceiling, "-0.50", "-0x0.8#1", Greater);
    test(1, 1, Down, "-0.50", "-0x0.8#1", Greater);
    test(1, 1, Up, "-1.0", "-0x1.0#1", Less);
    test(1, 1, Nearest, "-0.50", "-0x0.8#1", Greater);
    test(1, 10, Floor, "-0.50488", "-0x0.814#10", Less);
    test(1, 10, Ceiling, "-0.50391", "-0x0.810#10", Greater);
    test(1, 10, Down, "-0.50391", "-0x0.810#10", Greater);
    test(1, 10, Up, "-0.50488", "-0x0.814#10", Less);
    test(1, 10, Nearest, "-0.50391", "-0x0.810#10", Greater);
    test(
        1,
        100,
        Floor,
        "-0.50408300826445540925826930453332",
        "-0x0.810b9582f71300966b82202e0#100",
        Less,
    );
    test(
        1,
        100,
        Ceiling,
        "-0.50408300826445540925826930453253",
        "-0x0.810b9582f71300966b82202df#100",
        Greater,
    );
    test(
        1,
        100,
        Down,
        "-0.50408300826445540925826930453253",
        "-0x0.810b9582f71300966b82202df#100",
        Greater,
    );
    test(
        1,
        100,
        Up,
        "-0.50408300826445540925826930453332",
        "-0x0.810b9582f71300966b82202e0#100",
        Less,
    );
    test(
        1,
        100,
        Nearest,
        "-0.50408300826445540925826930453332",
        "-0x0.810b9582f71300966b82202e0#100",
        Less,
    );
    test(2, 1, Floor, "-2.0", "-0x2.0#1", Less);
    test(2, 1, Ceiling, "-1.0", "-0x1.0#1", Greater);
    test(2, 1, Down, "-1.0", "-0x1.0#1", Greater);
    test(2, 1, Up, "-2.0", "-0x2.0#1", Less);
    test(2, 1, Nearest, "-2.0", "-0x2.0#1", Less);
    test(2, 10, Floor, "-1.5742", "-0x1.930#10", Less);
    test(2, 10, Ceiling, "-1.5723", "-0x1.928#10", Greater);
    test(2, 10, Down, "-1.5723", "-0x1.928#10", Greater);
    test(2, 10, Up, "-1.5742", "-0x1.930#10", Less);
    test(2, 10, Nearest, "-1.5742", "-0x1.930#10", Less);
    test(
        2,
        100,
        Floor,
        "-1.5734984731623904587782860436913",
        "-0x1.92d0cbc289d4a12262d144a32#100",
        Less,
    );
    test(
        2,
        100,
        Ceiling,
        "-1.5734984731623904587782860436897",
        "-0x1.92d0cbc289d4a12262d144a30#100",
        Greater,
    );
    test(
        2,
        100,
        Down,
        "-1.5734984731623904587782860436897",
        "-0x1.92d0cbc289d4a12262d144a30#100",
        Greater,
    );
    test(
        2,
        100,
        Up,
        "-1.5734984731623904587782860436913",
        "-0x1.92d0cbc289d4a12262d144a32#100",
        Less,
    );
    test(
        2,
        100,
        Nearest,
        "-1.5734984731623904587782860436897",
        "-0x1.92d0cbc289d4a12262d144a30#100",
        Greater,
    );
    test(3, 1, Floor, "-4.0", "-0x4.0#1", Less);
    test(3, 1, Ceiling, "-2.0", "-0x2.0#1", Greater);
    test(3, 1, Down, "-2.0", "-0x2.0#1", Greater);
    test(3, 1, Up, "-4.0", "-0x4.0#1", Less);
    test(3, 1, Nearest, "-2.0", "-0x2.0#1", Greater);
    test(3, 10, Floor, "-2.6133", "-0x2.9d#10", Less);
    test(3, 10, Ceiling, "-2.6094", "-0x2.9c#10", Greater);
    test(3, 10, Down, "-2.6094", "-0x2.9c#10", Greater);
    test(3, 10, Up, "-2.6133", "-0x2.9d#10", Less);
    test(3, 10, Nearest, "-2.6094", "-0x2.9c#10", Greater);
    test(
        3,
        100,
        Floor,
        "-2.6107208684441446500015377157196",
        "-0x2.9c5833ecf3cb38e119990bac4#100",
        Less,
    );
    test(
        3,
        100,
        Ceiling,
        "-2.6107208684441446500015377157164",
        "-0x2.9c5833ecf3cb38e119990bac0#100",
        Greater,
    );
    test(
        3,
        100,
        Down,
        "-2.6107208684441446500015377157164",
        "-0x2.9c5833ecf3cb38e119990bac0#100",
        Greater,
    );
    test(
        3,
        100,
        Up,
        "-2.6107208684441446500015377157196",
        "-0x2.9c5833ecf3cb38e119990bac4#100",
        Less,
    );
    test(
        3,
        100,
        Nearest,
        "-2.6107208684441446500015377157196",
        "-0x2.9c5833ecf3cb38e119990bac4#100",
        Less,
    );
    test(10, 1, Floor, "-16.0", "-0x1.0E+1#1", Less);
    test(10, 1, Ceiling, "-8.0", "-0x8.0#1", Greater);
    test(10, 1, Down, "-8.0", "-0x8.0#1", Greater);
    test(10, 1, Up, "-16.0", "-0x1.0E+1#1", Less);
    test(10, 1, Nearest, "-8.0", "-0x8.0#1", Greater);
    test(10, 10, Floor, "-9.7031", "-0x9.b4#10", Less);
    test(10, 10, Ceiling, "-9.6875", "-0x9.b0#10", Greater);
    test(10, 10, Down, "-9.6875", "-0x9.b0#10", Greater);
    test(10, 10, Up, "-9.7031", "-0x9.b4#10", Less);
    test(10, 10, Nearest, "-9.7031", "-0x9.b4#10", Less);
    test(
        10,
        100,
        Floor,
        "-9.7026725400018637360844267649029",
        "-0x9.b3e258fb1af21776d89f6e1a#100",
        Less,
    );
    test(
        10,
        100,
        Ceiling,
        "-9.7026725400018637360844267648903",
        "-0x9.b3e258fb1af21776d89f6e19#100",
        Greater,
    );
    test(
        10,
        100,
        Down,
        "-9.7026725400018637360844267648903",
        "-0x9.b3e258fb1af21776d89f6e19#100",
        Greater,
    );
    test(
        10,
        100,
        Up,
        "-9.7026725400018637360844267649029",
        "-0x9.b3e258fb1af21776d89f6e1a#100",
        Less,
    );
    test(
        10,
        100,
        Nearest,
        "-9.7026725400018637360844267648903",
        "-0x9.b3e258fb1af21776d89f6e19#100",
        Greater,
    );
    test(1000, 1, Floor, "-1.0e3", "-0x4.0E+2#1", Less);
    test(1000, 1, Ceiling, "-5.1e2", "-0x2.0E+2#1", Greater);
    test(1000, 1, Down, "-5.1e2", "-0x2.0E+2#1", Greater);
    test(1000, 1, Up, "-1.0e3", "-0x4.0E+2#1", Less);
    test(1000, 1, Nearest, "-1.0e3", "-0x4.0E+2#1", Less);
    test(1000, 10, Floor, "-1000.0", "-0x3e8.0#10", Less);
    test(1000, 10, Ceiling, "-999.00", "-0x3e7.0#10", Greater);
    test(1000, 10, Down, "-999.00", "-0x3e7.0#10", Greater);
    test(1000, 10, Up, "-1000.0", "-0x3e8.0#10", Less);
    test(1000, 10, Nearest, "-1000.0", "-0x3e8.0#10", Less);
    test(
        1000,
        100,
        Floor,
        "-999.86414150894356586566899762749",
        "-0x3e7.dd3860c0075955e823666f4#100",
        Less,
    );
    test(
        1000,
        100,
        Ceiling,
        "-999.86414150894356586566899762668",
        "-0x3e7.dd3860c0075955e823666f0#100",
        Greater,
    );
    test(
        1000,
        100,
        Down,
        "-999.86414150894356586566899762668",
        "-0x3e7.dd3860c0075955e823666f0#100",
        Greater,
    );
    test(
        1000,
        100,
        Up,
        "-999.86414150894356586566899762749",
        "-0x3e7.dd3860c0075955e823666f4#100",
        Less,
    );
    test(
        1000,
        100,
        Nearest,
        "-999.86414150894356586566899762749",
        "-0x3e7.dd3860c0075955e823666f4#100",
        Less,
    );
    test(1000000, 1, Floor, "-1.0e6", "-0x1.0E+5#1", Less);
    test(1000000, 1, Ceiling, "-5.2e5", "-0x8.0E+4#1", Greater);
    test(1000000, 1, Down, "-5.2e5", "-0x8.0E+4#1", Greater);
    test(1000000, 1, Up, "-1.0e6", "-0x1.0E+5#1", Less);
    test(1000000, 1, Nearest, "-1.0e6", "-0x1.0E+5#1", Less);
    test(1000000, 10, Floor, "-1.0004e6", "-0xf.44E+4#10", Less);
    test(1000000, 10, Ceiling, "-9.9942e5", "-0xf.40E+4#10", Greater);
    test(1000000, 10, Down, "-9.9942e5", "-0xf.40E+4#10", Greater);
    test(1000000, 10, Up, "-1.0004e6", "-0xf.44E+4#10", Less);
    test(1000000, 10, Nearest, "-1.0004e6", "-0xf.44E+4#10", Less);
    test(
        1000000,
        100,
        Floor,
        "-999999.92882786213564148735851331",
        "-0xf423f.edc7a9ab7c7616ef8c38#100",
        Less,
    );
    test(
        1000000,
        100,
        Ceiling,
        "-999999.92882786213564148735851248",
        "-0xf423f.edc7a9ab7c7616ef8c37#100",
        Greater,
    );
    test(
        1000000,
        100,
        Down,
        "-999999.92882786213564148735851248",
        "-0xf423f.edc7a9ab7c7616ef8c37#100",
        Greater,
    );
    test(
        1000000,
        100,
        Up,
        "-999999.92882786213564148735851331",
        "-0xf423f.edc7a9ab7c7616ef8c38#100",
        Less,
    );
    test(
        1000000,
        100,
        Nearest,
        "-999999.92882786213564148735851331",
        "-0xf423f.edc7a9ab7c7616ef8c38#100",
        Less,
    );
    test(
        18446744073709551615,
        1,
        Floor,
        "-1.8e19",
        "-0x1.0E+16#1",
        Less,
    );
    test(
        18446744073709551615,
        1,
        Ceiling,
        "-9.2e18",
        "-0x8.0E+15#1",
        Greater,
    );
    test(
        18446744073709551615,
        1,
        Down,
        "-9.2e18",
        "-0x8.0E+15#1",
        Greater,
    );
    test(18446744073709551615, 1, Up, "-1.8e19", "-0x1.0E+16#1", Less);
    test(
        18446744073709551615,
        1,
        Nearest,
        "-1.8e19",
        "-0x1.0E+16#1",
        Less,
    );
    test(
        18446744073709551615,
        10,
        Floor,
        "-1.8447e19",
        "-0x1.000E+16#10",
        Less,
    );
    test(
        18446744073709551615,
        10,
        Ceiling,
        "-1.8429e19",
        "-0xf.fcE+15#10",
        Greater,
    );
    test(
        18446744073709551615,
        10,
        Down,
        "-1.8429e19",
        "-0xf.fcE+15#10",
        Greater,
    );
    test(
        18446744073709551615,
        10,
        Up,
        "-1.8447e19",
        "-0x1.000E+16#10",
        Less,
    );
    test(
        18446744073709551615,
        10,
        Nearest,
        "-1.8447e19",
        "-0x1.000E+16#10",
        Less,
    );
    test(
        18446744073709551615,
        100,
        Floor,
        "-18446744073709551614.977495461455",
        "-0xfffffffffffffffe.fa3d247ef#100",
        Less,
    );
    test(
        18446744073709551615,
        100,
        Ceiling,
        "-18446744073709551614.977495461440",
        "-0xfffffffffffffffe.fa3d247ee#100",
        Greater,
    );
    test(
        18446744073709551615,
        100,
        Down,
        "-18446744073709551614.977495461440",
        "-0xfffffffffffffffe.fa3d247ee#100",
        Greater,
    );
    test(
        18446744073709551615,
        100,
        Up,
        "-18446744073709551614.977495461455",
        "-0xfffffffffffffffe.fa3d247ef#100",
        Less,
    );
    test(
        18446744073709551615,
        100,
        Nearest,
        "-18446744073709551614.977495461440",
        "-0xfffffffffffffffe.fa3d247ee#100",
        Greater,
    );
}

// Approximations that are rounded down are prefixes of one another.
#[test]
fn test_digamma_zero_prefixes() {
    test_constant(|prec, rm| Float::digamma_zero_prec_round(0, prec, rm), 500);
    // The zeros other than the first are negative.
    for n in [1, 2, 1000] {
        test_constant(
            |prec, rm| {
                let (x, o) = Float::digamma_zero_prec_round(n, prec, -rm);
                (-x, o.reverse())
            },
            500,
        );
    }
}

#[test]
#[should_panic]
fn digamma_zero_prec_fail() {
    Float::digamma_zero_prec(1, 0);
}

#[test]
#[should_panic]
fn digamma_zero_prec_round_fail_1() {
    Float::digamma_zero_prec_round(1, 0, Floor);
}

#[test]
#[should_panic]
fn digamma_zero_prec_round_fail_2() {
    Float::digamma_zero_prec_round(1, 10, Exact);
}

#[allow(clippy::type_repetition_in_bounds)]
fn verify_primitive_float_digamma_zero<T: PrimitiveFloat>(n: u64)
where
    Float: PartialOrd<T>,
    for<'a> T: ExactFrom<&'a Float> + RoundingFrom<&'a Float>,
{
    let x = primitive_float_digamma_zero::<T>(n);
    assert_eq!(
        NiceFloat(x),
        NiceFloat(T::exact_from(
            &Float::digamma_zero_prec(n, T::MANTISSA_WIDTH + 1).0
        ))
    );
}

#[test]
fn test_primitive_float_digamma_zero() {
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f32>(0)),
        NiceFloat(1.4616321)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f32>(1)),
        NiceFloat(-0.50408304)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f32>(2)),
        NiceFloat(-1.5734985)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f32>(3)),
        NiceFloat(-2.6107209)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f32>(10)),
        NiceFloat(-9.702673)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f32>(1000)),
        NiceFloat(-999.86414)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f32>(1000000)),
        NiceFloat(-999999.94)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f32>(18446744073709551615)),
        NiceFloat(-1.8446744e19)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f64>(0)),
        NiceFloat(1.4616321449683622)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f64>(1)),
        NiceFloat(-0.5040830082644554)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f64>(2)),
        NiceFloat(-1.5734984731623904)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f64>(3)),
        NiceFloat(-2.6107208684441447)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f64>(10)),
        NiceFloat(-9.702672540001863)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f64>(1000)),
        NiceFloat(-999.8641415089436)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f64>(1000000)),
        NiceFloat(-999999.9288278621)
    );
    assert_eq!(
        NiceFloat(primitive_float_digamma_zero::<f64>(18446744073709551615)),
        NiceFloat(-1.8446744073709552e19)
    );
}

fn digamma_zero_prec_round_helper(n: u64, prec: u64, rm: RoundingMode) {
    let (x, o) = Float::digamma_zero_prec_round(n, prec, rm);
    assert!(x.is_valid());
    assert_eq!(x.get_prec(), Some(prec));
    assert_rounding_ordering_consistent(&x, rm, o);

    // - the zero is in the right interval
    if n == 0 {
        assert!((1u32..=2u32).contains(&x));
    } else {
        assert!(Float::digamma_zero_prec_round(n, prec, Floor).0 <= 1i128 - i128::from(n));
        assert!(Float::digamma_zero_prec_round(n, prec, Ceiling).0 >= -i128::from(n));
    }

    // - the digamma function is increasing, so its sign tells on which side of the zero x is
    let y = x.digamma_prec_ref(1).0;
    if !y.is_nan() {
        assert_eq!(o, y.partial_cmp(&0u32).unwrap());
    }

    // - the result agrees with that of `BigExponentFloat`
    let (y, y_o) = BigExponentFloat::digamma_zero_prec_round(n, prec, rm);
    assert_eq!(BigExponentFloat::from(&x), y);
    assert_eq!(o, y_o);
}

#[test]
fn digamma_zero_prec_round_properties() {
    unsigned_unsigned_rounding_mode_triple_gen_var_12()
        .test_properties(|(n, prec, rm)| digamma_zero_prec_round_helper(n, prec, rm));
}

#[test]
fn digamma_zero_prec_properties() {
    unsigned_pair_gen_var_57().test_properties(|(n, prec)| {
        let (x, o) = Float::digamma_zero_prec(n, prec);
        let (x_alt, o_alt) = Float::digamma_zero_prec_round(n, prec, Nearest);
        assert_eq!(ComparableFloatRef(&x), ComparableFloatRef(&x_alt));
        assert_eq!(o, o_alt);

        // - it is one of the two neighbors of the zero, and the closer one
        let floor = Float::digamma_zero_prec_round(n, prec, Floor).0;
        let ceiling = Float::digamma_zero_prec_round(n, prec, Ceiling).0;
        assert_eq!(x, if o == Less { &floor } else { &ceiling }.clone());
        let zero = Float::digamma_zero_prec(n, prec + 20).0;
        let below = zero.sub_prec_ref_ref(&floor, 20).0;
        let above = ceiling.sub_prec_ref_ref(&zero, 20).0;
        if below < above {
            assert_eq!(o, Less);
        } else if below > above {
            assert_eq!(o, Greater);
        }
    });
}

#[test]
fn primitive_float_digamma_zero_properties() {
    for g in [unsigned_gen(), unsigned_gen_var_5()] {
        g.test_properties(|n| {
            verify_primitive_float_digamma_zero::<f32>(n);
            verify_primitive_float_digamma_zero::<f64>(n);
        });
    }
}
