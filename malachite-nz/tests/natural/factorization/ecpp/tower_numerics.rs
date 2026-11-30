// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use malachite_base::num::conversion::traits::ExactFrom;
use malachite_base::oracle_row;
use malachite_base::polynomial::Polynomial;
use malachite_nz::integer::Integer;
use malachite_nz::natural::factorization::ecpp::hilbert_class_poly::hilbert_class_poly;
use malachite_nz::natural::factorization::ecpp::kummer_values::level_size;
use malachite_nz::natural::factorization::ecpp::reduced_forms::reduced_forms;
use malachite_nz::natural::factorization::ecpp::tower_numerics::{
    tower_numerics, weber_factor, weber_ok,
};
use malachite_nz::test_util::generators::ecpp_tower_numerics_gen;
use malachite_nz::test_util::natural::factorization::ecpp::tower_numerics_summary;

#[test]
fn test_weber_ok() {
    let test = |d: i64, out: bool| {
        assert_eq!(weber_ok(d), out);
    };
    // - d >= 0
    test(5, false);
    test(0, false);
    // - |d| not divisible by 4
    test(-3, false);
    // - |d| / 4 = 1, 2, 3, 5, 6, or 7 mod 8
    test(-4, true);
    test(-7, false);
    test(-8, true);
    test(-12, true);
    // - |d| / 4 = 0 or 4 mod 8
    test(-16, false);
    test(-20, true);
    test(-24, true);
    test(-28, true);
    test(-32, false);
    test(-36, true);
    test(-40, true);
    test(-44, true);
    test(-52, true);
    test(-56, true);
    test(-60, true);
    test(-84, true);
    test(-1012, true);
    test(-2004, true);
    test(-4328, true);
    test(-59560, true);
}

#[test]
fn test_weber_factor() {
    let test = |d: i64, out: f64| {
        assert_eq!(weber_factor(d), out);
    };
    // - |d| / 4 = 1, 2, or 6 mod 8
    // - 3 does not divide |d|
    test(-4, 36.0);
    test(-8, 36.0);
    // - |d| / 4 = 3 or 7 mod 8
    // - 3 divides |d|
    test(-12, 24.0);
    // - |d| / 4 = 5 mod 8
    test(-20, 18.0);
    test(-24, 12.0);
    test(-28, 72.0);
    test(-36, 12.0);
    test(-40, 36.0);
    test(-44, 72.0);
    test(-52, 18.0);
    test(-56, 36.0);
    test(-60, 24.0);
    test(-84, 6.0);
    test(-1012, 18.0);
    test(-2004, 6.0);
    test(-4328, 36.0);
    test(-59560, 36.0);
}

