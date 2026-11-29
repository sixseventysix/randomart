__attribute__((noinline)) float sin_slow(float x) {
    cr_result r = sinf_t256c(x);
    if (r.hard) r = sinf_df(x);
    if (!r.hard) return r.value;
    float v = sinf_hard(x);
    return isnan(v) ? sinf_fixed(x).value : v;
}

inline float sinf_cr(float x) {
    uint ax = as_type<uint>(x) << 1;
    if (ax >= 0x73000000u && ax < 0x82000000u) {
        cr_result r = sinf_cw512(x);
        if (!r.hard) return r.value;
    }
    return sin_slow(x);
}
