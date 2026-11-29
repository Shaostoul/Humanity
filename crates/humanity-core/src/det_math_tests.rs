// Child of det_math.rs (#[path]): every function's bits, pinned (BUG-426, 2026-11-28).
//
// WHAT THIS PROVES. det_math exists so the simulation computes the same bits on every computer. The
// pins below are each function's result bits on a spread of inputs, taken from libm on the
// operator's Windows PC (i7-8700K) on 2026-11-28. libm is the same Rust code on every target, so
// Linux x64 and arm64 (CI's relay jobs run these tests) must give exactly these bits; if one does
// not, this table says which function and which input before any golden goes red.
//
// Most inputs were picked where Microsoft's maths library answers DIFFERENTLY from libm (the first
// such inputs of a fixed pseudo-random sweep, a few per function, beside two ordinary ones), so the
// table also goes red if det_math is ever backed by the platform's std methods again. Seen red so:
// with det_math calling std, 157 of the 267 pins failed on Windows (the first, "exp f64 at
// -9.927005463341821 (0xc023daa075c8886c), 0: got 0x3f099ae6dae9de15, pinned 0x3f099ae6dae9de14").
//
// powi has no platform-differing input (std's powi is the same repeated squaring on every target we
// ship), so its pins are ordinary ones and `powi_squares_in_the_pinned_order` holds its order.
use super::*;

