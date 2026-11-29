#ifndef SINF_DF_ERR
#define SINF_DF_ERR 0x1p-44f
#endif
#ifndef SINF_T256_ERR
#define SINF_T256_ERR 0x1p-38f
#endif

constant float C16PI[4] = {as_type<float>(0x40a2f983u), as_type<float>(0x345c9c88u), as_type<float>(0x27294fe1u), as_type<float>(0x1a6afa3fu)};
constant float2 A[4] = {float2(as_type<float>(0x3e490fdbu), as_type<float>(0xb1bbbd2fu)), float2(as_type<float>(0xbaa55de7u), as_type<float>(0xadc4ad47u)), float2(as_type<float>(0x362335e3u), as_type<float>(0xa935ce7du)), float2(as_type<float>(0xb1195ee3u), as_type<float>(0xa303a7fbu))};
constant float2 B[4] = {float2(as_type<float>(0x3c9de9e6u), as_type<float>(0x301be45eu)), float2(as_type<float>(0xb881e0f8u), as_type<float>(0xac01b083u)), float2(as_type<float>(0x33aae9e3u), as_type<float>(0x277c9ac2u)), float2(as_type<float>(0xae70ea00u), as_type<float>(0x21d7e4bfu))};
constant float2 TB[32] = {float2(as_type<float>(0x00000000u), as_type<float>(0x00000000u)), float2(as_type<float>(0x3e47c5c2u), as_type<float>(0xb0e5967du)), float2(as_type<float>(0x3ec3ef15u), as_type<float>(0x31d5d52cu)), float2(as_type<float>(0x3f0e39dau), as_type<float>(0xb24a32e7u)), float2(as_type<float>(0x3f3504f3u), as_type<float>(0x324fe77au)), float2(as_type<float>(0x3f54db31u), as_type<float>(0x3290ea1au)), float2(as_type<float>(0x3f6c835eu), as_type<float>(0x32f328d4u)), float2(as_type<float>(0x3f7b14beu), as_type<float>(0x32ff75cbu)), float2(as_type<float>(0x3f800000u), as_type<float>(0x80000000u)), float2(as_type<float>(0x3f7b14beu), as_type<float>(0x32ff75cbu)), float2(as_type<float>(0x3f6c835eu), as_type<float>(0x32f328d4u)), float2(as_type<float>(0x3f54db31u), as_type<float>(0x3290ea1au)), float2(as_type<float>(0x3f3504f3u), as_type<float>(0x324fe77au)), float2(as_type<float>(0x3f0e39dau), as_type<float>(0xb24a32e7u)), float2(as_type<float>(0x3ec3ef15u), as_type<float>(0x31d5d52cu)), float2(as_type<float>(0x3e47c5c2u), as_type<float>(0xb0e5967du)), float2(as_type<float>(0x00000000u), as_type<float>(0x80000000u)), float2(as_type<float>(0xbe47c5c2u), as_type<float>(0x30e5967du)), float2(as_type<float>(0xbec3ef15u), as_type<float>(0xb1d5d52cu)), float2(as_type<float>(0xbf0e39dau), as_type<float>(0x324a32e7u)), float2(as_type<float>(0xbf3504f3u), as_type<float>(0xb24fe77au)), float2(as_type<float>(0xbf54db31u), as_type<float>(0xb290ea1au)), float2(as_type<float>(0xbf6c835eu), as_type<float>(0xb2f328d4u)), float2(as_type<float>(0xbf7b14beu), as_type<float>(0xb2ff75cbu)), float2(as_type<float>(0xbf800000u), as_type<float>(0x80000000u)), float2(as_type<float>(0xbf7b14beu), as_type<float>(0xb2ff75cbu)), float2(as_type<float>(0xbf6c835eu), as_type<float>(0xb2f328d4u)), float2(as_type<float>(0xbf54db31u), as_type<float>(0xb290ea1au)), float2(as_type<float>(0xbf3504f3u), as_type<float>(0xb24fe77au)), float2(as_type<float>(0xbf0e39dau), as_type<float>(0x324a32e7u)), float2(as_type<float>(0xbec3ef15u), as_type<float>(0xb1d5d52cu)), float2(as_type<float>(0xbe47c5c2u), as_type<float>(0x30e5967du))};
constant float C128PI[4] = {as_type<float>(0x4222f983u), as_type<float>(0x35dc9c88u), as_type<float>(0x28a94fe1u), as_type<float>(0x1beafa3fu)};
constant float2 SA[3] = {float2(as_type<float>(0x3cc90fdbu), as_type<float>(0xb03bbd2eu)), float2(as_type<float>(0xb6255de7u), as_type<float>(0xa944b7cau)), float2(as_type<float>(0x2ea335e3u), as_type<float>(0x21eeb55cu))};
constant float2 SB[3] = {float2(as_type<float>(0x399de9e6u), as_type<float>(0x2d1be45eu)), float2(as_type<float>(0xb281e0f8u), as_type<float>(0xa601b5acu)), float2(as_type<float>(0x2aaae9e4u), as_type<float>(0x9ce1a003u))};
constant float2 T256[256] = {
    float2(as_type<float>(0x00000000u), as_type<float>(0x00000000u)), float2(as_type<float>(0x3cc90ab0u), as_type<float>(0xb005c998u)), float2(as_type<float>(0x3d48fb30u), as_type<float>(0xb0ef227fu)), float2(as_type<float>(0x3d96a905u), as_type<float>(0xb1531e61u)),
    float2(as_type<float>(0x3dc8bd36u), as_type<float>(0xb07592f5u)), float2(as_type<float>(0x3dfab273u), as_type<float>(0xb11568cfu)), float2(as_type<float>(0x3e164083u), as_type<float>(0x31e8e614u)), float2(as_type<float>(0x3e2f10a2u), as_type<float>(0x311167f9u)),
    float2(as_type<float>(0x3e47c5c2u), as_type<float>(0xb0e5967du)), float2(as_type<float>(0x3e605c13u), as_type<float>(0x31a7e4f6u)), float2(as_type<float>(0x3e78cfccu), as_type<float>(0xb11bd41du)), float2(as_type<float>(0x3e888e93u), as_type<float>(0x312c7d9eu)),
    float2(as_type<float>(0x3e94a031u), as_type<float>(0x326d59f0u)), float2(as_type<float>(0x3ea09ae5u), as_type<float>(0xb23e89a0u)), float2(as_type<float>(0x3eac7cd4u), as_type<float>(0xb2254e02u)), float2(as_type<float>(0x3eb8442au), as_type<float>(0xb2705ba6u)),
    float2(as_type<float>(0x3ec3ef15u), as_type<float>(0x31d5d52cu)), float2(as_type<float>(0x3ecf7bcau), as_type<float>(0x316a3b63u)), float2(as_type<float>(0x3edae880u), as_type<float>(0x321e15ccu)), float2(as_type<float>(0x3ee63375u), as_type<float>(0xb1d9c774u)),
    float2(as_type<float>(0x3ef15aeau), as_type<float>(0xb1ff2139u)), float2(as_type<float>(0x3efc5d27u), as_type<float>(0xb180eca9u)), float2(as_type<float>(0x3f039c3du), as_type<float>(0xb25ba002u)), float2(as_type<float>(0x3f08f59bu), as_type<float>(0xb2be4b4eu)),
    float2(as_type<float>(0x3f0e39dau), as_type<float>(0xb24a32e7u)), float2(as_type<float>(0x3f13682au), as_type<float>(0x32cdd12eu)), float2(as_type<float>(0x3f187fc0u), as_type<float>(0xb1c7a3f3u)), float2(as_type<float>(0x3f1d7fd1u), as_type<float>(0x3292050cu)),
    float2(as_type<float>(0x3f226799u), as_type<float>(0x322123bbu)), float2(as_type<float>(0x3f273656u), as_type<float>(0xb2038343u)), float2(as_type<float>(0x3f2beb4au), as_type<float>(0xb2b73136u)), float2(as_type<float>(0x3f3085bbu), as_type<float>(0xb2ae2d32u)),
    float2(as_type<float>(0x3f3504f3u), as_type<float>(0x324fe77au)), float2(as_type<float>(0x3f396842u), as_type<float>(0xb2810007u)), float2(as_type<float>(0x3f3daef9u), as_type<float>(0x319aabecu)), float2(as_type<float>(0x3f41d870u), as_type<float>(0x32bff977u)),
    float2(as_type<float>(0x3f45e403u), as_type<float>(0x32b15174u)), float2(as_type<float>(0x3f49d112u), as_type<float>(0x32992640u)), float2(as_type<float>(0x3f4d9f02u), as_type<float>(0x327e70e8u)), float2(as_type<float>(0x3f514d3du), as_type<float>(0x300c4f04u)),
    float2(as_type<float>(0x3f54db31u), as_type<float>(0x3290ea1au)), float2(as_type<float>(0x3f584853u), as_type<float>(0xb27d5fc0u)), float2(as_type<float>(0x3f5b941au), as_type<float>(0x32232dc8u)), float2(as_type<float>(0x3f5ebe05u), as_type<float>(0x32c6f953u)),
    float2(as_type<float>(0x3f61c598u), as_type<float>(0xb2e7f425u)), float2(as_type<float>(0x3f64aa59u), as_type<float>(0x311a08fau)), float2(as_type<float>(0x3f676bd8u), as_type<float>(0xb2bc3389u)), float2(as_type<float>(0x3f6a09a7u), as_type<float>(0xb2eb236cu)),
    float2(as_type<float>(0x3f6c835eu), as_type<float>(0x32f328d4u)), float2(as_type<float>(0x3f6ed89eu), as_type<float>(0xb29333dcu)), float2(as_type<float>(0x3f710908u), as_type<float>(0x321ed0ddu)), float2(as_type<float>(0x3f731447u), as_type<float>(0x32c48e11u)),
    float2(as_type<float>(0x3f74fa0bu), as_type<float>(0xb2939d22u)), float2(as_type<float>(0x3f76ba07u), as_type<float>(0x326d092cu)), float2(as_type<float>(0x3f7853f8u), as_type<float>(0xb20db9e5u)), float2(as_type<float>(0x3f79c79du), as_type<float>(0x32c64e59u)),
    float2(as_type<float>(0x3f7b14beu), as_type<float>(0x32ff75cbu)), float2(as_type<float>(0x3f7c3b28u), as_type<float>(0xb231d68bu)), float2(as_type<float>(0x3f7d3aacu), as_type<float>(0xb0f75ae9u)), float2(as_type<float>(0x3f7e1324u), as_type<float>(0xb2f1e603u)),
    float2(as_type<float>(0x3f7ec46du), as_type<float>(0x31f44949u)), float2(as_type<float>(0x3f7f4e6du), as_type<float>(0x32d01884u)), float2(as_type<float>(0x3f7fb10fu), as_type<float>(0x31de5b5fu)), float2(as_type<float>(0x3f7fec43u), as_type<float>(0x3084cd0du)),
    float2(as_type<float>(0x3f800000u), as_type<float>(0x80000000u)), float2(as_type<float>(0x3f7fec43u), as_type<float>(0x3084cd0du)), float2(as_type<float>(0x3f7fb10fu), as_type<float>(0x31de5b5fu)), float2(as_type<float>(0x3f7f4e6du), as_type<float>(0x32d01884u)),
    float2(as_type<float>(0x3f7ec46du), as_type<float>(0x31f44949u)), float2(as_type<float>(0x3f7e1324u), as_type<float>(0xb2f1e603u)), float2(as_type<float>(0x3f7d3aacu), as_type<float>(0xb0f75ae9u)), float2(as_type<float>(0x3f7c3b28u), as_type<float>(0xb231d68bu)),
    float2(as_type<float>(0x3f7b14beu), as_type<float>(0x32ff75cbu)), float2(as_type<float>(0x3f79c79du), as_type<float>(0x32c64e59u)), float2(as_type<float>(0x3f7853f8u), as_type<float>(0xb20db9e5u)), float2(as_type<float>(0x3f76ba07u), as_type<float>(0x326d092cu)),
    float2(as_type<float>(0x3f74fa0bu), as_type<float>(0xb2939d22u)), float2(as_type<float>(0x3f731447u), as_type<float>(0x32c48e11u)), float2(as_type<float>(0x3f710908u), as_type<float>(0x321ed0ddu)), float2(as_type<float>(0x3f6ed89eu), as_type<float>(0xb29333dcu)),
    float2(as_type<float>(0x3f6c835eu), as_type<float>(0x32f328d4u)), float2(as_type<float>(0x3f6a09a7u), as_type<float>(0xb2eb236cu)), float2(as_type<float>(0x3f676bd8u), as_type<float>(0xb2bc3389u)), float2(as_type<float>(0x3f64aa59u), as_type<float>(0x311a08fau)),
    float2(as_type<float>(0x3f61c598u), as_type<float>(0xb2e7f425u)), float2(as_type<float>(0x3f5ebe05u), as_type<float>(0x32c6f953u)), float2(as_type<float>(0x3f5b941au), as_type<float>(0x32232dc8u)), float2(as_type<float>(0x3f584853u), as_type<float>(0xb27d5fc0u)),
    float2(as_type<float>(0x3f54db31u), as_type<float>(0x3290ea1au)), float2(as_type<float>(0x3f514d3du), as_type<float>(0x300c4f04u)), float2(as_type<float>(0x3f4d9f02u), as_type<float>(0x327e70e8u)), float2(as_type<float>(0x3f49d112u), as_type<float>(0x32992640u)),
    float2(as_type<float>(0x3f45e403u), as_type<float>(0x32b15174u)), float2(as_type<float>(0x3f41d870u), as_type<float>(0x32bff977u)), float2(as_type<float>(0x3f3daef9u), as_type<float>(0x319aabecu)), float2(as_type<float>(0x3f396842u), as_type<float>(0xb2810007u)),
    float2(as_type<float>(0x3f3504f3u), as_type<float>(0x324fe77au)), float2(as_type<float>(0x3f3085bbu), as_type<float>(0xb2ae2d32u)), float2(as_type<float>(0x3f2beb4au), as_type<float>(0xb2b73136u)), float2(as_type<float>(0x3f273656u), as_type<float>(0xb2038343u)),
    float2(as_type<float>(0x3f226799u), as_type<float>(0x322123bbu)), float2(as_type<float>(0x3f1d7fd1u), as_type<float>(0x3292050cu)), float2(as_type<float>(0x3f187fc0u), as_type<float>(0xb1c7a3f3u)), float2(as_type<float>(0x3f13682au), as_type<float>(0x32cdd12eu)),
    float2(as_type<float>(0x3f0e39dau), as_type<float>(0xb24a32e7u)), float2(as_type<float>(0x3f08f59bu), as_type<float>(0xb2be4b4eu)), float2(as_type<float>(0x3f039c3du), as_type<float>(0xb25ba002u)), float2(as_type<float>(0x3efc5d27u), as_type<float>(0xb180eca9u)),
    float2(as_type<float>(0x3ef15aeau), as_type<float>(0xb1ff2139u)), float2(as_type<float>(0x3ee63375u), as_type<float>(0xb1d9c774u)), float2(as_type<float>(0x3edae880u), as_type<float>(0x321e15ccu)), float2(as_type<float>(0x3ecf7bcau), as_type<float>(0x316a3b63u)),
    float2(as_type<float>(0x3ec3ef15u), as_type<float>(0x31d5d52cu)), float2(as_type<float>(0x3eb8442au), as_type<float>(0xb2705ba6u)), float2(as_type<float>(0x3eac7cd4u), as_type<float>(0xb2254e02u)), float2(as_type<float>(0x3ea09ae5u), as_type<float>(0xb23e89a0u)),
    float2(as_type<float>(0x3e94a031u), as_type<float>(0x326d59f0u)), float2(as_type<float>(0x3e888e93u), as_type<float>(0x312c7d9eu)), float2(as_type<float>(0x3e78cfccu), as_type<float>(0xb11bd41du)), float2(as_type<float>(0x3e605c13u), as_type<float>(0x31a7e4f6u)),
    float2(as_type<float>(0x3e47c5c2u), as_type<float>(0xb0e5967du)), float2(as_type<float>(0x3e2f10a2u), as_type<float>(0x311167f9u)), float2(as_type<float>(0x3e164083u), as_type<float>(0x31e8e614u)), float2(as_type<float>(0x3dfab273u), as_type<float>(0xb11568cfu)),
    float2(as_type<float>(0x3dc8bd36u), as_type<float>(0xb07592f5u)), float2(as_type<float>(0x3d96a905u), as_type<float>(0xb1531e61u)), float2(as_type<float>(0x3d48fb30u), as_type<float>(0xb0ef227fu)), float2(as_type<float>(0x3cc90ab0u), as_type<float>(0xb005c998u)),
    float2(as_type<float>(0x00000000u), as_type<float>(0x00000000u)), float2(as_type<float>(0xbcc90ab0u), as_type<float>(0x3005c998u)), float2(as_type<float>(0xbd48fb30u), as_type<float>(0x30ef227fu)), float2(as_type<float>(0xbd96a905u), as_type<float>(0x31531e61u)),
    float2(as_type<float>(0xbdc8bd36u), as_type<float>(0x307592f5u)), float2(as_type<float>(0xbdfab273u), as_type<float>(0x311568cfu)), float2(as_type<float>(0xbe164083u), as_type<float>(0xb1e8e614u)), float2(as_type<float>(0xbe2f10a2u), as_type<float>(0xb11167f9u)),
    float2(as_type<float>(0xbe47c5c2u), as_type<float>(0x30e5967du)), float2(as_type<float>(0xbe605c13u), as_type<float>(0xb1a7e4f6u)), float2(as_type<float>(0xbe78cfccu), as_type<float>(0x311bd41du)), float2(as_type<float>(0xbe888e93u), as_type<float>(0xb12c7d9eu)),
    float2(as_type<float>(0xbe94a031u), as_type<float>(0xb26d59f0u)), float2(as_type<float>(0xbea09ae5u), as_type<float>(0x323e89a0u)), float2(as_type<float>(0xbeac7cd4u), as_type<float>(0x32254e02u)), float2(as_type<float>(0xbeb8442au), as_type<float>(0x32705ba6u)),
    float2(as_type<float>(0xbec3ef15u), as_type<float>(0xb1d5d52cu)), float2(as_type<float>(0xbecf7bcau), as_type<float>(0xb16a3b63u)), float2(as_type<float>(0xbedae880u), as_type<float>(0xb21e15ccu)), float2(as_type<float>(0xbee63375u), as_type<float>(0x31d9c774u)),
    float2(as_type<float>(0xbef15aeau), as_type<float>(0x31ff2139u)), float2(as_type<float>(0xbefc5d27u), as_type<float>(0x3180eca9u)), float2(as_type<float>(0xbf039c3du), as_type<float>(0x325ba002u)), float2(as_type<float>(0xbf08f59bu), as_type<float>(0x32be4b4eu)),
    float2(as_type<float>(0xbf0e39dau), as_type<float>(0x324a32e7u)), float2(as_type<float>(0xbf13682au), as_type<float>(0xb2cdd12eu)), float2(as_type<float>(0xbf187fc0u), as_type<float>(0x31c7a3f3u)), float2(as_type<float>(0xbf1d7fd1u), as_type<float>(0xb292050cu)),
    float2(as_type<float>(0xbf226799u), as_type<float>(0xb22123bbu)), float2(as_type<float>(0xbf273656u), as_type<float>(0x32038343u)), float2(as_type<float>(0xbf2beb4au), as_type<float>(0x32b73136u)), float2(as_type<float>(0xbf3085bbu), as_type<float>(0x32ae2d32u)),
    float2(as_type<float>(0xbf3504f3u), as_type<float>(0xb24fe77au)), float2(as_type<float>(0xbf396842u), as_type<float>(0x32810007u)), float2(as_type<float>(0xbf3daef9u), as_type<float>(0xb19aabecu)), float2(as_type<float>(0xbf41d870u), as_type<float>(0xb2bff977u)),
    float2(as_type<float>(0xbf45e403u), as_type<float>(0xb2b15174u)), float2(as_type<float>(0xbf49d112u), as_type<float>(0xb2992640u)), float2(as_type<float>(0xbf4d9f02u), as_type<float>(0xb27e70e8u)), float2(as_type<float>(0xbf514d3du), as_type<float>(0xb00c4f04u)),
    float2(as_type<float>(0xbf54db31u), as_type<float>(0xb290ea1au)), float2(as_type<float>(0xbf584853u), as_type<float>(0x327d5fc0u)), float2(as_type<float>(0xbf5b941au), as_type<float>(0xb2232dc8u)), float2(as_type<float>(0xbf5ebe05u), as_type<float>(0xb2c6f953u)),
    float2(as_type<float>(0xbf61c598u), as_type<float>(0x32e7f425u)), float2(as_type<float>(0xbf64aa59u), as_type<float>(0xb11a08fau)), float2(as_type<float>(0xbf676bd8u), as_type<float>(0x32bc3389u)), float2(as_type<float>(0xbf6a09a7u), as_type<float>(0x32eb236cu)),
    float2(as_type<float>(0xbf6c835eu), as_type<float>(0xb2f328d4u)), float2(as_type<float>(0xbf6ed89eu), as_type<float>(0x329333dcu)), float2(as_type<float>(0xbf710908u), as_type<float>(0xb21ed0ddu)), float2(as_type<float>(0xbf731447u), as_type<float>(0xb2c48e11u)),
    float2(as_type<float>(0xbf74fa0bu), as_type<float>(0x32939d22u)), float2(as_type<float>(0xbf76ba07u), as_type<float>(0xb26d092cu)), float2(as_type<float>(0xbf7853f8u), as_type<float>(0x320db9e5u)), float2(as_type<float>(0xbf79c79du), as_type<float>(0xb2c64e59u)),
    float2(as_type<float>(0xbf7b14beu), as_type<float>(0xb2ff75cbu)), float2(as_type<float>(0xbf7c3b28u), as_type<float>(0x3231d68bu)), float2(as_type<float>(0xbf7d3aacu), as_type<float>(0x30f75ae9u)), float2(as_type<float>(0xbf7e1324u), as_type<float>(0x32f1e603u)),
    float2(as_type<float>(0xbf7ec46du), as_type<float>(0xb1f44949u)), float2(as_type<float>(0xbf7f4e6du), as_type<float>(0xb2d01884u)), float2(as_type<float>(0xbf7fb10fu), as_type<float>(0xb1de5b5fu)), float2(as_type<float>(0xbf7fec43u), as_type<float>(0xb084cd0du)),
    float2(as_type<float>(0xbf800000u), as_type<float>(0x80000000u)), float2(as_type<float>(0xbf7fec43u), as_type<float>(0xb084cd0du)), float2(as_type<float>(0xbf7fb10fu), as_type<float>(0xb1de5b5fu)), float2(as_type<float>(0xbf7f4e6du), as_type<float>(0xb2d01884u)),
    float2(as_type<float>(0xbf7ec46du), as_type<float>(0xb1f44949u)), float2(as_type<float>(0xbf7e1324u), as_type<float>(0x32f1e603u)), float2(as_type<float>(0xbf7d3aacu), as_type<float>(0x30f75ae9u)), float2(as_type<float>(0xbf7c3b28u), as_type<float>(0x3231d68bu)),
    float2(as_type<float>(0xbf7b14beu), as_type<float>(0xb2ff75cbu)), float2(as_type<float>(0xbf79c79du), as_type<float>(0xb2c64e59u)), float2(as_type<float>(0xbf7853f8u), as_type<float>(0x320db9e5u)), float2(as_type<float>(0xbf76ba07u), as_type<float>(0xb26d092cu)),
    float2(as_type<float>(0xbf74fa0bu), as_type<float>(0x32939d22u)), float2(as_type<float>(0xbf731447u), as_type<float>(0xb2c48e11u)), float2(as_type<float>(0xbf710908u), as_type<float>(0xb21ed0ddu)), float2(as_type<float>(0xbf6ed89eu), as_type<float>(0x329333dcu)),
    float2(as_type<float>(0xbf6c835eu), as_type<float>(0xb2f328d4u)), float2(as_type<float>(0xbf6a09a7u), as_type<float>(0x32eb236cu)), float2(as_type<float>(0xbf676bd8u), as_type<float>(0x32bc3389u)), float2(as_type<float>(0xbf64aa59u), as_type<float>(0xb11a08fau)),
    float2(as_type<float>(0xbf61c598u), as_type<float>(0x32e7f425u)), float2(as_type<float>(0xbf5ebe05u), as_type<float>(0xb2c6f953u)), float2(as_type<float>(0xbf5b941au), as_type<float>(0xb2232dc8u)), float2(as_type<float>(0xbf584853u), as_type<float>(0x327d5fc0u)),
    float2(as_type<float>(0xbf54db31u), as_type<float>(0xb290ea1au)), float2(as_type<float>(0xbf514d3du), as_type<float>(0xb00c4f04u)), float2(as_type<float>(0xbf4d9f02u), as_type<float>(0xb27e70e8u)), float2(as_type<float>(0xbf49d112u), as_type<float>(0xb2992640u)),
    float2(as_type<float>(0xbf45e403u), as_type<float>(0xb2b15174u)), float2(as_type<float>(0xbf41d870u), as_type<float>(0xb2bff977u)), float2(as_type<float>(0xbf3daef9u), as_type<float>(0xb19aabecu)), float2(as_type<float>(0xbf396842u), as_type<float>(0x32810007u)),
    float2(as_type<float>(0xbf3504f3u), as_type<float>(0xb24fe77au)), float2(as_type<float>(0xbf3085bbu), as_type<float>(0x32ae2d32u)), float2(as_type<float>(0xbf2beb4au), as_type<float>(0x32b73136u)), float2(as_type<float>(0xbf273656u), as_type<float>(0x32038343u)),
    float2(as_type<float>(0xbf226799u), as_type<float>(0xb22123bbu)), float2(as_type<float>(0xbf1d7fd1u), as_type<float>(0xb292050cu)), float2(as_type<float>(0xbf187fc0u), as_type<float>(0x31c7a3f3u)), float2(as_type<float>(0xbf13682au), as_type<float>(0xb2cdd12eu)),
    float2(as_type<float>(0xbf0e39dau), as_type<float>(0x324a32e7u)), float2(as_type<float>(0xbf08f59bu), as_type<float>(0x32be4b4eu)), float2(as_type<float>(0xbf039c3du), as_type<float>(0x325ba002u)), float2(as_type<float>(0xbefc5d27u), as_type<float>(0x3180eca9u)),
    float2(as_type<float>(0xbef15aeau), as_type<float>(0x31ff2139u)), float2(as_type<float>(0xbee63375u), as_type<float>(0x31d9c774u)), float2(as_type<float>(0xbedae880u), as_type<float>(0xb21e15ccu)), float2(as_type<float>(0xbecf7bcau), as_type<float>(0xb16a3b63u)),
    float2(as_type<float>(0xbec3ef15u), as_type<float>(0xb1d5d52cu)), float2(as_type<float>(0xbeb8442au), as_type<float>(0x32705ba6u)), float2(as_type<float>(0xbeac7cd4u), as_type<float>(0x32254e02u)), float2(as_type<float>(0xbea09ae5u), as_type<float>(0x323e89a0u)),
    float2(as_type<float>(0xbe94a031u), as_type<float>(0xb26d59f0u)), float2(as_type<float>(0xbe888e93u), as_type<float>(0xb12c7d9eu)), float2(as_type<float>(0xbe78cfccu), as_type<float>(0x311bd41du)), float2(as_type<float>(0xbe605c13u), as_type<float>(0xb1a7e4f6u)),
    float2(as_type<float>(0xbe47c5c2u), as_type<float>(0x30e5967du)), float2(as_type<float>(0xbe2f10a2u), as_type<float>(0xb11167f9u)), float2(as_type<float>(0xbe164083u), as_type<float>(0xb1e8e614u)), float2(as_type<float>(0xbdfab273u), as_type<float>(0x311568cfu)),
    float2(as_type<float>(0xbdc8bd36u), as_type<float>(0x307592f5u)), float2(as_type<float>(0xbd96a905u), as_type<float>(0x31531e61u)), float2(as_type<float>(0xbd48fb30u), as_type<float>(0x30ef227fu)), float2(as_type<float>(0xbcc90ab0u), as_type<float>(0x3005c998u))
};
constant ulong IPI[4] = {0xfe5163abdebbc562ul, 0xdb6295993c439041ul, 0xfc2757d1f534ddc0ul, 0xa2f9836e4e441529ul};
constant float MINUS_ONE_SIXTH = as_type<float>(0xbe2aaaabu);
constant float TWO_TO_MINUS_63 = as_type<float>(0x20000000u);

