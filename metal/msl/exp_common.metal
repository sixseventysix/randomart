constant float EXP_CW[4] = {as_type<float>(0x4338aa3bu), as_type<float>(0x3bb10000u), as_type<float>(0x37642ff0u), as_type<float>(0xaab8c219u)};
constant float2 EXP_T128[128] = {
    float2(as_type<float>(0x3f800000u), as_type<float>(0x00000000u)), float2(as_type<float>(0x3f80b1edu), as_type<float>(0x331fb333u)), float2(as_type<float>(0x3f8164d2u), as_type<float>(0xb1c43fd0u)), float2(as_type<float>(0x3f8218afu), as_type<float>(0x3306e7f8u)),
    float2(as_type<float>(0x3f82cd87u), as_type<float>(0xb34ea7a9u)), float2(as_type<float>(0x3f838359u), as_type<float>(0x331ddf6eu)), float2(as_type<float>(0x3f843a29u), as_type<float>(0xb2f14c87u)), float2(as_type<float>(0x3f84f1f6u), as_type<float>(0x332c6f38u)),
    float2(as_type<float>(0x3f85aac3u), as_type<float>(0x334f9891u)), float2(as_type<float>(0x3f866491u), as_type<float>(0x3337247fu)), float2(as_type<float>(0x3f871f62u), as_type<float>(0xb352c2e6u)), float2(as_type<float>(0x3f87db35u), as_type<float>(0x337fed32u)),
    float2(as_type<float>(0x3f88980fu), as_type<float>(0xb37eda4bu)), float2(as_type<float>(0x3f8955eeu), as_type<float>(0x30d86398u)), float2(as_type<float>(0x3f8a14d5u), as_type<float>(0x336a92deu)), float2(as_type<float>(0x3f8ad4c6u), as_type<float>(0x330a58e5u)),
    float2(as_type<float>(0x3f8b95c2u), as_type<float>(0xb260aba1u)), float2(as_type<float>(0x3f8c57cau), as_type<float>(0xb2ee6e43u)), float2(as_type<float>(0x3f8d1adfu), as_type<float>(0x3336fcb7u)), float2(as_type<float>(0x3f8ddf04u), as_type<float>(0x32808b9au)),
    float2(as_type<float>(0x3f8ea43au), as_type<float>(0xb3697465u)), float2(as_type<float>(0x3f8f6a81u), as_type<float>(0x323f3647u)), float2(as_type<float>(0x3f9031dcu), as_type<float>(0x330628cdu)), float2(as_type<float>(0x3f90fa4du), as_type<float>(0xb3682237u)),
    float2(as_type<float>(0x3f91c3d3u), as_type<float>(0x33675624u)), float2(as_type<float>(0x3f928e72u), as_type<float>(0x337b2a64u)), float2(as_type<float>(0x3f935a2bu), as_type<float>(0x32bc4f9cu)), float2(as_type<float>(0x3f9426ffu), as_type<float>(0x31fab1c0u)),
    float2(as_type<float>(0x3f94f4f0u), as_type<float>(0xb32e0212u)), float2(as_type<float>(0x3f95c3ffu), as_type<float>(0xb3725267u)), float2(as_type<float>(0x3f96942du), as_type<float>(0x32dc8061u)), float2(as_type<float>(0x3f97657du), as_type<float>(0x3313e2f5u)),
    float2(as_type<float>(0x3f9837f0u), as_type<float>(0x33231b71u)), float2(as_type<float>(0x3f990b88u), as_type<float>(0xb26cc9f4u)), float2(as_type<float>(0x3f99e046u), as_type<float>(0xb359be90u)), float2(as_type<float>(0x3f9ab62bu), as_type<float>(0xb0dac01eu)),
    float2(as_type<float>(0x3f9b8d3au), as_type<float>(0xb30c5563u)), float2(as_type<float>(0x3f9c6573u), as_type<float>(0x33505d86u)), float2(as_type<float>(0x3f9d3edau), as_type<float>(0xb331a601u)), float2(as_type<float>(0x3f9e196eu), as_type<float>(0x3244ea39u)),
    float2(as_type<float>(0x3f9ef532u), as_type<float>(0x33412342u)), float2(as_type<float>(0x3f9fd228u), as_type<float>(0x32959003u)), float2(as_type<float>(0x3fa0b051u), as_type<float>(0x31fb9715u)), float2(as_type<float>(0x3fa18fafu), as_type<float>(0xb2d5eaedu)),
    float2(as_type<float>(0x3fa27043u), as_type<float>(0x30c3125au)), float2(as_type<float>(0x3fa3520fu), as_type<float>(0x3351d005u)), float2(as_type<float>(0x3fa43516u), as_type<float>(0xb323ec33u)), float2(as_type<float>(0x3fa51958u), as_type<float>(0xb37282c2u)),
    float2(as_type<float>(0x3fa5fed7u), as_type<float>(0xb32c9d5eu)), float2(as_type<float>(0x3fa6e595u), as_type<float>(0xb2c0445eu)), float2(as_type<float>(0x3fa7cd94u), as_type<float>(0xb3162d36u)), float2(as_type<float>(0x3fa8b6d5u), as_type<float>(0x3233d990u)),
    float2(as_type<float>(0x3fa9a15bu), as_type<float>(0xb3162b08u)), float2(as_type<float>(0x3faa8d26u), as_type<float>(0x3325d921u)), float2(as_type<float>(0x3fab7a3au), as_type<float>(0xb314ad82u)), float2(as_type<float>(0x3fac6897u), as_type<float>(0xb3368380u)),
    float2(as_type<float>(0x3fad583fu), as_type<float>(0xb22deaf6u)), float2(as_type<float>(0x3fae4934u), as_type<float>(0x3325946bu)), float2(as_type<float>(0x3faf3b79u), as_type<float>(0xb3252debu)), float2(as_type<float>(0x3fb02f0eu), as_type<float>(0xb2d1247fu)),
    float2(as_type<float>(0x3fb123f6u), as_type<float>(0xb37c5aa8u)), float2(as_type<float>(0x3fb21a32u), as_type<float>(0xb33333ceu)), float2(as_type<float>(0x3fb311c4u), as_type<float>(0x32154889u)), float2(as_type<float>(0x3fb40aafu), as_type<float>(0xb33b3569u)),
    float2(as_type<float>(0x3fb504f3u), as_type<float>(0x32cfe77au)), float2(as_type<float>(0x3fb60094u), as_type<float>(0xb32f4254u)), float2(as_type<float>(0x3fb6fd92u), as_type<float>(0xb266b974u)), float2(as_type<float>(0x3fb7fbf0u), as_type<float>(0xb2d5cd70u)),
    float2(as_type<float>(0x3fb8fbafu), as_type<float>(0x330ec5f7u)), float2(as_type<float>(0x3fb9fcd2u), as_type<float>(0x330a5817u)), float2(as_type<float>(0x3fbaff5bu), as_type<float>(0xb31bd983u)), float2(as_type<float>(0x3fbc034au), as_type<float>(0x337de5d4u)),
    float2(as_type<float>(0x3fbd08a4u), as_type<float>(0xb3414fe8u)), float2(as_type<float>(0x3fbe0f68u), as_type<float>(0x31986099u)), float2(as_type<float>(0x3fbf179au), as_type<float>(0xb3130b1au)), float2(as_type<float>(0x3fc0213bu), as_type<float>(0xb33c1e5fu)),
    float2(as_type<float>(0x3fc12c4du), as_type<float>(0xb2d6663eu)), float2(as_type<float>(0x3fc238d2u), as_type<float>(0x32c478f6u)), float2(as_type<float>(0x3fc346cdu), as_type<float>(0xb2976da2u)), float2(as_type<float>(0x3fc4563fu), as_type<float>(0xb2ceb32du)),
    float2(as_type<float>(0x3fc5672au), as_type<float>(0x320aa837u)), float2(as_type<float>(0x3fc67991u), as_type<float>(0xb314abb7u)), float2(as_type<float>(0x3fc78d75u), as_type<float>(0xb2dd5119u)), float2(as_type<float>(0x3fc8a2d8u), as_type<float>(0x33391ffcu)),
    float2(as_type<float>(0x3fc9b9beu), as_type<float>(0xb37323a2u)), float2(as_type<float>(0x3fcad226u), as_type<float>(0x333c8521u)), float2(as_type<float>(0x3fcbec15u), as_type<float>(0xb006c6c2u)), float2(as_type<float>(0x3fcd078cu), as_type<float>(0xb3735f84u)),
    float2(as_type<float>(0x3fce248cu), as_type<float>(0x3228fc24u)), float2(as_type<float>(0x3fcf4319u), as_type<float>(0xb2c39b9cu)), float2(as_type<float>(0x3fd06334u), as_type<float>(0xb2944353u)), float2(as_type<float>(0x3fd184dfu), as_type<float>(0x3344a2d3u)),
    float2(as_type<float>(0x3fd2a81eu), as_type<float>(0xb35c1daau)), float2(as_type<float>(0x3fd3ccf1u), as_type<float>(0xb34cf4cau)), float2(as_type<float>(0x3fd4f35bu), as_type<float>(0xb3286024u)), float2(as_type<float>(0x3fd61b5eu), as_type<float>(0xb0303219u)),
    float2(as_type<float>(0x3fd744fdu), as_type<float>(0xb2d4a58au)), float2(as_type<float>(0x3fd87039u), as_type<float>(0x3318db66u)), float2(as_type<float>(0x3fd99d16u), as_type<float>(0xb2f61d41u)), float2(as_type<float>(0x3fdacb94u), as_type<float>(0x335e5594u)),
    float2(as_type<float>(0x3fdbfbb8u), as_type<float>(0xb3504a1cu)), float2(as_type<float>(0x3fdd2d82u), as_type<float>(0xb375ef9bu)), float2(as_type<float>(0x3fde60f5u), as_type<float>(0xb37b43e3u)), float2(as_type<float>(0x3fdf9613u), as_type<float>(0xb2851c3fu)),
    float2(as_type<float>(0x3fe0ccdfu), as_type<float>(0xb21eab59u)), float2(as_type<float>(0x3fe2055bu), as_type<float>(0xac3e164cu)), float2(as_type<float>(0x3fe33f89u), as_type<float>(0x33657d15u)), float2(as_type<float>(0x3fe47b6du), as_type<float>(0xb33f9185u)),
    float2(as_type<float>(0x3fe5b907u), as_type<float>(0xb2441be6u)), float2(as_type<float>(0x3fe6f85bu), as_type<float>(0xb32a23c0u)), float2(as_type<float>(0x3fe8396au), as_type<float>(0x33207898u)), float2(as_type<float>(0x3fe97c38u), as_type<float>(0x3300d89fu)),
    float2(as_type<float>(0x3feac0c7u), as_type<float>(0xb24116deu)), float2(as_type<float>(0x3fec0719u), as_type<float>(0xb31367c7u)), float2(as_type<float>(0x3fed4f30u), as_type<float>(0x3276cca1u)), float2(as_type<float>(0x3fee9910u), as_type<float>(0xb34fe4bau)),
    float2(as_type<float>(0x3fefe4bau), as_type<float>(0xb348464au)), float2(as_type<float>(0x3ff13231u), as_type<float>(0xb330a5edu)), float2(as_type<float>(0x3ff28177u), as_type<float>(0x32f167ffu)), float2(as_type<float>(0x3ff3d290u), as_type<float>(0xb2871670u)),
    float2(as_type<float>(0x3ff5257du), as_type<float>(0x32292436u)), float2(as_type<float>(0x3ff67a41u), as_type<float>(0x3358e67fu)), float2(as_type<float>(0x3ff7d0dfu), as_type<float>(0x336615a2u)), float2(as_type<float>(0x3ff9295au), as_type<float>(0xb3094457u)),
    float2(as_type<float>(0x3ffa83b3u), as_type<float>(0xb2923758u)), float2(as_type<float>(0x3ffbdfedu), as_type<float>(0x3359cbe1u)), float2(as_type<float>(0x3ffd3e0cu), as_type<float>(0x31cf486cu)), float2(as_type<float>(0x3ffe9e11u), as_type<float>(0x3338f71fu))
};

struct exp_parts {
    df s;
    float rh;
    float rl;
    int e;
};

inline exp_parts exp_reduce(float x) {
    float k = rint(x * EXP_CW[0]);
    float r1 = fma(-k, EXP_CW[1], x);
    float ph = k * EXP_CW[2];
    float pl = fma(k, EXP_CW[2], -ph);
    df r = two_sum(r1, -ph);
    int ik = int(k);
    return {df_make(EXP_T128[ik & 127]), r.hi, r.lo - (pl + k * EXP_CW[3]), ik >> 7};
}

inline float exp_scale(float v, int e) {
    return as_type<float>(as_type<uint>(v) + (uint(e) << 23));
}