/// f64 pins: (function, input's bits, second input's bits (powf's power, atan2's x, hypot's y, log's
/// base, powi's n as a float; 0 when unused), the result's bits). `sin_cos.0` and `.1` are its sine and
/// cosine.
const PINS_F64: &[(&str, u64, u64, u64)] = &[
    ("exp", 0x4033424cda71bb50, 0x0000000000000000, 0x41ab9103eb129246),
    ("exp", 0x40331180d9c7d1b0, 0x0000000000000000, 0x41a6c849b75dd7d6),
    ("exp", 0xc023daa075c8886c, 0x0000000000000000, 0x3f099ae6dae9de14),
    ("exp", 0xc01f282e04b9b1ac, 0x0000000000000000, 0x3f3b24977a9206c0),
    ("exp", 0xc023b20cd5a07d3a, 0x0000000000000000, 0x3f0bb7869fade09c),
    ("exp2", 0x403cdd8c686a4490, 0x0000000000000000, 0x41bd2666097173be),
    ("exp2", 0x402a0f301fb7215c, 0x0000000000000000, 0x40c0551785526c18),
    ("exp2", 0x4034211dd4d1e8ba, 0x0000000000000000, 0x4131803e58361b22),
    ("exp2", 0x402ea566d88110bc, 0x0000000000000000, 0x40e403fbec1c72d3),
    ("exp2", 0xbfc1ab03d4656100, 0x0000000000000000, 0x3fed148c4837ebd8),
    ("exp_m1", 0xbffe890dc9de4d3c, 0x0000000000000000, 0xbfeb410e7079a53a),
    ("exp_m1", 0x3fff1c9e61f19960, 0x0000000000000000, 0x4017f5ce560f6a29),
    ("exp_m1", 0xbfb79503e4e70140, 0x0000000000000000, 0xbfb6874d7a2b2a38),
    ("exp_m1", 0x3fd35a96bee75ba0, 0x0000000000000000, 0x3fd69951ef09950a),
    ("exp_m1", 0x3fea0f310262de80, 0x0000000000000000, 0x3ff41f9c91478639),
    ("ln", 0x4086a5f56440a38c, 0x0000000000000000, 0x401a57e119403ed1),
    ("ln", 0x408d6035d0a8f908, 0x0000000000000000, 0x401b6235a974358e),
    ("ln", 0x3fd567cfb9d232c1, 0x0000000000000000, 0xbff18614ac554aac),
    ("ln", 0x4016d6bb18430b0e, 0x0000000000000000, 0x3ffbdfe99c39a2c4),
    ("ln", 0x40577d5245fcfb57, 0x0000000000000000, 0x40122be0b8d43a04),
    ("ln_1p", 0x3feb6114b2e1cd33, 0x0000000000000000, 0x3fe3c85d1ee1b0b1),
    ("ln_1p", 0x3fdcf579b008dae2, 0x0000000000000000, 0x3fd7e3b9ac0cd699),
    ("ln_1p", 0x3f6e050744ea8300, 0x0000000000000000, 0x3f6df6fb55f359de),
    ("ln_1p", 0x40137e0e75ab88f5, 0x0000000000000000, 0x3ffc537d126e416e),
    ("ln_1p", 0x40115f6fabdcc61e, 0x0000000000000000, 0x3ffad02d796f375e),
    ("log2", 0x4062abbe4ed56d57, 0x0000000000000000, 0x401ce4100b2358b6),
    ("log2", 0x40830cc758cabddd, 0x0000000000000000, 0x402280e07fbaff70),
    ("log2", 0x4052638a186ced0b, 0x0000000000000000, 0x4018cd935d6b533d),
    ("log2", 0x4074455e31f541a3, 0x0000000000000000, 0x4020aec4866f6694),
    ("log2", 0x4084e56054d7b0cb, 0x0000000000000000, 0x4022c53308767fa0),
    ("log10", 0x407d889d977ae6f2, 0x0000000000000000, 0x4005653f514d5f6e),
    ("log10", 0x4066e81b8b2daecd, 0x0000000000000000, 0x40021abafb4c2c70),
    ("log10", 0x4045e04922386d35, 0x0000000000000000, 0x3ffa4189702cf1a2),
    ("log10", 0x408a143ee1d43a96, 0x0000000000000000, 0x40075f1d26aa1de6),
    ("log10", 0x4073b45f72aad90a, 0x0000000000000000, 0x4003fd4fb6794d9b),
    ("log", 0x4073af7793a677b4, 0x403317dfe896d7bd, 0x3fff34f42e198b39),
    ("log", 0x406269ef9560517c, 0x4033fbdce271767e, 0x3ffaac09bdd8280e),
    ("log", 0x40624cd49571d7ef, 0x3ffb502c8bcb3740, 0x4022a5f0ab424de3),
    ("log", 0x406dac2a291b649f, 0x4031c1f236c50a2f, 0x3ffe6bb1245f14f0),
    ("log", 0x407bfd9365b8c74b, 0x4012e9f4dccb1b4c, 0x400f6f0e1f2dd6cc),
    ("powf", 0x400eadc62a429bd5, 0x3fcb032e0b1191e0, 0x3ff53f66859570fb),
    ("powf", 0x400b531f34e9c080, 0x4002100208f6c4f4, 0x40300345a2888bd4),
    ("powf", 0x405124a93a4083de, 0xc0129e7d0284cf17, 0x3e28627bb6a6bbfe),
    ("powf", 0x4044ee5e4ccf7079, 0x3fe9e9298b2a98a8, 0x4034919ea8fe157c),
    ("powf", 0x405460d690d9c2d9, 0x400b6b49f0a7e268, 0x414b1a309c6049e4),
    ("powi", 0x4007000000000000, 0xbff0000000000000, 0x3fd642c8590b2164),
    ("powi", 0x4002000000000000, 0xc018000000000000, 0x3f7f91bd1b62b9cf),
    ("sin", 0x402c1acb03c519a0, 0x0000000000000000, 0x3fefe289a01bffec),
    ("sin", 0xc040f78f3ae76e8b, 0x0000000000000000, 0xbfe2aee27a4362ca),
    ("sin", 0xc04013a99fab11e2, 0x0000000000000000, 0xbfe585c3177b825b),
    ("sin", 0xc036bf32a5a4f3f1, 0x0000000000000000, 0x3fe5f22ab6073e9e),
    ("sin", 0x403eaf8f2d2f139c, 0x0000000000000000, 0xbfe557e664cf654b),
    ("cos", 0xc008cd1b88ceb770, 0x0000000000000000, 0xbfeff8f759b0c198),
    ("cos", 0x4043aa04e820536c, 0x0000000000000000, 0xbfaddde165a3f707),
    ("cos", 0x402b4d1112f53938, 0x0000000000000000, 0x3fddee34c435b387),
    ("cos", 0x4037e819717ce714, 0x0000000000000000, 0x3fd5a04924ca29cb),
    ("cos", 0x403d293ff44e2d20, 0x0000000000000000, 0xbfe4387fa2a2188b),
    ("tan", 0xc0191f2ff1074db8, 0x0000000000000000, 0x3f665b1d8a139073),
    ("tan", 0x401f092781f45ee0, 0x0000000000000000, 0x4024fade9e31807f),
    ("tan", 0xc010a38c5b3e52b8, 0x0000000000000000, 0xbff9f0d4d505dca6),
    ("tan", 0x403730b416f11bd0, 0x0000000000000000, 0x400485c06114a3bf),
    ("tan", 0xc03b3fb53489fc3c, 0x0000000000000000, 0x3ffa5f6ef1e4dc5c),
    ("sin_cos.0", 0xc0465dd7ed1c4184, 0x0000000000000000, 0xbfe5d51b5eddfa8a),
    ("sin_cos.0", 0xc045957e1bfb58d6, 0x0000000000000000, 0x3fe74613e41fffc7),
    ("sin_cos.0", 0xc047e0614541cfc1, 0x0000000000000000, 0x3fe2d42c50e4daa6),
    ("sin_cos.0", 0xbfe657f5eaef5f40, 0x0000000000000000, 0xbfe4926116a11fbe),
    ("sin_cos.0", 0x40395cb0f395e150, 0x0000000000000000, 0x3fcd191ca15cf7ee),
    ("sin_cos.1", 0x403f239c6b9499e4, 0x0000000000000000, 0x3feec81f90fe5d46),
    ("sin_cos.1", 0x402c2fe707860bc0, 0x0000000000000000, 0x3fa651e792cd3633),
    ("sin_cos.1", 0xc04665560ee6853c, 0x0000000000000000, 0x3fe613fad0e40736),
    ("sin_cos.1", 0x402abc766827a408, 0x0000000000000000, 0x3fe6414dbe5ba77d),
    ("sin_cos.1", 0xc02ce516890f80f0, 0x0000000000000000, 0xbfd38a4d8d283f09),
    ("asin", 0xbfe795dc0331ed64, 0x0000000000000000, 0xbfea8496c30a7486),
    ("asin", 0x3fea42b4d4fbe4ae, 0x0000000000000000, 0x3feecd166be84a92),
    ("asin", 0x3fe1073b94bf1470, 0x0000000000000000, 0x3fe1f4ad412d6c12),
    ("asin", 0xbfefb5e1073771e0, 0x0000000000000000, 0xbff6fa9117f03717),
    ("asin", 0xbfe07edfdaa98d14, 0x0000000000000000, 0xbfe154986a3945db),
    ("acos", 0x3fad14caea8ac9c0, 0x0000000000000000, 0x3ff83934ead8cd4f),
    ("acos", 0x3fd2494e8b4cdaac, 0x0000000000000000, 0x3ff47f1db30f1149),
    ("acos", 0x3fdb7f005b206f9c, 0x0000000000000000, 0x3ff2070890f18429),
    ("acos", 0x3fe041d5f6c3935e, 0x0000000000000000, 0x3ff09b353ad37795),
    ("acos", 0x3fe558e5720745dc, 0x0000000000000000, 0x3feae540cc5ac586),
    ("atan", 0x405821b9b0e22f64, 0x0000000000000000, 0x3ff8f78cae12e140),
    ("atan", 0x404dab55a923edcc, 0x0000000000000000, 0x3ff8dcf5ed3d508a),
    ("atan", 0xc0066f92582b6940, 0x0000000000000000, 0xbff3a7071d4de049),
    ("atan", 0xc0179140776b2990, 0x0000000000000000, 0xbff67158a73dc62a),
    ("atan", 0xc02da363b663ac18, 0x0000000000000000, 0xbff80e001f12e44c),
    ("atan2", 0x4012e80c11df9608, 0x40126b7430a36c6c, 0x3fe98cca59032595),
    ("atan2", 0xc0200b2ad225f80e, 0xc02336c93b272142, 0xc003912650eca3d9),
    ("atan2", 0x3ff6e7d259bc4c88, 0xc020150508b69f63, 0x4007b92510dc2e28),
    ("atan2", 0x4007aa2be448bff0, 0x40095738a24a3740, 0x3fe809ed1e2356a0),
    ("atan2", 0x40114e3184aab4b8, 0x401b3785e1b9077c, 0x3fe21f8fb5648525),
    ("sinh", 0xbfefc6e2b12c2f80, 0x0000000000000000, 0xbff2a1acb26577cc),
    ("sinh", 0x401d735d9d1c0d38, 0x0000000000000000, 0x4088a01a04dcea4d),
    ("sinh", 0xc00472cefda18fe8, 0x0000000000000000, 0xc0199d59d04107d7),
    ("sinh", 0xc019fab310aadbbf, 0x0000000000000000, 0xc074ada5fc3bdd63),
    ("sinh", 0x3ff4942f9caa0400, 0x0000000000000000, 0x3ffabda76fc6d40b),
    ("cosh", 0x4009d1a30827fbd8, 0x0000000000000000, 0x402940b1c53451b5),
    ("cosh", 0xc002a53b3f51c418, 0x0000000000000000, 0x4014c3aa0518c75a),
    ("cosh", 0xc002d92672f40ff4, 0x0000000000000000, 0x4015499ea16446db),
    ("cosh", 0xbfe54ae5627c44e0, 0x0000000000000000, 0x3ff3acb2f61060ed),
    ("cosh", 0x4017c400f10cc6d8, 0x0000000000000000, 0x4067c793cca05353),
    ("tanh", 0xbff7e619052a5b18, 0x0000000000000000, 0xbfeced8f2e964332),
    ("tanh", 0xbfd6cee19d530040, 0x0000000000000000, 0xbfd5e3a30108b870),
    ("tanh", 0x3fb004df74920900, 0x0000000000000000, 0x3fafff0ec5a287f9),
    ("tanh", 0x3fd84374b4c858c0, 0x0000000000000000, 0x3fd72a08ab49c5cc),
    ("tanh", 0x3fc9eac19eb24a00, 0x0000000000000000, 0x3fc9918d0aba7152),
    ("asinh", 0xc056a3f1f1c6ca6a, 0x0000000000000000, 0xc014cbfd4a05c582),
    ("asinh", 0xc014b7547d320200, 0x0000000000000000, 0xc002c6922b694809),
    ("asinh", 0x40235ec5376e5d30, 0x0000000000000000, 0x4007bb2ad0b400f4),
    ("asinh", 0xc03787d53958c5c8, 0x0000000000000000, 0xc00ed0b0ef9f2d72),
    ("asinh", 0x402357d9e3f09950, 0x0000000000000000, 0x4007b8529d0c2fd3),
    ("acosh", 0x404ab7ec9dfe838f, 0x0000000000000000, 0x4012afadc3b075a8),
    ("acosh", 0x404ff5967ae20bb9, 0x0000000000000000, 0x4013671d2d675fb2),
    ("acosh", 0x40565254fd0d331b, 0x0000000000000000, 0x4014bd679311fe8c),
    ("acosh", 0x40512d13846e0fdb, 0x0000000000000000, 0x4013b10e55372b3a),
    ("acosh", 0x4021da74210dd401, 0x0000000000000000, 0x400708451f5dba33),
    ("atanh", 0xbfe78449c646aec3, 0x0000000000000000, 0xbfee0eb5b0c8f895),
    ("atanh", 0xbfd5c843139a6f0c, 0x0000000000000000, 0xbfd6afe672a2bd86),
    ("atanh", 0x3fdeffc49292f0d0, 0x0000000000000000, 0x3fe0ead547ea91ed),
    ("atanh", 0x3fd6a2c146897228, 0x0000000000000000, 0x3fd7a8500c8ef366),
    ("atanh", 0x3fe1518698e4a2ce, 0x0000000000000000, 0x3fe36327708c740f),
    ("cbrt", 0x404b59b3ab20fc80, 0x0000000000000000, 0x400e5e4c357ee170),
    ("cbrt", 0xc064a6637fe33dbc, 0x0000000000000000, 0xc015f2b4ccb9db63),
    ("cbrt", 0xc0777bc1785f71c4, 0x0000000000000000, 0xc01cdd2327f2704f),
    ("cbrt", 0x408e2d9f5c2f3a64, 0x0000000000000000, 0x4023c4c8adc351f3),
    ("cbrt", 0xc072e6d1a7eb288e, 0x0000000000000000, 0xc01ad96c59b83d61),
    ("hypot", 0xc0221d5788e12e70, 0xc050320017525369, 0x40505a53b56a1a4c),
    ("hypot", 0xc041cf8d33d8efde, 0x4048873927f1536c, 0x404e5009291c6707),
    ("hypot", 0x404ab57c04d76fe8, 0x40582e80454d7672, 0x405b9fc8362d03eb),
    ("hypot", 0xc0573f64b81dc526, 0x4021b211270898f0, 0x40575a458d40434c),
    ("hypot", 0x405885e6945d5a8e, 0x40346dbc25e69be8, 0x40590c993abda015),
];