struct reduced {
    df z;
    int k;
};

inline reduced reduce_cw(float x, constant float* c) {
    df p1 = two_prod(x, c[0]);
    df p2 = two_prod(x, c[1]);
    df p3 = two_prod(x, c[2]);
    float p4 = x * c[3];
    float k1 = rint(p1.hi), k2 = rint(p1.lo), k3 = rint(p2.hi);
    df s = two_sum(p1.hi - k1, p1.lo - k2);
    df t = two_sum(s.hi, p2.hi - k3);
    float k4 = rint(t.hi);
    df z = two_sum(t.hi - k4, p2.lo);
    z = df_add_f(z, p3.hi);
    z = df_add_f(z, s.lo);
    z = df_add_f(z, t.lo);
    z = fast_two_sum(z.hi, z.lo + (p3.lo + p4));
    return {z, int(k1) + int(k2) + int(k3) + int(k4)};
}

inline reduced reduce_big(uint u) {
    uint e = (u >> 23) & 0xff;
    ulong m = (u & 0x7fffffu) | (1u << 23);
    ulong lo0 = m * IPI[0], hi0 = mulhi(m, IPI[0]);
    ulong lo1 = m * IPI[1] + hi0, hi1 = mulhi(m, IPI[1]) + (lo1 < hi0 ? 1ul : 0ul);
    ulong lo2 = m * IPI[2] + hi1, hi2 = mulhi(m, IPI[2]) + (lo2 < hi1 ? 1ul : 0ul);
    ulong lo3 = m * IPI[3] + hi2, hi3 = mulhi(m, IPI[3]) + (lo3 < hi2 ? 1ul : 0ul);
    (void)lo0;
    int s = int(e) - 147;
    ulong i, a;
    if (s < 64) {
        i = (hi3 << s) | (lo3 >> (64 - s));
        a = (lo3 << s) | (lo2 >> (64 - s));
    } else if (s == 64) {
        i = lo3;
        a = lo2;
    } else {
        i = (lo3 << (s - 64)) | (lo2 >> (128 - s));
        a = (lo2 << (s - 64)) | (lo1 >> (128 - s));
    }
    int sgn = int(u) >> 31;
    int ii = int(uint(i)) - int(long(a) >> 63);
    long az = (long(a) ^ long(sgn)) >> 1;
    float zh = float(az);
    float zl = float(az - long(zh));
    return {{zh * TWO_TO_MINUS_63, zl * TWO_TO_MINUS_63}, (ii ^ sgn) - sgn};
}

