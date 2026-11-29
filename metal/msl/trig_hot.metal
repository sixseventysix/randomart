constant float CW512[4] = {as_type<float>(0x42a2f983u), as_type<float>(0x3c490800u), as_type<float>(0x35fb5444u), as_type<float>(0x28b4611au)};

inline trig_parts cw512_parts(float x) {
    float k = rint(x * CW512[0]);
    float r1 = fma(-k, CW512[1], x);
    float ph = k * CW512[2];
    float pl = fma(k, CW512[2], -ph);
    df t = two_sum(r1, -ph);
    float tl = t.lo - (pl + k * CW512[3]);
    float th = t.hi;
    int ik = int(k);
    float t2 = th * th;
    float sin_lo = fma(th * t2, fma(t2, 0x1.111112p-7f, -0x1.555556p-3f), tl);
    float cosm = t2 * fma(t2, -0x1.555556p-5f, 0.5f);
    return {df_make(T512[ik & 511]), df_make(T512[(ik + 128) & 511]), {th, sin_lo}, cosm};
}

inline cr_result sinf_cw512(float x) {
    return sin_from(cw512_parts(x), 0x1p-39f);
}

inline cr_result cosf_cw512(float x) {
    return cos_from(cw512_parts(x), 0x1p-39f);
}
