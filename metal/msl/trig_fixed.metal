struct u128 {
    ulong hi;
    ulong lo;
};

struct fx {
    u128 m;
    bool neg;
};

constant u128 FX_PI_128 = u128{0x01921fb54442d184ul, 0x69898cc51701b83aul};
constant u128 FX_SIN_R[5] = {u128{0x0aaaaaaaaaaaaaaaul, 0xaaaaaaaaaaaaaaabul}, u128{0x0333333333333333ul, 0x3333333333333333ul}, u128{0x0186186186186186ul, 0x1861861861861862ul}, u128{0x00e38e38e38e38e3ul, 0x8e38e38e38e38e39ul}, u128{0x0094f2094f2094f2ul, 0x094f2094f2094f21ul}};
constant u128 FX_COS_R[6] = {u128{0x2000000000000000ul, 0x0000000000000000ul}, u128{0x0555555555555555ul, 0x5555555555555555ul}, u128{0x0222222222222222ul, 0x2222222222222222ul}, u128{0x0124924924924924ul, 0x9249249249249249ul}, u128{0x00b60b60b60b60b6ul, 0x0b60b60b60b60b61ul}, u128{0x007c1f07c1f07c1ful, 0x07c1f07c1f07c1f0ul}};
constant u128 FX_T256[256] = {
    u128{0x0000000000000000ul, 0x0000000000000000ul}, u128{0x0192155f7a3667dful, 0x938a73db97fb419eul},
    u128{0x0323ecbe21bb027cul, 0xdda85e552cadf146ul}, u128{0x04b54824b3867d73ul, 0x2fbbaba04a69e1aeul},
    u128{0x0645e9af0a6d0af8ul, 0x7639cb644a5dfb9cul}, u128{0x07d59395aa5cc38dul, 0x1382394d72b6bc52ul},
    u128{0x0964083747309d11ul, 0x3000a89a11e07c20ul}, u128{0x0af10a22459fe32aul, 0x63feef3bb58b1f11ul},
    u128{0x0c7c5c1e34d3055bul, 0x25cc8c00e4fccd85ul}, u128{0x0e05c1353f27b17eul, 0x50ebc61ade6ca83dul},
    u128{0x0f8cfcbd90af8d57ul, 0xa4221dc4ba772599ul}, u128{0x1111d262b1f67760ul, 0x93082adeaa668861ul},
    u128{0x1294062ed59f05a8ul, 0xb5c974ee7b4d7eeaul}, u128{0x14135c9417660143ul, 0x25f12be894607981ul},
    u128{0x158f9a75ab1fdcfeul, 0x1023f2a7309dff08ul}, u128{0x17088530fa459eaeul, 0xd3987de6ce8dbc77ul},
    u128{0x187de2a6aea962d1ul, 0xa6245854b3dfbb87ul}, u128{0x19ef7943a8ed8a2dul, 0xb5025217b755ac5dul},
    u128{0x1b5d1009e15cc02bul, 0x66c5972e8305c606ul}, u128{0x1cc66e9931c45e16ul, 0x850e59c37f8f5a3aul},
    u128{0x1e2b5d3806f63b1eul, 0x0d891d3c684161e4ul}, u128{0x1f8ba4dbf89ab9fbul, 0x44f80f922252171aul},
    u128{0x20e70f3245ffdb2dul, 0x2ff5e5c5fca202b0ul}, u128{0x223d66a836964508ul, 0x6e24b2a0d8763213ul},
    u128{0x238e76735cd190d9ul, 0x2ee933fb2ffd521aul}, u128{0x24da0a99ba25bd51ul, 0x2c5e0864479c705cul},
    u128{0x261feff9c2e069c2ul, 0x0673b2116b21e972ul}, u128{0x275ff45240a17278ul, 0xf8978e55258e2b9aul},
    u128{0x2899e64a123bac30ul, 0x0ed459fb8d6688d3ul}, u128{0x29cd9577c7cbd227ul, 0x8527db9d664d1a29ul},
    u128{0x2afad26919d93f45ul, 0x46fb36a022706a53ul}, u128{0x2c216eaa3a59bdb6ul, 0xb932b40357252f34ul},
    u128{0x2d413cccfe779921ul, 0x165f626cdd52afa8ul}, u128{0x2e5a106fdfff2c86ul, 0xa77878ec8ae2fd37ul},
    u128{0x2f6bbe44d55f5dbcul, 0x2b214c83d4a35b57ul}, u128{0x30761c17ff2edba4ul, 0x2f7c1c572e2c82f6ul},
    u128{0x317900d62a2e8169ul, 0xd0f689766499cc9bul}, u128{0x3274449324c7f69eul, 0xa0cd4906f85a4c89ul},
    u128{0x3367c08fe70e8167ul, 0x88ebcc76dc5e692aul}, u128{0x34534f408c4f03bbul, 0x5d13fa883a2afbe4ul},
    u128{0x3536cc521d434606ul, 0x7d8c3a2db6b20f9aul}, u128{0x361214b02a03ff36ul, 0xc92e7f80198d5d29ul},
    u128{0x36e5068a32dc7b21ul, 0xcb066d8c94f690fful}, u128{0x37af8158df2a533eul, 0xd2c66a9c7fb0eb9bul},
    u128{0x387165e3017b61a4ul, 0x7d3a2a0dcbe31604ul}, u128{0x392a96426823e9edul, 0x0489e16b99fd5457ul},
    u128{0x39daf5e8798ee5e1ul, 0x84944a54a7522a4cul}, u128{0x3a8269a29b927358ul, 0x856b516d286d7a09ul},
    u128{0x3b20d79e651a8c51ul, 0x5f98408c6b075860ul}, u128{0x3bb6276d998478c1ul, 0xe1be3083ed992c07ul},
    u128{0x3c424209ed0dc97ful, 0x59c49f6cd6ca1cc5ul}, u128{0x3cc511d891c223ddul, 0x29521af7115755a9ul},
    u128{0x3d3e82ad8c5bb4bbul, 0x058f171fc0edc631ul}, u128{0x3dae81ced092c67aul, 0x0b1e47d67307ff09ul},
    u128{0x3e14fdf72461ae54ul, 0xb1eb71ad2622246ful}, u128{0x3e71e758c9cb118aul, 0x11412b823466ca60ul},
    u128{0x3ec52f9feeb96055ul, 0x885ca8d87f4a9c8cul}, u128{0x3f0ec9f4e297526aul, 0xc959de3ff2d705daul},
    u128{0x3f4eaafe114a2d42ul, 0xfab9af6547076aeful}, u128{0x3f84c8e1c33fa68ful, 0x64334765676d9d3cul},
    u128{0x3fb11b47a24a4b3cul, 0x104e43bf71c9ba7cul}, u128{0x3fd39b5a0310742aul, 0x43d9a18cfc6ae162ul},
    u128{0x3fec43c6f2dafbc7ul, 0x5087a3b6abd6514ful}, u128{0x3ffb10c1099a1976ul, 0x5595d548d9a585cdul},
    u128{0x4000000000000000ul, 0x0000000000000000ul}, u128{0x3ffb10c1099a1976ul, 0x5595d548d9a585cdul},
    u128{0x3fec43c6f2dafbc7ul, 0x5087a3b6abd6514ful}, u128{0x3fd39b5a0310742aul, 0x43d9a18cfc6ae162ul},
    u128{0x3fb11b47a24a4b3cul, 0x104e43bf71c9ba7cul}, u128{0x3f84c8e1c33fa68ful, 0x64334765676d9d3cul},
    u128{0x3f4eaafe114a2d42ul, 0xfab9af6547076aeful}, u128{0x3f0ec9f4e297526aul, 0xc959de3ff2d705daul},
    u128{0x3ec52f9feeb96055ul, 0x885ca8d87f4a9c8cul}, u128{0x3e71e758c9cb118aul, 0x11412b823466ca60ul},
    u128{0x3e14fdf72461ae54ul, 0xb1eb71ad2622246ful}, u128{0x3dae81ced092c67aul, 0x0b1e47d67307ff09ul},
    u128{0x3d3e82ad8c5bb4bbul, 0x058f171fc0edc631ul}, u128{0x3cc511d891c223ddul, 0x29521af7115755a9ul},
    u128{0x3c424209ed0dc97ful, 0x59c49f6cd6ca1cc5ul}, u128{0x3bb6276d998478c1ul, 0xe1be3083ed992c07ul},
    u128{0x3b20d79e651a8c51ul, 0x5f98408c6b075860ul}, u128{0x3a8269a29b927358ul, 0x856b516d286d7a09ul},
    u128{0x39daf5e8798ee5e1ul, 0x84944a54a7522a4cul}, u128{0x392a96426823e9edul, 0x0489e16b99fd5457ul},
    u128{0x387165e3017b61a4ul, 0x7d3a2a0dcbe31604ul}, u128{0x37af8158df2a533eul, 0xd2c66a9c7fb0eb9bul},
    u128{0x36e5068a32dc7b21ul, 0xcb066d8c94f690fful}, u128{0x361214b02a03ff36ul, 0xc92e7f80198d5d29ul},
    u128{0x3536cc521d434606ul, 0x7d8c3a2db6b20f9aul}, u128{0x34534f408c4f03bbul, 0x5d13fa883a2afbe4ul},
    u128{0x3367c08fe70e8167ul, 0x88ebcc76dc5e692aul}, u128{0x3274449324c7f69eul, 0xa0cd4906f85a4c89ul},
    u128{0x317900d62a2e8169ul, 0xd0f689766499cc9bul}, u128{0x30761c17ff2edba4ul, 0x2f7c1c572e2c82f6ul},
    u128{0x2f6bbe44d55f5dbcul, 0x2b214c83d4a35b57ul}, u128{0x2e5a106fdfff2c86ul, 0xa77878ec8ae2fd37ul},
    u128{0x2d413cccfe779921ul, 0x165f626cdd52afa8ul}, u128{0x2c216eaa3a59bdb6ul, 0xb932b40357252f34ul},
    u128{0x2afad26919d93f45ul, 0x46fb36a022706a53ul}, u128{0x29cd9577c7cbd227ul, 0x8527db9d664d1a29ul},
    u128{0x2899e64a123bac30ul, 0x0ed459fb8d6688d3ul}, u128{0x275ff45240a17278ul, 0xf8978e55258e2b9aul},
    u128{0x261feff9c2e069c2ul, 0x0673b2116b21e972ul}, u128{0x24da0a99ba25bd51ul, 0x2c5e0864479c705cul},
    u128{0x238e76735cd190d9ul, 0x2ee933fb2ffd521aul}, u128{0x223d66a836964508ul, 0x6e24b2a0d8763213ul},
    u128{0x20e70f3245ffdb2dul, 0x2ff5e5c5fca202b0ul}, u128{0x1f8ba4dbf89ab9fbul, 0x44f80f922252171aul},
    u128{0x1e2b5d3806f63b1eul, 0x0d891d3c684161e4ul}, u128{0x1cc66e9931c45e16ul, 0x850e59c37f8f5a3aul},
    u128{0x1b5d1009e15cc02bul, 0x66c5972e8305c606ul}, u128{0x19ef7943a8ed8a2dul, 0xb5025217b755ac5dul},
    u128{0x187de2a6aea962d1ul, 0xa6245854b3dfbb87ul}, u128{0x17088530fa459eaeul, 0xd3987de6ce8dbc77ul},
    u128{0x158f9a75ab1fdcfeul, 0x1023f2a7309dff08ul}, u128{0x14135c9417660143ul, 0x25f12be894607981ul},
    u128{0x1294062ed59f05a8ul, 0xb5c974ee7b4d7eeaul}, u128{0x1111d262b1f67760ul, 0x93082adeaa668861ul},
    u128{0x0f8cfcbd90af8d57ul, 0xa4221dc4ba772599ul}, u128{0x0e05c1353f27b17eul, 0x50ebc61ade6ca83dul},
    u128{0x0c7c5c1e34d3055bul, 0x25cc8c00e4fccd85ul}, u128{0x0af10a22459fe32aul, 0x63feef3bb58b1f11ul},
    u128{0x0964083747309d11ul, 0x3000a89a11e07c20ul}, u128{0x07d59395aa5cc38dul, 0x1382394d72b6bc52ul},
    u128{0x0645e9af0a6d0af8ul, 0x7639cb644a5dfb9cul}, u128{0x04b54824b3867d73ul, 0x2fbbaba04a69e1aeul},
    u128{0x0323ecbe21bb027cul, 0xdda85e552cadf146ul}, u128{0x0192155f7a3667dful, 0x938a73db97fb419eul},
    u128{0x0000000000000000ul, 0x0000000000000000ul}, u128{0x0192155f7a3667dful, 0x938a73db97fb419eul},
    u128{0x0323ecbe21bb027cul, 0xdda85e552cadf146ul}, u128{0x04b54824b3867d73ul, 0x2fbbaba04a69e1aeul},
    u128{0x0645e9af0a6d0af8ul, 0x7639cb644a5dfb9cul}, u128{0x07d59395aa5cc38dul, 0x1382394d72b6bc52ul},
    u128{0x0964083747309d11ul, 0x3000a89a11e07c20ul}, u128{0x0af10a22459fe32aul, 0x63feef3bb58b1f11ul},
    u128{0x0c7c5c1e34d3055bul, 0x25cc8c00e4fccd85ul}, u128{0x0e05c1353f27b17eul, 0x50ebc61ade6ca83dul},
    u128{0x0f8cfcbd90af8d57ul, 0xa4221dc4ba772599ul}, u128{0x1111d262b1f67760ul, 0x93082adeaa668861ul},
    u128{0x1294062ed59f05a8ul, 0xb5c974ee7b4d7eeaul}, u128{0x14135c9417660143ul, 0x25f12be894607981ul},
    u128{0x158f9a75ab1fdcfeul, 0x1023f2a7309dff08ul}, u128{0x17088530fa459eaeul, 0xd3987de6ce8dbc77ul},
    u128{0x187de2a6aea962d1ul, 0xa6245854b3dfbb87ul}, u128{0x19ef7943a8ed8a2dul, 0xb5025217b755ac5dul},
    u128{0x1b5d1009e15cc02bul, 0x66c5972e8305c606ul}, u128{0x1cc66e9931c45e16ul, 0x850e59c37f8f5a3aul},
    u128{0x1e2b5d3806f63b1eul, 0x0d891d3c684161e4ul}, u128{0x1f8ba4dbf89ab9fbul, 0x44f80f922252171aul},
    u128{0x20e70f3245ffdb2dul, 0x2ff5e5c5fca202b0ul}, u128{0x223d66a836964508ul, 0x6e24b2a0d8763213ul},
    u128{0x238e76735cd190d9ul, 0x2ee933fb2ffd521aul}, u128{0x24da0a99ba25bd51ul, 0x2c5e0864479c705cul},
    u128{0x261feff9c2e069c2ul, 0x0673b2116b21e972ul}, u128{0x275ff45240a17278ul, 0xf8978e55258e2b9aul},
    u128{0x2899e64a123bac30ul, 0x0ed459fb8d6688d3ul}, u128{0x29cd9577c7cbd227ul, 0x8527db9d664d1a29ul},
    u128{0x2afad26919d93f45ul, 0x46fb36a022706a53ul}, u128{0x2c216eaa3a59bdb6ul, 0xb932b40357252f34ul},
    u128{0x2d413cccfe779921ul, 0x165f626cdd52afa8ul}, u128{0x2e5a106fdfff2c86ul, 0xa77878ec8ae2fd37ul},
    u128{0x2f6bbe44d55f5dbcul, 0x2b214c83d4a35b57ul}, u128{0x30761c17ff2edba4ul, 0x2f7c1c572e2c82f6ul},
    u128{0x317900d62a2e8169ul, 0xd0f689766499cc9bul}, u128{0x3274449324c7f69eul, 0xa0cd4906f85a4c89ul},
    u128{0x3367c08fe70e8167ul, 0x88ebcc76dc5e692aul}, u128{0x34534f408c4f03bbul, 0x5d13fa883a2afbe4ul},
    u128{0x3536cc521d434606ul, 0x7d8c3a2db6b20f9aul}, u128{0x361214b02a03ff36ul, 0xc92e7f80198d5d29ul},
    u128{0x36e5068a32dc7b21ul, 0xcb066d8c94f690fful}, u128{0x37af8158df2a533eul, 0xd2c66a9c7fb0eb9bul},
    u128{0x387165e3017b61a4ul, 0x7d3a2a0dcbe31604ul}, u128{0x392a96426823e9edul, 0x0489e16b99fd5457ul},
    u128{0x39daf5e8798ee5e1ul, 0x84944a54a7522a4cul}, u128{0x3a8269a29b927358ul, 0x856b516d286d7a09ul},
    u128{0x3b20d79e651a8c51ul, 0x5f98408c6b075860ul}, u128{0x3bb6276d998478c1ul, 0xe1be3083ed992c07ul},
    u128{0x3c424209ed0dc97ful, 0x59c49f6cd6ca1cc5ul}, u128{0x3cc511d891c223ddul, 0x29521af7115755a9ul},
    u128{0x3d3e82ad8c5bb4bbul, 0x058f171fc0edc631ul}, u128{0x3dae81ced092c67aul, 0x0b1e47d67307ff09ul},
    u128{0x3e14fdf72461ae54ul, 0xb1eb71ad2622246ful}, u128{0x3e71e758c9cb118aul, 0x11412b823466ca60ul},
    u128{0x3ec52f9feeb96055ul, 0x885ca8d87f4a9c8cul}, u128{0x3f0ec9f4e297526aul, 0xc959de3ff2d705daul},
    u128{0x3f4eaafe114a2d42ul, 0xfab9af6547076aeful}, u128{0x3f84c8e1c33fa68ful, 0x64334765676d9d3cul},
    u128{0x3fb11b47a24a4b3cul, 0x104e43bf71c9ba7cul}, u128{0x3fd39b5a0310742aul, 0x43d9a18cfc6ae162ul},
    u128{0x3fec43c6f2dafbc7ul, 0x5087a3b6abd6514ful}, u128{0x3ffb10c1099a1976ul, 0x5595d548d9a585cdul},
    u128{0x4000000000000000ul, 0x0000000000000000ul}, u128{0x3ffb10c1099a1976ul, 0x5595d548d9a585cdul},
    u128{0x3fec43c6f2dafbc7ul, 0x5087a3b6abd6514ful}, u128{0x3fd39b5a0310742aul, 0x43d9a18cfc6ae162ul},
    u128{0x3fb11b47a24a4b3cul, 0x104e43bf71c9ba7cul}, u128{0x3f84c8e1c33fa68ful, 0x64334765676d9d3cul},
    u128{0x3f4eaafe114a2d42ul, 0xfab9af6547076aeful}, u128{0x3f0ec9f4e297526aul, 0xc959de3ff2d705daul},
    u128{0x3ec52f9feeb96055ul, 0x885ca8d87f4a9c8cul}, u128{0x3e71e758c9cb118aul, 0x11412b823466ca60ul},
    u128{0x3e14fdf72461ae54ul, 0xb1eb71ad2622246ful}, u128{0x3dae81ced092c67aul, 0x0b1e47d67307ff09ul},
    u128{0x3d3e82ad8c5bb4bbul, 0x058f171fc0edc631ul}, u128{0x3cc511d891c223ddul, 0x29521af7115755a9ul},
    u128{0x3c424209ed0dc97ful, 0x59c49f6cd6ca1cc5ul}, u128{0x3bb6276d998478c1ul, 0xe1be3083ed992c07ul},
    u128{0x3b20d79e651a8c51ul, 0x5f98408c6b075860ul}, u128{0x3a8269a29b927358ul, 0x856b516d286d7a09ul},
    u128{0x39daf5e8798ee5e1ul, 0x84944a54a7522a4cul}, u128{0x392a96426823e9edul, 0x0489e16b99fd5457ul},
    u128{0x387165e3017b61a4ul, 0x7d3a2a0dcbe31604ul}, u128{0x37af8158df2a533eul, 0xd2c66a9c7fb0eb9bul},
    u128{0x36e5068a32dc7b21ul, 0xcb066d8c94f690fful}, u128{0x361214b02a03ff36ul, 0xc92e7f80198d5d29ul},
    u128{0x3536cc521d434606ul, 0x7d8c3a2db6b20f9aul}, u128{0x34534f408c4f03bbul, 0x5d13fa883a2afbe4ul},
    u128{0x3367c08fe70e8167ul, 0x88ebcc76dc5e692aul}, u128{0x3274449324c7f69eul, 0xa0cd4906f85a4c89ul},
    u128{0x317900d62a2e8169ul, 0xd0f689766499cc9bul}, u128{0x30761c17ff2edba4ul, 0x2f7c1c572e2c82f6ul},
    u128{0x2f6bbe44d55f5dbcul, 0x2b214c83d4a35b57ul}, u128{0x2e5a106fdfff2c86ul, 0xa77878ec8ae2fd37ul},
    u128{0x2d413cccfe779921ul, 0x165f626cdd52afa8ul}, u128{0x2c216eaa3a59bdb6ul, 0xb932b40357252f34ul},
    u128{0x2afad26919d93f45ul, 0x46fb36a022706a53ul}, u128{0x29cd9577c7cbd227ul, 0x8527db9d664d1a29ul},
    u128{0x2899e64a123bac30ul, 0x0ed459fb8d6688d3ul}, u128{0x275ff45240a17278ul, 0xf8978e55258e2b9aul},
    u128{0x261feff9c2e069c2ul, 0x0673b2116b21e972ul}, u128{0x24da0a99ba25bd51ul, 0x2c5e0864479c705cul},
    u128{0x238e76735cd190d9ul, 0x2ee933fb2ffd521aul}, u128{0x223d66a836964508ul, 0x6e24b2a0d8763213ul},
    u128{0x20e70f3245ffdb2dul, 0x2ff5e5c5fca202b0ul}, u128{0x1f8ba4dbf89ab9fbul, 0x44f80f922252171aul},
    u128{0x1e2b5d3806f63b1eul, 0x0d891d3c684161e4ul}, u128{0x1cc66e9931c45e16ul, 0x850e59c37f8f5a3aul},
    u128{0x1b5d1009e15cc02bul, 0x66c5972e8305c606ul}, u128{0x19ef7943a8ed8a2dul, 0xb5025217b755ac5dul},
    u128{0x187de2a6aea962d1ul, 0xa6245854b3dfbb87ul}, u128{0x17088530fa459eaeul, 0xd3987de6ce8dbc77ul},
    u128{0x158f9a75ab1fdcfeul, 0x1023f2a7309dff08ul}, u128{0x14135c9417660143ul, 0x25f12be894607981ul},
    u128{0x1294062ed59f05a8ul, 0xb5c974ee7b4d7eeaul}, u128{0x1111d262b1f67760ul, 0x93082adeaa668861ul},
    u128{0x0f8cfcbd90af8d57ul, 0xa4221dc4ba772599ul}, u128{0x0e05c1353f27b17eul, 0x50ebc61ade6ca83dul},
    u128{0x0c7c5c1e34d3055bul, 0x25cc8c00e4fccd85ul}, u128{0x0af10a22459fe32aul, 0x63feef3bb58b1f11ul},
    u128{0x0964083747309d11ul, 0x3000a89a11e07c20ul}, u128{0x07d59395aa5cc38dul, 0x1382394d72b6bc52ul},
    u128{0x0645e9af0a6d0af8ul, 0x7639cb644a5dfb9cul}, u128{0x04b54824b3867d73ul, 0x2fbbaba04a69e1aeul},
    u128{0x0323ecbe21bb027cul, 0xdda85e552cadf146ul}, u128{0x0192155f7a3667dful, 0x938a73db97fb419eul}
};