/// f32 pins, the same shape.
const PINS_F32: &[(&str, u32, u32, u32)] = &[
    ("exp", 0xc18c1c58, 0x00000000, 0x32d4ba86),
    ("exp", 0xc15645be, 0x00000000, 0x35ccfcb2),
    ("exp", 0x4120b698, 0x00000000, 0x46b3ed2e),
    ("exp", 0xbfe87980, 0x00000000, 0x3e268b74),
    ("exp", 0xc0d3ce46, 0x00000000, 0x3aaef66c),
    ("exp2", 0x41923950, 0x00000000, 0x489b3332),
    ("exp2", 0xc0bb41e4, 0x00000000, 0x3c8dd935),
    ("exp2", 0xc16bae50, 0x00000000, 0x381a565b),
    ("exp2", 0x400387f0, 0x00000000, 0x4084fd65),
    ("exp2", 0x4162871c, 0x00000000, 0x468ed02f),
    ("exp_m1", 0x3ed37d80, 0x00000000, 0x3f02ee22),
    ("exp_m1", 0x409f11da, 0x00000000, 0x430f2928),
    ("exp_m1", 0xbeeb2ef0, 0x00000000, 0xbebc91f8),
    ("exp_m1", 0x3fcbac74, 0x00000000, 0x407a3785),
    ("exp_m1", 0x404cba48, 0x00000000, 0x41bc09de),
    ("ln", 0x413585c8, 0x00000000, 0x401b7151),
    ("ln", 0x43642ef3, 0x00000000, 0x40adc3c9),
    ("ln", 0x43b029c7, 0x00000000, 0x40bbaa76),
    ("ln", 0x44308d37, 0x00000000, 0x40d1eac4),
    ("ln", 0x443bfb56, 0x00000000, 0x40d3ecaa),
    ("ln_1p", 0x405fad8c, 0x00000000, 0x3fc060f1),
    ("ln_1p", 0x4119718d, 0x00000000, 0x4017091d),
    ("ln_1p", 0x40e3431d, 0x00000000, 0x4005e508),
    ("ln_1p", 0x40792180, 0x00000000, 0x3fcb3b00),
    ("ln_1p", 0x40c01a7f, 0x00000000, 0x3ff922b8),
    ("log2", 0x439dae9b, 0x00000000, 0x4104d062),
    ("log2", 0x42fa7111, 0x00000000, 0x40defc91),
    ("log2", 0x43227e78, 0x00000000, 0x40eb040a),
    ("log2", 0x4396b653, 0x00000000, 0x4103c53b),
    ("log2", 0x4418fb27, 0x00000000, 0x41141d87),
    ("log10", 0x4365ffd1, 0x00000000, 0x40172687),
    ("log10", 0x4367bb2f, 0x00000000, 0x40175be8),
    ("log10", 0x43b309b4, 0x00000000, 0x40237454),
    ("log10", 0x443c6f82, 0x00000000, 0x4038246c),
    ("log10", 0x423613fe, 0x00000000, 0x3fd43fd2),
    ("log", 0x421680cf, 0x410e0a1a, 0x3fd4a8b1),
    ("log", 0x437c4430, 0x410ef616, 0x40219f63),
    ("log", 0x41a97833, 0x419bf41b, 0x3f8394f9),
    ("log", 0x418ea80c, 0x418a444e, 0x3f816760),
    ("log", 0x4353709d, 0x4014cbe2, 0x40cb10f0),
    ("powf", 0x429924fe, 0x402cb278, 0x47ecf888),
    ("powf", 0x417b6a06, 0x3ed07eb0, 0x40447b2a),
    ("powf", 0x417c6a2b, 0xbf534200, 0x3dd23d3f),
    ("powf", 0x42c7cb21, 0xc08438f5, 0x31bbee54),
    ("powf", 0x4269433f, 0x40961624, 0x4d368306),
    ("powi", 0xbfb00000, 0x40800000, 0x4064c400),
    ("powi", 0x3f800000, 0x40000000, 0x3f800000),
    ("powi", 0xc0180000, 0xc0c00000, 0x3bb6961a),
    ("powi", 0x40180000, 0xc0c00000, 0x3bb6961a),
    ("powi", 0x40080000, 0xc0c00000, 0x3c31efe2),
    ("sin", 0xc1fe0b24, 0x00000000, 0xbeaa82aa),
    ("sin", 0x41016584, 0x00000000, 0x3f791083),
    ("sin", 0xc2000dee, 0x00000000, 0xbf100ea4),
    ("sin", 0xc219e421, 0x00000000, 0xbf32e24b),
    ("sin", 0xc19e43ac, 0x00000000, 0xbf4dbf44),
    ("cos", 0xc22f92ae, 0x00000000, 0x3f7efc4b),
    ("cos", 0xbfdccd80, 0x00000000, 0xbe1d4d16),
    ("cos", 0xc1fe4654, 0x00000000, 0x3f6ed287),
    ("cos", 0x4245b046, 0x00000000, 0x3f2a3b95),
    ("cos", 0xc1abe40f, 0x00000000, 0xbf601208),
    ("tan", 0xbfce7fa0, 0x00000000, 0x41bc3d53),
    ("tan", 0xc0f1ea30, 0x00000000, 0xc05344ca),
    ("tan", 0xc10f68d8, 0x00000000, 0x3efebe29),
    ("tan", 0x41426804, 0x00000000, 0xbee22db3),
    ("tan", 0xc10b9264, 0x00000000, 0x3f584cbe),
    ("sin_cos.0", 0xc19eea85, 0x00000000, 0xbf597605),
    ("sin_cos.0", 0x3d345400, 0x00000000, 0x3d344517),
    ("sin_cos.0", 0x42205148, 0x00000000, 0x3f309c36),
    ("sin_cos.0", 0x3fdb1fc0, 0x00000000, 0x3f7d749b),
    ("sin_cos.0", 0xc154abac, 0x00000000, 0xbf29ddcc),
    ("sin_cos.1", 0xc232234e, 0x00000000, 0x3f59f43c),
    ("sin_cos.1", 0xc196086e, 0x00000000, 0x3f7ed5c0),
    ("sin_cos.1", 0x41d01d7c, 0x00000000, 0x3f22c8a9),
    ("sin_cos.1", 0xc21a321b, 0x00000000, 0x3f28fd8d),
    ("sin_cos.1", 0x42394168, 0x00000000, 0xbf30822f),
    ("asin", 0x3f330224, 0x00000000, 0x3f463bca),
    ("asin", 0x3e087b60, 0x00000000, 0x3e08e3a8),
    ("asin", 0x3f030804, 0x00000000, 0x3f098e3b),
    ("asin", 0x3ed914ec, 0x00000000, 0x3ee02d13),
    ("asin", 0x3f6a2f00, 0x00000000, 0x3f93d5cd),
    ("acos", 0x3d3686a0, 0x00000000, 0x3fc35b2a),
    ("acos", 0xbf0eec24, 0x00000000, 0x400a7091),
    ("acos", 0xbf42fecf, 0x00000000, 0x401bf362),
    ("acos", 0x3edca350, 0x00000000, 0x3f9008d4),
    ("acos", 0xbf1d5a53, 0x00000000, 0x400ee562),
    ("atan", 0xc20795c0, 0x00000000, 0xbfc5496b),
    ("atan", 0x429ee010, 0x00000000, 0x3fc77360),
    ("atan", 0xc204bd60, 0x00000000, 0xbfc534b8),
    ("atan", 0x41f22c60, 0x00000000, 0x3fc4d5c8),
    ("atan", 0xc1580a28, 0x00000000, 0xbfbf9976),
    ("atan2", 0x40d0ece0, 0x3f9bfbb0, 0x3fb1714d),
    ("atan2", 0x3f863e88, 0xc0a2fccc, 0x403c10b2),
    ("atan2", 0x40d00bd0, 0x40ff4a80, 0x3f2f0c64),
    ("atan2", 0xc0d050ca, 0xbf972d00, 0xbfe008dd),
    ("atan2", 0xbf4c9320, 0x400ebfd0, 0xbeb0248a),
    ("sinh", 0x40e6ddbc, 0x00000000, 0x4429e2b5),
    ("sinh", 0x40c6f744, 0x00000000, 0x437ac4e5),
    ("sinh", 0xc10277e0, 0x00000000, 0xc4d962fb),
    ("sinh", 0xc08fe1c5, 0x00000000, 0xc233594d),
    ("sinh", 0xc10d4d5c, 0x00000000, 0xc555ee2e),
    ("cosh", 0xc086078e, 0x00000000, 0x4203de24),
    ("cosh", 0x4065be98, 0x00000000, 0x419102fa),
    ("cosh", 0x41186a4a, 0x00000000, 0x45d63bc4),
    ("cosh", 0xc0f8dad6, 0x00000000, 0x449506d0),
    ("cosh", 0x3ff88ac0, 0x00000000, 0x4063a839),
    ("tanh", 0xc09a7e7c, 0x00000000, 0xbf7ff79b),
    ("tanh", 0xc1096db3, 0x00000000, 0xbf7fffff),
    ("tanh", 0xbdf8dc00, 0x00000000, 0xbdf7a449),
    ("tanh", 0x3f36b070, 0x00000000, 0x3f1cea28),
    ("tanh", 0x3f02f0a0, 0x00000000, 0x3ef1341e),
    ("asinh", 0x421b6f98, 0x00000000, 0x408b4dd7),
    ("asinh", 0xc22a9287, 0x00000000, 0xc08e46dc),
    ("asinh", 0x4203152c, 0x00000000, 0x4085da6e),
    ("asinh", 0xc2aca39b, 0x00000000, 0xc0a4d6ee),
    ("asinh", 0xc1bc59a0, 0x00000000, 0xc0768eb0),
    ("acosh", 0x41926ae9, 0x00000000, 0x40665cec),
    ("acosh", 0x41971281, 0x00000000, 0x40685e69),
    ("acosh", 0x41c7478d, 0x00000000, 0x407a1cda),
    ("acosh", 0x4258c210, 0x00000000, 0x4095f006),
    ("acosh", 0x421e2c25, 0x00000000, 0x408bda24),
    ("atanh", 0xbf461535, 0x00000000, 0xbf83cb03),
    ("atanh", 0x3f166c64, 0x00000000, 0x3f2c89e9),
    ("atanh", 0x3e8dc4a0, 0x00000000, 0x3e919147),
    ("atanh", 0xbe42b3fc, 0x00000000, 0xbe451a08),
    ("atanh", 0xbf1ee3d0, 0x00000000, 0xbf39e0a2),
    ("cbrt", 0x4407668a, 0x00000000, 0x41026bb8),
    ("cbrt", 0x446c1090, 0x00000000, 0x411cf85a),
    ("cbrt", 0x43cef4c4, 0x00000000, 0x40ee7afd),
    ("cbrt", 0x43a0c618, 0x00000000, 0x40db3aad),
    ("cbrt", 0xc43c682f, 0x00000000, 0xc1119a8a),
    ("hypot", 0xc1f8cb64, 0xc1e42efc, 0x4228cb69),
    ("hypot", 0xc172bbb8, 0xc2c56a9a, 0x42c7bc06),
    ("hypot", 0x421432bc, 0xc1f26028, 0x423f7094),
    ("hypot", 0xc2887928, 0xc28e91a0, 0x42c55c11),
    ("hypot", 0xc257c27b, 0x41b70484, 0x426a5cfb),
];