inline df horner_df(df z2, constant float2* c, int degree) {
    df r = df_make(c[degree]);
    for (int i = degree - 1; i >= 0; i--) {
        r = df_add_fast(df_mul(r, z2), df_make(c[i]));
    }
    return r;
}

inline df trig_kernel_df(df z, int ia) {
    df z2 = df_mul(z, z);
    df aa = horner_df(z2, A, 3);
    df bb = horner_df(z2, B, 3);
    df s0 = df_make(TB[ia & 31]);
    df c0 = df_make(TB[(ia + 8) & 31]);
    df t1 = df_mul(df_mul(aa, z), c0);
    df t2 = df_mul(df_mul(bb, z2), s0);
    return df_add(s0, df_add(t1, df_neg(t2)));
}

inline cr_result sinf_df(float x) {
    uint ax = as_type<uint>(x) << 1;
    if (ax > 0x99000000u || ax < 0x73000000u) {
        if (ax < 0x66000000u) return {x, false};
        if (ax < 0x73000000u) return {fma(MINUS_ONE_SIXTH * x, x * x, x), false};
        if (ax >= 0xff000000u) return {(ax << 8) != 0 ? x + x : NAN, false};
        reduced r = reduce_big(as_type<uint>(x));
        df v = trig_kernel_df(r.z, r.k);
        return decide(v, fabs(v.hi) * SINF_DF_ERR);
    }
    reduced r = reduce_cw(x, C16PI);
    df v = trig_kernel_df(r.z, r.k);
    return decide(v, fabs(v.hi) * SINF_DF_ERR);
}

