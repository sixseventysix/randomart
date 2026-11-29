__attribute__((noinline)) float sin_slow(float x) {
    cr_result r = sinf_t256c(x);
    if (r.hard) r = sinf_df(x);
    if (!r.hard) return r.value;
    float v = sinf_hard(x);
    return isnan(v) ? sinf_fixed(x).value : v;
}

__attribute__((noinline)) float cos_slow(float x) {
    cr_result r = cosf_t256c(x);
    if (r.hard) r = cosf_df(x);
    if (!r.hard) return r.value;
    float v = cosf_hard(x);
    return isnan(v) ? cosf_fixed(x).value : v;
}

__attribute__((noinline)) float exp_slow(float x) {
    cr_result r = expf_df(x);
    return r.hard ? expf_hard(x) : r.value;
}