constant u128 FX_ONE = u128{0x4000000000000000ul, 0ul};

inline ulong shr_pair(ulong hi, ulong lo, uint n) {
    return n == 0 ? lo : (lo >> n) | (hi << (64 - n));
}

inline u128 u128_add(u128 a, u128 b) {
    ulong lo = a.lo + b.lo;
    return {a.hi + b.hi + (lo < a.lo ? 1ul : 0ul), lo};
}

inline u128 u128_sub(u128 a, u128 b) {
    return {a.hi - b.hi - (a.lo < b.lo ? 1ul : 0ul), a.lo - b.lo};
}

inline bool u128_lt(u128 a, u128 b) {
    return a.hi < b.hi || (a.hi == b.hi && a.lo < b.lo);
}

inline u128 u128_shr(u128 a, uint n) {
    if (n >= 64) return {0ul, n == 64 ? a.hi : a.hi >> (n - 64)};
    return {n == 0 ? a.hi : a.hi >> n, shr_pair(a.hi, a.lo, n)};
}

inline u128 u128_shl(u128 a, uint n) {
    if (n >= 64) return {n == 64 ? a.lo : a.lo << (n - 64), 0ul};
    return {n == 0 ? a.hi : (a.hi << n) | (a.lo >> (64 - n)), a.lo << n};
}