inline cr_result sinf_t256(float x) {
    uint ax = as_type<uint>(x) << 1;
    if (ax >= 0x96000000u || ax < 0x73000000u) return sinf_df(x);
    reduced r = reduce_cw(x, C128PI);
    float zf = r.z.hi;
    float z2 = zf * zf;
    df s0 = df_make(T256[r.k & 255]);
    df c0 = df_make(T256[(r.k + 64) & 255]);
    df sinp = df_add_f(df_mul(df_make(SA[0]), r.z), zf * z2 * fma(z2, SA[2].x, SA[1].x));
    df cosm = df_add_f(df_mul(df_make(SB[0]), df_mul(r.z, r.z)), z2 * z2 * fma(z2, SB[2].x, SB[1].x));
    df v = df_add(s0, df_add(df_mul(c0, sinp), df_neg(df_mul(s0, cosm))));
    return decide(v, fabs(v.hi) * SINF_T256_ERR);
}

inline cr_result sinf_t256b(float x) {
    uint ax = as_type<uint>(x) << 1;
    if (ax >= 0x8b000000u || ax < 0x73000000u) return sinf_df(x);
    df p1 = two_prod(x, C128PI[0]);
    float k = rint(p1.hi);
    df z = two_sum(p1.hi - k, p1.lo);
    df p2 = two_prod(x, C128PI[1]);
    z = df_add_f(z, p2.hi);
    z = fast_two_sum(z.hi, z.lo + (p2.lo + x * C128PI[2]));
    int ik = int(k);
    float zf = z.hi;
    float z2 = zf * zf;
    df s0 = df_make(T256[ik & 255]);
    df c0 = df_make(T256[(ik + 64) & 255]);
    df sinp = df_add_f(df_mul(df_make(SA[0]), z), zf * z2 * fma(z2, SA[2].x, SA[1].x));
    df zz = two_prod(zf, zf);
    zz.lo = fma(2.0f * zf, z.lo, zz.lo);
    df cosm = df_add_f(df_mul(df_make(SB[0]), zz), z2 * z2 * fma(z2, SB[2].x, SB[1].x));
    df v = df_add_fast(s0, df_add_fast(df_mul(c0, sinp), df_neg(df_mul(s0, cosm))));
    return decide(v, fabs(v.hi) * SINF_T256_ERR);
}

