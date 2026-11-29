struct trig_parts {
    df s0;
    df c0;
    df sin_t;
    float cos_m;
};

inline df trig_combine(df a0, df b0, df sin_t, float cos_m) {
    df d = two_prod(b0.hi, sin_t.hi);
    d.lo = fma(b0.hi, sin_t.lo, fma(b0.lo, sin_t.hi, d.lo)) - a0.hi * cos_m;
    df v = two_sum(a0.hi, d.hi);
    return fast_two_sum(v.hi, v.lo + (a0.lo + d.lo));
}

inline df trig_combine_df(df a0, df b0, df sin_t, float cos_m) {
    return df_add_fast(a0, df_add_fast(df_mul(b0, sin_t), df_neg(df_mul_f(a0, cos_m))));
}

inline cr_result sin_from(trig_parts p, float err) {
    df v = trig_combine(p.s0, p.c0, p.sin_t, p.cos_m);
    return decide(v, (fabs(v.hi) + fabs(p.s0.hi)) * err);
}

inline cr_result cos_from(trig_parts p, float err) {
    df v = trig_combine(p.c0, df_neg(p.s0), p.sin_t, p.cos_m);
    return decide(v, (fabs(v.hi) + fabs(p.c0.hi)) * err);
}

inline cr_result sin_from_df(trig_parts p, float err) {
    df v = trig_combine_df(p.s0, p.c0, p.sin_t, p.cos_m);
    return decide(v, (fabs(v.hi) + fabs(p.s0.hi)) * err);
}

inline cr_result cos_from_df(trig_parts p, float err) {
    df v = trig_combine_df(p.c0, df_neg(p.s0), p.sin_t, p.cos_m);
    return decide(v, (fabs(v.hi) + fabs(p.c0.hi)) * err);
}