inline u128 mulq(u128 a, u128 b) {
    ulong ll_hi = mulhi(a.lo, b.lo);
    ulong lh_lo = a.lo * b.hi, lh_hi = mulhi(a.lo, b.hi);
    ulong hl_lo = a.hi * b.lo, hl_hi = mulhi(a.hi, b.lo);
    ulong hh_lo = a.hi * b.hi, hh_hi = mulhi(a.hi, b.hi);
    ulong w1 = ll_hi + lh_lo;
    ulong c1 = w1 < ll_hi ? 1ul : 0ul;
    ulong w1b = w1 + hl_lo;
    c1 += w1b < w1 ? 1ul : 0ul;
    ulong w2 = lh_hi + hl_hi;
    ulong c2 = w2 < lh_hi ? 1ul : 0ul;
    ulong w2b = w2 + hh_lo;
    c2 += w2b < w2 ? 1ul : 0ul;
    ulong w2c = w2b + c1;
    c2 += w2c < w2b ? 1ul : 0ul;
    ulong w3 = hh_hi + c2;
    return {shr_pair(w3, w2c, 62), shr_pair(w2c, w1b, 62)};
}

inline fx fx_add(fx a, fx b) {
    if (a.neg == b.neg) return {u128_add(a.m, b.m), a.neg};
    if (u128_lt(a.m, b.m)) return {u128_sub(b.m, a.m), b.neg};
    return {u128_sub(a.m, b.m), a.neg};
}

