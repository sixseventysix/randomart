inline cr_result exp_subnormal(df v, int e) {
    float scale = as_type<float>(uint(e + 149 + 127) << 23);
    float mh = v.hi * scale;
    float n = rint(mh);
    float f = (mh - n) + v.lo * scale;
    if (f > 0.5f) {
        n += 1.0f;
        f -= 1.0f;
    } else if (f < -0.5f) {
        n -= 1.0f;
        f += 1.0f;
    }
    bool hard = fabs(fabs(f) - 0.5f) < mh * 0x1p-44f + 0x1p-60f;
    return {as_type<float>(uint(n)), hard};
}

inline cr_result expf_df(float x) {
    uint u = as_type<uint>(x);
    if ((u << 1) >= 0xff000000u) return {(u << 9) != 0 ? x + x : ((u >> 31) != 0 ? 0.0f : INFINITY), false};
    if ((u >> 31) == 0 && u > 0x42b17217u) return {INFINITY, false};
    if (u > 0xc2ce8ec0u) return {u <= 0xc2cff1b4u ? as_type<float>(1u) : 0.0f, false};
    exp_parts p = exp_reduce(x);
    df zz = two_prod(p.rh, p.rh);
    zz.lo = fma(2.0f * p.rh, p.rl, zz.lo);
    float cubic = p.rh * zz.hi * fma(p.rh, fma(p.rh, 0x1.111112p-7f, 0x1.555556p-5f), 0x1.555556p-3f);
    df em1 = df_add(df{p.rh, p.rl}, df_add_f(df{0.5f * zz.hi, 0.5f * zz.lo}, cubic));
    df v = df_add(p.s, df_mul(p.s, em1));
    cr_result r = decide(v, fabs(v.hi) * 0x1p-44f);
    if (int((as_type<uint>(r.value) >> 23) & 0xff) + p.e >= 1) return {exp_scale(r.value, p.e), r.hard};
    return exp_subnormal(v, p.e);
}