inline cr_result sinf_t256c(float x) {
    uint ax = as_type<uint>(x) << 1;
    if (ax >= 0x8b000000u || ax < 0x73000000u) return sinf_df(x);
    df p1 = two_prod(x, C128PI[0]);
    float k = rint(p1.hi);
    df z = two_sum(p1.hi - k, p1.lo);
    df p2 = two_prod(x, C128PI[1]);
    z = df_add_f(z, p2.hi);
    z = fast_two_sum(z.hi, z.lo + (p2.lo + x * C128PI[2]));
    int ik = int(k);
    float zf = z.hi;
    float z2 = zf * zf;
    df s0 = df_make(T256[ik & 255]);
    df c0 = df_make(T256[(ik + 64) & 255]);
    df sinp = two_prod(SA[0].x, zf);
    sinp = fast_two_sum(sinp.hi, fma(SA[0].x, z.lo, fma(SA[0].y, zf, sinp.lo)) + zf * z2 * fma(z2, SA[2].x, SA[1].x));
    float cosm = z2 * fma(z2, fma(z2, SB[2].x, SB[1].x), SB[0].x);
    df v = df_add_fast(s0, df_add_fast(df_mul(c0, sinp), df_neg(df_mul_f(s0, cosm))));
    return decide(v, (fabs(v.hi) + fabs(s0.hi)) * 0x1p-37f);
}