inline fx fx_mul(fx a, fx b) {
    return {mulq(a.m, b.m), a.neg != b.neg};
}

inline u128 one_minus_mul(u128 a, u128 b) {
    return u128_sub(FX_ONE, mulq(a, b));
}

inline ulong bits64(thread const ulong* w, int pos) {
    int i = pos >> 6, o = pos & 63;
    ulong lo = i < 5 ? w[i] : 0ul;
    ulong hi = i + 1 < 5 ? w[i + 1] : 0ul;
    return o == 0 ? lo : (lo >> o) | (hi << (64 - o));
}

inline cr_result fx_round(fx r) {
    int lz = r.m.hi != 0 ? int(clz(r.m.hi)) : 64 + int(clz(r.m.lo));
    int b = 127 - lz;
    uint sh = uint(b - 23);
    u128 top = u128_shr(r.m, sh);
    u128 rem = u128_sub(r.m, u128_shl(top, sh));
    u128 mid = u128_shl(u128{0ul, 1ul}, sh - 1);
    u128 dist = u128_lt(rem, mid) ? u128_sub(mid, rem) : u128_sub(rem, mid);
    bool hard = u128_lt(dist, u128{0ul, 1ul << 12});
    uint up = u128_lt(mid, rem) ? 1u : 0u;
    uint bits = (uint(b + 1) << 23) + (uint(top.lo) - (1u << 23)) + up;
    return {as_type<float>(bits | (r.neg ? 0x80000000u : 0u)), hard};
}