#[test]
fn test_tower_numerics() {
    let test = |d: i64, kummer: bool, force_j: bool, out: &str| {
        let s = tower_numerics_summary(&tower_numerics(d, kummer, force_j));
        oracle_row!(
            "flint",
            "ecpp_tower_numerics",
            "ecpp_tower_numerics({d}, {kummer}, {force_j}) = {s}"
        );
        assert_eq!(s, out);
    };
    // - h < 2
    test(-1, false, false, "None");
    test(-3, false, false, "None");
    test(-4, true, true, "None");
    // - !weber
    // - no Kummer data dropped
    test(
        -15,
        false,
        false,
        "degs [2], weber false, kummer [false], w [[2 0x443e68e23ef2351d]]",
    );
    // - weber
    test(
        -20,
        false,
        false,
        "degs [2], weber true, kummer [false], w [[2 0x3379fbeebad13c70]]",
    );
    test(
        -20,
        false,
        true,
        "degs [2], weber false, kummer [false], w [[2 0xe203ff9956008e95]]",
    );
    test(
        -23,
        true,
        false,
        "degs [3], weber false, kummer [false], w [[3 0xca9d6bfb4eb76316]]",
    );
    // - distinct real parts
    // - the trace is a generator
    // - m < 5
    test(
        -56,
        false,
        false,
        "degs [2, 2], weber true, kummer [false, false], w [[2 0x72eac25d9946ad36], \
        [1 0xc574ca0b97a5c325, 1 0x9ce88db2ef5f9474, 1 0xc574ca0b97a5c325]]",
    );
    test(
        -56,
        true,
        true,
        "degs [2, 2], weber false, kummer [false, false], w [[2 0x74ca128bcf1c4b74], \
        [1 0xc0d791c1ef6a60a2, 1 0x8f6ae786b65c0d07, 1 0xb48b81654f7b8929]]",
    );
    test(
        -84,
        false,
        false,
        "degs [2, 2], weber true, kummer [false, false], w [[2 0x278544bfdb0f4e2e], \
        [1 0x1a3aa4947aca9a9a, 1 0x04828cfb1dbde3eb, 1 0x0b02e978a49b2c9c]]",
    );
    // - the trace is not a generator
    test(
        -104,
        false,
        false,
        "degs [2, 3], weber true, kummer [false, false], w [[2 0xee50d25430b38f77], \
        [1 0x9cebf3b2ef62779d, 1 0x9cebf3b2ef62779d, 1 0x4f0f19cac482e418, 1 0x40d3f6022f0cb64c]]",
    );
    // - Kummer data computed
    // - Kummer data identified
    test(
        -119,
        true,
        false,
        "degs [2, 5], weber false, kummer [false, true], w [[2 0xecca1739fe1685ed], \
        [1 0x12f0beb96e48ad2b, 1 0x20b11026700e0168, 1 0x0aaf3db3fbede184, 1 0x50555a654058c9cb, \
        1 0x27351100616f8617, 1 0xe609f971d726a50c, 1 0xdacefb9d294f7ef2, 1 0x393cdf4bb7362e7b, \
        -1 0xcbf29ce484222325, 1 0x1fe11b1b42a6d24b, 1 0xd7a4fe97a24852dc, 1 0x58fb9f2e40b471bb, \
        1 0xd7a4fe97a24852dc, 1 0xeff184e399449d32, 1 0xdf739a9b70f86d25, 1 0x4e9ae9e766f6cbec, \
        -1 0xcbf29ce484222325, 1 0x9ae7c68787fcc3d2, 1 0xecb0aecc829a664e, 1 0xef1cf9cbab2ffe25, \
        1 0xecb0aecc829a664e, 1 0x842cd05bfa565a3a, 1 0xa37a50533e08568d, 1 0x70a1cf745608369b, \
        -1 0xcbf29ce484222325, 1 0x2d40dbc383a9515b, 1 0x4a62d6d6d817a102, 1 0xf47e018206503de9, \
        1 0x4a62d6d6d817a102, 1 0x6de262cf374456c7, 1 0x458ac1dfc515580e, -1 0xcbf29ce484222325, \
        -1 0xcbf29ce484222325, -1 0xcbf29ce484222325, 1 0x1c5fc227438e3dcb, \
        -1 0xcbf29ce484222325, 1 0x1c5fc227438e3dcb, -1 0xcbf29ce484222325]]",
    );
    // - m >= 5 and !kummer
    test(
        -119,
        false,
        false,
        "degs [2, 5], weber false, kummer [false, false], w [[2 0xecca1739fe1685ed], \
        [1 0x12f0beb96e48ad2b, 1 0x20b11026700e0168, 1 0x0aaf3db3fbede184, 1 0x50555a654058c9cb, \
        1 0x27351100616f8617, 1 0xe609f971d726a50c]]",
    );
    // - Kummer data not identified
    // - Kummer data dropped after a retry
    // - a Kummer retry
    // - the first Kummer coordinate not identified
    test(
        -423,
        true,
        false,
        "degs [2, 5], weber false, kummer [false, false], w [[2 0x61fbc9a7db13ab68], \
        [1 0x3517dd956cd2f15c, 1 0x2cad1eb1fc0c53ba, 1 0xa798950a903048d9, 1 0x9c7fb73c9a3ca09b, \
        1 0x32ff88cf6e85b298, 1 0xf425e10ac362dd26]]",
    );
    // - a later Kummer coordinate not identified
    test(
        -572,
        true,
        false,
        "degs [2, 5], weber true, kummer [false, false], w [[2 0xd52dbe000c56bdaf], \
        [1 0xe119aedfc17b5b8f, 1 0xdbb838aef411edbc, 1 0xa79ee3e29f70d92d, 1 0xc151ceb238f53df1, \
        1 0x725308b22ca653be, 1 0x003e49ea178ee921]]",
    );
    test(
        -2004,
        true,
        false,
        "degs [2, 2, 2, 2], weber true, kummer [false, false, false, false], \
        w [[2 0x3011ee10d23c881a], [1 0x4f990eaabe5aaa3c, 1 0x471cc31adb2a9fc3, \
        1 0xbc6366a9a3484547], [3 0x601cdfe05bc7300f, 3 0xaeae271d71a27830, \
        3 0xf0755bf197598225], [7 0xf59549c834850063, 7 0x509486c47d36994f, 7 0xc9ae933fa079c1f9]]",
    );
    // - m >= 5, !weber, and h > 64
    test(
        -2831,
        false,
        false,
        "degs [2, 2, 17], weber false, kummer [false, false, false], w [[2 0x657f71a34b583e6d], \
        [1 0xf971fa864eb3794a, 1 0x577d1a7d98d79f03, 1 0x7bf81e1bac5b9120], \
        [3 0x81e4c6c04cfc1b8e, 3 0x37b212cc4230c243, 3 0x0fb0957afede857a, 3 0x4f782ba2a900d152, \
        3 0x0158fe2f312d0d51, 3 0xe63778cf381ce20e, 3 0xb5b590f71b3b88ee, 3 0x70d1409de70e0394, \
        3 0x291b665679c9da55, 3 0x4bb44a4a5f313629, 3 0x4ec904794a5a13b2, 3 0x3fdc9e63f7eef568, \
        3 0x16a8e4e5fdc29452, 3 0x82d8e6a39fa23010, 3 0xc8d659d6c375beb9, 3 0x18bcf9e9998f2cff, \
        3 0x4704970e99ce1260, 3 0x13703379a22bc2ee]]",
    );
    test(
        -48428,
        false,
        false,
        "degs [3, 3, 7], weber true, kummer [false, false, false], w [[3 0x2fd964e54beb801d], \
        [2 0xdaca399d00299b0a, 2 0xab7bbc4e510ab717, 2 0x80aca412618fda9d, 2 0xa1b78dbdb2386822], \
        [8 0x43507325656e0a7d, 8 0x292b65ffe4ca0fbf, 8 0x95e9c9cf87c36294, 8 0x2af8117402a2ab1f, \
        8 0x8933434911dcb101, 8 0x26db2b884da35ed2, 8 0x73d8dd456ba4d9ad, 8 0x03c1defdd03c4ae1]]",
    );
    test(
        -59560,
        true,
        false,
        "degs [2, 2, 2, 7], weber true, kummer [false, false, false, true], \
        w [[2 0x4e3c7d9364e32c59], [1 0x79b2e092ed865ed0, 1 0xc204d1ddbd92c6d2, \
        1 0xcaed991be9df292f], [3 0x3c6e2adbb98f175f, 3 0xbf4edb2590814ca6, \
        3 0x7b02982e7c4bc479], [7 0xcbcda1a941e6994d, 7 0xe768a224bcc630d7, 7 0x53b58f6038ae34f2, \
        7 0xd1bc76224d6f1b8e, 7 0x33c4d04ee3da538d, 7 0x4d2d57640a20bee9, 7 0x95db2a1ce9e49ba2, \
        7 0x11dbb1a8cd86d7c1, 7 0x5d25e5f7185b9aa6, 7 0xc3ae3715b616bca0, -1 0xcbf29ce484222325, \
        7 0x5b53735917def9f7, 7 0x828922f7f2d4a4fc, 7 0xa09285e1bc85d420, 7 0x8c9e5e98b51a70dd, \
        7 0x0b44eb272a0cd4df, 7 0x8c9e5e98b51a70dd, 7 0x03be77603e826491, 7 0x828922f7f2d4a4fc, \
        7 0x231c5740fe7a4ed3, 7 0x2f226131b4602512, 7 0x1bbeba141ce74284, -1 0xcbf29ce484222325, \
        7 0x80560b85c0c44570, 7 0x159a3ee8b39e15ec, 7 0xa03cccc65a6068da, 7 0x101f8b3c23adda91, \
        7 0xd832180741289460, 7 0x101f8b3c23adda91, 7 0xb709433a630ef061, 7 0x159a3ee8b39e15ec, \
        7 0x5e6c259a6308945c, 7 0xfdffd6a1a81e8127, 7 0x9c15a24b3339b3e4, -1 0xcbf29ce484222325, \
        7 0x597d4c49f133224c, 7 0xccd25090f007ebb9, 7 0x9dd558922e8a57c0, 7 0xa8da7a3c82f233be, \
        7 0xacdff13e0f47ac0f, 7 0xa8da7a3c82f233be, 7 0x43e30798fb3fcdc0, 7 0xccd25090f007ebb9, \
        7 0x05ba5d22ecca59f8, 7 0xc820a93871ade695, 7 0x6c539c8e6dee55c8, -1 0xcbf29ce484222325, \
        7 0x90dc7f5fd8e2a2ab, 7 0x575c39366bcc5373, 7 0x3a6fca7ca3461d01, 7 0x0ac988cc34b11d82, \
        7 0x9d27e22e8a97b505, 7 0x0ac988cc34b11d82, 7 0xdef3e05d70a674bc, 7 0x575c39366bcc5373, \
        7 0xe9c7aad3d3ae2348, 7 0x32f3b60e016dc897, 7 0xbb719bd57624d7cc, -1 0xcbf29ce484222325, \
        7 0xb54e2abaf2c29321, 7 0xb30e6a30ec7824cc, 7 0x71a2973eafd9661e, 7 0xec499d8fb036e419, \
        7 0x955578f06d18bb98, 7 0xec499d8fb036e419, 7 0xad7783d9e00361c9, 7 0xb30e6a30ec7824cc, \
        7 0x9acf731824cdeaaf, 7 0x35c1d1515523f7c1, -1 0xcbf29ce484222325, -1 0xcbf29ce484222325, \
        -1 0xcbf29ce484222325, 7 0x6e83f6374d4fb97e, -1 0xcbf29ce484222325, 7 0xda2f4fe6b0c70076, \
        -1 0xcbf29ce484222325, 7 0xda2f4fe6b0c70076, -1 0xcbf29ce484222325, 7 0x6e83f6374d4fb97e, \
        -1 0xcbf29ce484222325]]",
    );
    test(
        -4328,
        true,
        true,
        "degs [2, 11], weber false, kummer [false, true], w [[2 0xecfb558ad0fa6eeb], \
        [1 0x211847e92edf600a, 1 0x2028ada79f8fa9bc, 1 0x29c3b85268a29679, 1 0x38a0dd63a7bc1efa, \
        1 0x687f5b093a883798, 1 0xc0a4ec772690501d, 1 0xae8306c3613d8d34, 1 0x01f06348cab35742, \
        1 0x7f20b65ddc44f3ae, 1 0x42e29b81a6ed5d59, 1 0x76684c4d158adb97, 1 0x375ecccee3c2c685, \
        1 0x1f891c1916d136b2, 1 0x75e677015b161a01, -1 0xcbf29ce484222325, 1 0x0db392b869e81565, \
        1 0xc1032440d9581140, 1 0xf5c2b96b3aa57be7, 1 0xff19de478184a0e4, 1 0x11e9731279c6c1d2, \
        1 0x7acc25fcb3021c21, 1 0xcb85b699b3387601, 1 0x3628e5995972427b, 1 0xef8a2e7867200d49, \
        1 0x3628e5995972427b, 1 0x0dbfa4118554ed5b, 1 0x7acc25fcb3021c21, 1 0x9bc3812a49653732, \
        1 0xff19de478184a0e4, 1 0x9e97621c8ebcf01e, 1 0xc1032440d9581140, 1 0x855f94c98ed6d3f7, \
        1 0x490d3c6414aa2465, 1 0xf2f445ad77543248, -1 0xcbf29ce484222325, 1 0xfee93ebd2ef72be9, \
        1 0x026c2ac62c5a9834, 1 0x0e34eea9e1d99799, 1 0x43e4130530262499, 1 0xb876b1f055ee7070, \
        1 0xe00a998fd03b6cf0, 1 0x313ab55b6dbcd10f, 1 0x71fb20ac7f034056, 1 0x1dda7143adcc459a, \
        1 0x71fb20ac7f034056, 1 0xcebf5b83e8699cfc, 1 0xe00a998fd03b6cf0, 1 0x9620befd9329ed3e, \
        1 0x43e4130530262499, 1 0x2fab3c2d38b80267, 1 0x026c2ac62c5a9834, 1 0xaac8ecbcd359bed9, \
        1 0x5c290a6a19daa814, 1 0xcd1d45e2cf6b2cab, -1 0xcbf29ce484222325, 1 0x4e26ed47f5e6b586, \
        1 0xbae0ebd8257fb53f, 1 0xffbbc92004726b10, 1 0xa395440fdbcc4b99, 1 0x6251a43a1826e186, \
        1 0xe3ba05814b93e704, 1 0xf811e24549f56d44, 1 0x72acecf47f7d466b, 1 0x0c138062e64e3818, \
        1 0x72acecf47f7d466b, 1 0xc3c43dcd5c936ee7, 1 0xe3ba05814b93e704, 1 0xef07b4bf72de15a2, \
        1 0xa395440fdbcc4b99, 1 0x6e728c247e15bd8b, 1 0xbae0ebd8257fb53f, 1 0x71f752d5525ee030, \
        1 0x2bd773fd29aaced3, 1 0x9c3b111543c1027d, -1 0xcbf29ce484222325, 1 0x619ce02f4d78d3a0, \
        1 0x119e942b6ab0fcd7, 1 0x20287ee469602842, 1 0x4f92e90d5c755aca, 1 0x0c5e5c02376d84d5, \
        1 0x3e5b6ceaca095b79, 1 0x2e74fc89e65544fc, 1 0xdea89642da0dcc19, 1 0xf562ecd3f4ff800b, \
        1 0xdea89642da0dcc19, 1 0x87ea51cf01722fd7, 1 0x3e5b6ceaca095b79, 1 0x4a809d539006575e, \
        1 0x4f92e90d5c755aca, 1 0xeefaa995dbd549e2, 1 0x119e942b6ab0fcd7, 1 0x099e5b7251c80245, \
        1 0x3eda3401f11dca7b, 1 0x5a3df08df09229e9, -1 0xcbf29ce484222325, 1 0xc56e658966c06fce, \
        1 0xb004b5055f9bace9, 1 0x7295a469eea12dfe, 1 0x3618b6bfa42968aa, 1 0x2aa4781306b382db, \
        1 0x8b6c7b40c6b31454, 1 0x290e73973dfa02ae, 1 0x7863bd05eea55445, 1 0xf7d3f17cc7b75639, \
        1 0x7863bd05eea55445, 1 0xd491b3a5f8c4362a, 1 0x8b6c7b40c6b31454, 1 0xda6bee53df260ebc, \
        1 0x3618b6bfa42968aa, 1 0xb8ec88a357688541, 1 0xb004b5055f9bace9, 1 0xca33d2782f27968e, \
        1 0x703aa883d68fa426, 1 0x385475d9fde0444d, -1 0xcbf29ce484222325, 1 0x27b47d1971676fd3, \
        1 0x8c82afab8ec2d0a6, 1 0xa51f793cafcfd5dc, 1 0x4d89d4efa2b708bc, 1 0x9c1c453448d831ed, \
        1 0x58daa9a81ac4ea0a, 1 0x5484669f57d9b06d, 1 0x9180a7052abe8a0b, 1 0xed6e7a411b27bd59, \
        1 0x9180a7052abe8a0b, 1 0xf808ab0cb69a628b, 1 0x58daa9a81ac4ea0a, 1 0x1588fdeddb20c847, \
        1 0x4d89d4efa2b708bc, 1 0x96216f3681f64b22, 1 0x8c82afab8ec2d0a6, 1 0x2e82142e4483c25e, \
        1 0x394dc70959e7adea, 1 0x45354b48e0d39d8c, -1 0xcbf29ce484222325, 1 0x06b159c5726cdedc, \
        1 0xf0fde73233a8c0b6, 1 0x538cbadf09e9edbe, 1 0x08f9871e907715ce, 1 0x1808afbdca842347, \
        1 0xf9de6dd90338960a, 1 0x39b7a001eee013d7, 1 0x303eee9b81be36ea, 1 0x00c832faf1c8c2b0, \
        1 0x303eee9b81be36ea, 1 0x15615761a283c6b1, 1 0xf9de6dd90338960a, 1 0xc1f1f6e01fddd165, \
        1 0x08f9871e907715ce, 1 0xf8f04bba2799d0dc, 1 0xf0fde73233a8c0b6, 1 0xaad7ca32ad313327, \
        1 0x0ed32897f8833455, 1 0xea7d056f8b155fcd, -1 0xcbf29ce484222325, 1 0x307c41125d1e01ab, \
        1 0x5dce309117ba0cf0, 1 0xc07bc622f39535ad, 1 0xc4f74ff13f63e67a, 1 0xc05f7a6a977339f5, \
        1 0xf3ca4c5b6d246dd9, 1 0x136f27e091064c22, 1 0xf127c21af0abc647, 1 0x08a8b903eee1adb1, \
        1 0xf127c21af0abc647, 1 0x46a629c06430fa56, 1 0xf3ca4c5b6d246dd9, 1 0xf03a2a8b3e275236, \
        1 0xc4f74ff13f63e67a, 1 0x679260a215c50b3d, 1 0x5dce309117ba0cf0, 1 0xf644d5f5ec5842cf, \
        1 0x03a5c9420561c40e, 1 0x0bd782e691050041, -1 0xcbf29ce484222325, 1 0xb6f5994feabc9aa4, \
        1 0x86234523fe528379, 1 0x6da12e5dfe65bd3d, 1 0xbe490024d0cac678, 1 0x9ed53300cf2a9d91, \
        1 0xf0897abc41c97fda, 1 0xf5550096f6648b1c, 1 0x1f6e4ed51aee0a8d, 1 0x22300a7bae6478ac, \
        1 0x1f6e4ed51aee0a8d, 1 0xecde7460023b8972, 1 0xf0897abc41c97fda, 1 0x27c254af756fadf2, \
        1 0xbe490024d0cac678, 1 0x54902ecf77c26b8b, 1 0x86234523fe528379, 1 0x6e7abd34563f0e07, \
        1 0xc0b9a5190198dbde, -1 0xcbf29ce484222325, -1 0xcbf29ce484222325, \
        -1 0xcbf29ce484222325, 1 0xe93eaa77c37c3a57, -1 0xcbf29ce484222325, 1 0xdc2317ac0f5a0713, \
        -1 0xcbf29ce484222325, 1 0x85400147bacbaf95, -1 0xcbf29ce484222325, 1 0x3bf0c873033ce9d1, \
        -1 0xcbf29ce484222325, 1 0x3bf0c873033ce9d1, -1 0xcbf29ce484222325, 1 0x85400147bacbaf95, \
        -1 0xcbf29ce484222325, 1 0xdc2317ac0f5a0713, -1 0xcbf29ce484222325, 1 0xe93eaa77c37c3a57, \
        -1 0xcbf29ce484222325]]",
    );
    test(
        -4328,
        false,
        true,
        "degs [2, 11], weber false, kummer [false, false], w [[2 0xecfb558ad0fa6eeb], \
        [1 0x211847e92edf600a, 1 0x2028ada79f8fa9bc, 1 0x29c3b85268a29679, 1 0x38a0dd63a7bc1efa, \
        1 0x687f5b093a883798, 1 0xc0a4ec772690501d, 1 0xae8306c3613d8d34, 1 0x01f06348cab35742, \
        1 0x7f20b65ddc44f3ae, 1 0x42e29b81a6ed5d59, 1 0x76684c4d158adb97, 1 0x375ecccee3c2c685]]",
    );
    test(
        -14824,
        true,
        true,
        "degs [2, 2, 13], weber false, kummer [false, false, false], w [[2 0xda9325b0b103881b], \
        [1 0x05add2133dd5d1ce, 1 0x3c7a99abd3822d3b, 1 0x38aa67a06d970f2a], \
        [3 0x3f7d2e076b67decd, 3 0x05992f3ff689f2b4, 3 0xb98147bac3d0793b, 3 0x6eee217c4f0c5e2c, \
        3 0x36aa197bb73fc823, 3 0x5b4c7c2f3372d78c, 3 0x876c9ee5ef7a5852, 3 0x1a00618bb67c3b96, \
        3 0xfaffc7130e3f477c, 3 0xc01e34f24a760bcd, 3 0x0d3ff054bc75c859, 3 0x6e8cef1e4b353f37, \
        3 0x60d82f789b0b49a4, 3 0x3090880656f2dd9e]]",
    );
    test(
        -19352,
        true,
        true,
        "degs [2, 2, 2, 5], weber false, kummer [false, false, false, true], \
        w [[2 0x8231e61dba3a2ffc], [1 0xc5205ae3dfc2cbfe, 1 0xff7b2cefdfbee1f1, \
        1 0x72777afe19405968], [3 0xc143b1898c1651a7, 3 0x169eb7fd49fb4eb4, \
        3 0x4e800ef1af1cfaf2], [7 0xd397ed2145a55c73, 7 0xccab18bc9acaf4f7, 7 0x4e7fba70f933bd85, \
        7 0x3521195fd637c9a3, 7 0x96667e8f27b39fe9, 7 0xf8207cc78cadfb94, 7 0x3442f8d66bb9e89b, \
        7 0x3cfb41e506dc88f1, -1 0xcbf29ce484222325, 7 0x961dafdee858b806, 7 0x6c47770bf73b656d, \
        7 0xf40426e40c68120f, 7 0x6c47770bf73b656d, 7 0x48ebe7d221f3dfda, 7 0x84fa21e794172487, \
        7 0x7b0edde637418da7, -1 0xcbf29ce484222325, 7 0x4fef372f4dff885a, 7 0x35ccee0e4967db3b, \
        7 0x54b50afdf6a9bc8d, 7 0x35ccee0e4967db3b, 7 0x2b23e1eb8d0be40e, 7 0x4d0af261cc9f228f, \
        7 0x824e8bf675baec7d, -1 0xcbf29ce484222325, 7 0x1b441b07a878c034, 7 0xc543bd2d4c7aab8c, \
        7 0xcdc951afb66ee3ed, 7 0xc543bd2d4c7aab8c, 7 0x20851775b96ae1d8, 7 0x46cc4673ec2e7ad7, \
        -1 0xcbf29ce484222325, -1 0xcbf29ce484222325, -1 0xcbf29ce484222325, \
        7 0x9a3936a0707f11fb, -1 0xcbf29ce484222325, 7 0x9a3936a0707f11fb, -1 0xcbf29ce484222325]]",
    );
}

