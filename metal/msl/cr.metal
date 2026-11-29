float sin_slow(float x);
float cos_slow(float x);
float exp_slow(float x);

float sinf_cr(float x) {
    uint ax = as_type<uint>(x) << 1;
    if (ax >= 0x73000000u && ax < 0x82000000u) {
        cr_result r = sinf_cw512(x);
        if (!r.hard) return r.value;
    }
    return sin_slow(x);
}

float cosf_cr(float x) {
    if ((as_type<uint>(x) << 1) < 0x82000000u) {
        cr_result r = cosf_cw512(x);
        if (!r.hard) return r.value;
    }
    return cos_slow(x);
}

float expf_cr(float x) {
    if ((as_type<uint>(x) << 1) < 0x85000000u) {
        cr_result r = expf_fast(x);
        if (!r.hard) return r.value;
    }
    return exp_slow(x);
}