/// Every function's name as the tables write it.
const NAMES: &[&str] = &[
    "exp", "exp2", "exp_m1", "ln", "ln_1p", "log2", "log10", "log", "powf", "powi", "sin", "cos", "tan",
    "sin_cos.0", "sin_cos.1", "asin", "acos", "atan", "atan2", "sinh", "cosh", "tanh", "asinh", "acosh",
    "atanh", "cbrt", "hypot",
];

/// One f64 pin's function, by its name.
fn of_f64(name: &str, a: f64, b: f64) -> f64 {
    match name {
        "exp" => exp(a),
        "exp2" => exp2(a),
        "exp_m1" => exp_m1(a),
        "ln" => ln(a),
        "ln_1p" => ln_1p(a),
        "log2" => log2(a),
        "log10" => log10(a),
        "log" => log(a, b),
        "powf" => powf(a, b),
        "powi" => powi(a, b as i32),
        "sin" => sin(a),
        "cos" => cos(a),
        "tan" => tan(a),
        "sin_cos.0" => sin_cos(a).0,
        "sin_cos.1" => sin_cos(a).1,
        "asin" => asin(a),
        "acos" => acos(a),
        "atan" => atan(a),
        "atan2" => atan2(a, b),
        "sinh" => sinh(a),
        "cosh" => cosh(a),
        "tanh" => tanh(a),
        "asinh" => asinh(a),
        "acosh" => acosh(a),
        "atanh" => atanh(a),
        "cbrt" => cbrt(a),
        "hypot" => hypot(a, b),
        other => panic!("no function {other}"),
    }
}