#[test]
fn test_tower_numerics_nonnegative() {
    // FLINT's tower is only defined for d < 0, so these rows are not checked against it
    let test = |d: i64| {
        assert!(tower_numerics(d, false, false).is_none());
        assert!(tower_numerics(d, true, true).is_none());
    };
    test(0);
    test(1);
    test(5);
    test(8);
}

#[test]
fn test_tower_numerics_polynomials() {
    let test = |d: i64, kummer: bool, force_j: bool, out: &str| {
        let t = tower_numerics(d, kummer, force_j).unwrap();
        let levels: Vec<String> =
            t.w.iter()
                .map(|level| {
                    let fs: Vec<String> = level.iter().map(ToString::to_string).collect();
                    format!("[{}]", fs.join(", "))
                })
                .collect();
        assert_eq!(format!("[{}]", levels.join(", ")), out);
    };
    test(-15, false, false, "[[x^2+191025*x-121287375]]");
    test(-20, false, false, "[[x^2-x-1]]");
    test(-56, false, false, "[[x^2+2*x-1], [2*x+2, -2*x+2, 2*x+2]]");
    test(
        -84,
        false,
        false,
        "[[x^2+168*x-112], [254*x-168, -168*x+224, 2*x+168]]",
    );
    test(
        -119,
        false,
        false,
        "[[x^2-764872171216961*x-73694894396936499634], \
        [13247547132931477994875334476027511070*x+1276391826125514504469805952721465115810737, \
        3511454413480024629268588241064134*x+338326136639102274924095834737246234781, \
        585029449058678930788074592866*x+56367197106574264309376697664001139, \
        3453538734127511035*x-6361203452038749969013781, 764872171216961*x+147389788793872999268, \
        2*x-764872171216961, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, \
        0, 0, 0, 0, 0, 0, 0, 0, 0]]",
    );
}