inline cr_result trig_fixed(float x, bool cosine) {
    uint u = as_type<uint>(x);
    uint e = (u >> 23) & 0xff;
    ulong m = (u & 0x7fffffu) | (1u << 23);
    ulong w[5];
    w[0] = m * IPI[0];
    ulong hi0 = mulhi(m, IPI[0]);
    w[1] = m * IPI[1] + hi0;
    ulong hi1 = mulhi(m, IPI[1]) + (w[1] < hi0 ? 1ul : 0ul);
    w[2] = m * IPI[2] + hi1;
    ulong hi2 = mulhi(m, IPI[2]) + (w[2] < hi1 ? 1ul : 0ul);
    w[3] = m * IPI[3] + hi2;
    w[4] = mulhi(m, IPI[3]) + (w[3] < hi2 ? 1ul : 0ul);
    int ipos = 256 - (int(e) - 144);
    uint k = uint(bits64(w, ipos)) & 255u;
    ulong fhi = bits64(w, ipos - 64), flo = bits64(w, ipos - 128);
    bool neg = (fhi >> 63) != 0;
    if (neg) {
        k = (k + 1) & 255u;
        flo = ~flo + 1;
        fhi = ~fhi + (flo == 0 ? 1ul : 0ul);
    }
    fx t = {mulq(u128{fhi >> 2, shr_pair(fhi, flo, 2)}, FX_PI_128), neg};
    u128 uu = mulq(t.m, t.m);
    u128 q = one_minus_mul(uu, FX_SIN_R[4]);
    for (int i = 3; i >= 0; i--) q = one_minus_mul(mulq(uu, FX_SIN_R[i]), q);
    fx sin_t = {mulq(t.m, q), t.neg};
    u128 c = one_minus_mul(uu, FX_COS_R[5]);
    for (int i = 4; i >= 1; i--) c = one_minus_mul(mulq(uu, FX_COS_R[i]), c);
    fx cos_m = {mulq(mulq(uu, FX_COS_R[0]), c), false};
    uint kc = (k + 64) & 255u;
    fx s0 = {FX_T256[k], k > 128};
    fx c0 = {FX_T256[kc], kc > 128};
    fx a0 = cosine ? c0 : s0;
    fx b0 = cosine ? fx{s0.m, !s0.neg} : c0;
    fx r = fx_add(fx_add(a0, fx_mul(b0, sin_t)), fx_mul(fx{a0.m, !a0.neg}, cos_m));
    if (!cosine) r.neg = r.neg != ((u >> 31) != 0);
    return fx_round(r);
}

inline cr_result sinf_fixed(float x) {
    return trig_fixed(x, false);
}

inline cr_result cosf_fixed(float x) {
    return trig_fixed(x, true);
}