/// One f32 pin's function, by its name.
fn of_f32(name: &str, a: f32, b: f32) -> f32 {
    match name {
        "exp" => exp(a),
        "exp2" => exp2(a),
        "exp_m1" => exp_m1(a),
        "ln" => ln(a),
        "ln_1p" => ln_1p(a),
        "log2" => log2(a),
        "log10" => log10(a),
        "log" => log(a, b),
        "powf" => powf(a, b),
        "powi" => powi(a, b as i32),
        "sin" => sin(a),
        "cos" => cos(a),
        "tan" => tan(a),
        "sin_cos.0" => sin_cos(a).0,
        "sin_cos.1" => sin_cos(a).1,
        "asin" => asin(a),
        "acos" => acos(a),
        "atan" => atan(a),
        "atan2" => atan2(a, b),
        "sinh" => sinh(a),
        "cosh" => cosh(a),
        "tanh" => tanh(a),
        "asinh" => asinh(a),
        "acosh" => acosh(a),
        "atanh" => atanh(a),
        "cbrt" => cbrt(a),
        "hypot" => hypot(a, b),
        other => panic!("no function {other}"),
    }
}

/// EVERY FUNCTION GIVES THE PINNED BITS, in both widths (the module comment says why and how the
/// pins were taken). All the misses are listed, not only the first.
#[test]
fn every_function_gives_the_pinned_bits() {
    let mut missed = Vec::new();
    for &(name, a, b, want) in PINS_F64 {
        let got = of_f64(name, f64::from_bits(a), f64::from_bits(b)).to_bits();
        if got != want {
            missed.push(format!("{name} f64 at {} ({a:#018x}), {}: got {got:#018x}, pinned {want:#018x}", f64::from_bits(a), f64::from_bits(b)));
        }
    }
    for &(name, a, b, want) in PINS_F32 {
        let got = of_f32(name, f32::from_bits(a), f32::from_bits(b)).to_bits();
        if got != want {
            missed.push(format!("{name} f32 at {} ({a:#010x}), {}: got {got:#010x}, pinned {want:#010x}", f32::from_bits(a), f32::from_bits(b)));
        }
    }
    let total = PINS_F64.len() + PINS_F32.len();
    assert!(missed.is_empty(), "{} of the {total} pins gave other bits on this computer:\n  {}", missed.len(), missed.join("\n  "));
}