#[test]
fn tower_numerics_properties() {
    ecpp_tower_numerics_gen().test_properties_with_limit(60, |(d, kummer, force_j)| {
        let h = reduced_forms(d).len();
        let t = tower_numerics(d, kummer, force_j);
        // None exactly when there is no tower: d is not a discriminant, or h = 1
        let Some(t) = t else {
            assert!(h < 2);
            return;
        };
        assert!(h >= 2);
        assert_eq!(t.weber, weber_ok(d) && !force_j);
        assert_eq!(t.degs.iter().product::<usize>(), h);
        let levels = t.degs.len();
        assert_eq!(t.w.len(), levels);
        assert_eq!(t.kummer.len(), levels);
        // the bottom polynomial is monic of degree degs[0]
        assert_eq!(t.w[0].len(), 1);
        let bottom = &t.w[0][0];
        assert_eq!(bottom.degree(), Some(u64::exact_from(t.degs[0])));
        assert_eq!(*bottom.coefficient(bottom.degree().unwrap()), 1u32);
        // with j as the invariant and a single level, it is the Hilbert class polynomial
        if !t.weber && levels == 1 {
            assert_eq!(*bottom, hilbert_class_poly(d));
        }
        assert!(!t.kummer[0]);
        let mut nn = t.degs[0];
        for lev in 1..levels {
            let m = t.degs[lev];
            let w = &t.w[lev];
            assert_eq!(w.len(), level_size(m));
            // the numerators have degree below nn, the number of roots of the level below; V' has
            // degree nn - 1 and leading coefficient nn, since V is monic
            let nn_u64 = u64::exact_from(nn);
            for f in &w[..m] {
                assert!(f.degree().is_none_or(|e| e < nn_u64));
            }
            assert_eq!(w[m].degree(), Some(nn_u64 - 1));
            assert_eq!(*w[m].coefficient(nn_u64 - 1), Integer::from(nn));
            // Kummer data only where requested and allowed; zero polynomials otherwise
            if t.kummer[lev] {
                assert!(kummer && m >= 5 && (t.weber || h <= 64));
            } else {
                assert!(w[m + 1..].iter().all(|f| f.degree().is_none()));
            }
            nn *= m;
        }
        // the Kummer flag only adds data
        if kummer {
            let u = tower_numerics(d, false, force_j).unwrap();
            assert_eq!(u.degs, t.degs);
            for lev in 0..levels {
                let n = if lev == 0 { 1 } else { t.degs[lev] + 1 };
                assert_eq!(u.w[lev][..n], t.w[lev][..n]);
            }
        }
    });
}