#ifndef LEAN_ERR
#define LEAN_ERR 0x1p-37f
#endif

inline cr_result sin_lean(float x, constant float* c, constant float2* table, int n, constant float2* sa, constant float2* sb) {
    df p1 = two_prod(x, c[0]);
    float k = rint(p1.hi);
    df z = two_sum(p1.hi - k, p1.lo);
    df p2 = two_prod(x, c[1]);
    z = df_add_f(z, p2.hi);
    z = fast_two_sum(z.hi, z.lo + (p2.lo + x * c[2]));
    int ik = int(k);
    float zf = z.hi;
    float z2 = zf * zf;
    df s0 = df_make(table[ik & (n - 1)]);
    df c0 = df_make(table[(ik + n / 4) & (n - 1)]);
    df sinp = two_prod(sa[0].x, zf);
    sinp = fast_two_sum(sinp.hi, fma(sa[0].x, z.lo, fma(sa[0].y, zf, sinp.lo)) + zf * z2 * fma(z2, sa[2].x, sa[1].x));
    float cosm = z2 * fma(z2, sb[1].x, sb[0].x);
    df v = df_add_f(df_add_fast(s0, df_mul(c0, sinp)), -s0.hi * cosm);
    return decide(v, (fabs(v.hi) + fabs(s0.hi)) * LEAN_ERR);
}