/// The tables cover every function in both widths, so a function added to det_math without a pin, or
/// a pin naming a function that is gone, is seen.
#[test]
fn the_pins_cover_every_function() {
    for name in NAMES {
        assert!(PINS_F64.iter().any(|p| p.0 == *name), "no f64 pin for {name}");
        assert!(PINS_F32.iter().any(|p| p.0 == *name), "no f32 pin for {name}");
    }
    for p in PINS_F64.iter().map(|p| p.0).chain(PINS_F32.iter().map(|p| p.0)) {
        assert!(NAMES.contains(&p), "a pin for {p}, which NAMES does not list");
    }
}

/// powi squares in the order compiler-rt and LLVM use (the result starts at 1 and takes the running
/// square at each set bit; the reciprocal last for a negative power), on cases whose bits are known
/// exactly, and where the order shows: 1.1^5 multiplies 1.1 * 1.1^4, not 1.1^2 * 1.1^2 * 1.1.
#[test]
fn powi_squares_in_the_pinned_order() {
    assert_eq!(powi(3.0_f64, 4).to_bits(), 81.0_f64.to_bits());
    assert_eq!(powi(-2.0_f64, 3).to_bits(), (-8.0_f64).to_bits());
    assert_eq!(powi(2.0_f64, -2).to_bits(), 0.25_f64.to_bits());
    assert_eq!(powi(7.5_f32, 0).to_bits(), 1.0_f32.to_bits());
    let x = 1.1_f64;
    let x2 = x * x;
    let x4 = x2 * x2;
    assert_eq!(powi(x, 5).to_bits(), (x * x4).to_bits(), "powi(1.1, 5) is not 1.1 * (1.1^2)^2");
    assert_eq!(powi(x, -5).to_bits(), (1.0 / (x * x4)).to_bits());
}