inline cr_result sinf_lean256(float x) {
    return sin_lean(x, C128PI, T256, 256, SA, SB);
}

inline cr_result sinf_lean512(float x) {
    return sin_lean(x, C256PI, T512, 512, SA512, SB512);
}

inline cr_result sinf_lean1024(float x) {
    return sin_lean(x, C512PI, T1024, 1024, SA1024, SB1024);
}

constant float CW512[4] = {as_type<float>(0x42a2f983u), as_type<float>(0x3c490800u), as_type<float>(0x35fb5444u), as_type<float>(0x28b4611au)};
constant float CW1024[4] = {as_type<float>(0x4322f983u), as_type<float>(0x3bc90800u), as_type<float>(0x357b5444u), as_type<float>(0x2834611au)};

inline cr_result sin_lean_cw(float x, constant float* cw, constant float2* table, int n) {
    float k = rint(x * cw[0]);
    float r1 = fma(-k, cw[1], x);
    float ph = k * cw[2];
    float pl = fma(k, cw[2], -ph);
    df t = two_sum(r1, -ph);
    float tl = t.lo - (pl + k * cw[3]);
    float th = t.hi;
    int ik = int(k);
    float t2 = th * th;
    df s0 = df_make(table[ik & (n - 1)]);
    df c0 = df_make(table[(ik + n / 4) & (n - 1)]);
    float sin_lo = fma(th * t2, fma(t2, 0x1.111112p-7f, -0x1.555556p-3f), tl);
    float cosm = t2 * fma(t2, -0x1.555556p-5f, 0.5f);
    df d = two_prod(c0.hi, th);
    d.lo = fma(c0.hi, sin_lo, fma(c0.lo, th, d.lo)) - s0.hi * cosm;
    df v = two_sum(s0.hi, d.hi);
    v = fast_two_sum(v.hi, v.lo + (s0.lo + d.lo));
    return decide(v, (fabs(v.hi) + fabs(s0.hi)) * LEAN_ERR);
}

inline cr_result sinf_cw512(float x) {
    return sin_lean_cw(x, CW512, T512, 512);
}

inline cr_result sinf_cw1024(float x) {
    return sin_lean_cw(x, CW1024, T1024, 1024);
}
