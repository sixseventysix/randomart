#[cfg(target_os = "macos")]
fn main() {
    use metal::unary::{Inputs, Unary};

    let chain = |body: &str| format!("float candidate(float x) {{ uint u = as_type<uint>(x); float f = x; ulong v = u; for (int k = 0; k < 64; k++) {{ {body} }} return as_type<float>(u ^ uint(v)) + f; }}");
    let sinf = |body: &str| {
        format!("#define LEAN_ERR 0x1p-39f\n{}{}\nfloat candidate(float x) {{ {body} }}", metal::msl::sinf_library(), metal::msl::SOFT64)
    };
    let lean = |n: u32, hot_bits: &str| {
        format!(
            "uint ax = as_type<uint>(x) << 1; \
             if (ax >= 0x73000000u && ax < {hot_bits}) {{ cr_result r = sinf_lean{n}(x); if (!r.hard) return r.value; }} \
             cr_result r = sinf_t256c(x); if (r.hard) r = sinf_df(x); return r.hard ? sinf_hard(x) : r.value;"
        )
    };
    let table_chain = "cr_result r = sinf_t256c(x); if (r.hard) r = sinf_df(x); return r.hard ? sinf_hard(x) : r.value;";
    let fixed_chain = "cr_result r = sinf_t256c(x); if (r.hard) r = sinf_df(x); if (r.hard) r = sinf_fixed(x); return r.value;";
    let candidates = [
        ("sinf soft64", sinf("return sinf_soft64(x);"), 1.0),
        ("sinf df", sinf("return sinf_df(x).value;"), 1.0),
        ("sinf t256 + df", sinf("cr_result r = sinf_t256(x); if (r.hard) r = sinf_df(x); return r.value;"), 1.0),
        ("sinf t256b + df", sinf("cr_result r = sinf_t256b(x); if (r.hard) r = sinf_df(x); return r.value;"), 1.0),
        ("sinf t256c + df", sinf("cr_result r = sinf_t256c(x); if (r.hard) r = sinf_df(x); return r.value;"), 1.0),
        ("sinf cr, table", sinf(table_chain), 1.0),
        ("sinf cr, fixed", sinf(fixed_chain), 1.0),
        ("sinf fixed alone", sinf("return sinf_fixed(x).value;"), 1.0),
        ("lean256 alone", sinf("return sinf_lean256(x).value;"), 1.0),
        ("lean512 alone", sinf("return sinf_lean512(x).value;"), 1.0),
        ("lean1024 alone", sinf("return sinf_lean1024(x).value;"), 1.0),
        ("cr, lean512 <8", sinf(&lean(512, "0x82000000u")), 1.0),
        ("cr, lean1024 <8", sinf(&lean(1024, "0x82000000u")), 1.0),
        ("cr, lean1024 <16", sinf(&lean(1024, "0x83000000u")), 1.0),
        ("identity", "float candidate(float x) { return x; }".to_string(), 1.0),
        ("precise::sin", "float candidate(float x) { return precise::sin(x); }".into(), 1.0),
        ("precise::cos", "float candidate(float x) { return precise::cos(x); }".into(), 1.0),
        ("precise::exp", "float candidate(float x) { return precise::exp(x); }".into(), 1.0),
        ("fast::sin", "float candidate(float x) { return fast::sin(x); }".into(), 1.0),
        ("f32 fma", chain("f = fma(f, 1.0000001f, 1e-7f);"), 64.0),
        ("f32 add", chain("f = (f + 1.5f) - 0.75f;"), 128.0),
        ("u32 xorshift-mul", chain("u = (u ^ (u >> 15)) * 0x9e3779b1u;"), 64.0),
        ("u32 mulhi", chain("u = mulhi(u, 0x9e3779b1u) ^ u;"), 64.0),
        ("u64 xorshift-mul", chain("v = (v ^ (v >> 29)) * 0x9e3779b97f4a7c15ul;"), 64.0),
        ("u64 mulhi", chain("v = mulhi(v, 0x9e3779b97f4a7c15ul) ^ v;"), 64.0),
    ];
    let distributions = [("all bits", Inputs::AllBits), ("[-4, 4]", Inputs::Range(-4.0, 4.0)), ("[-1e3, 1e3]", Inputs::Range(-1e3, 1e3))];
    println!("{:18} {:>10} {:>14} {:>14}", "candidate", "inputs", "ps per call", "ps per op");
    for (name, source, ops) in candidates {
        let unary = Unary::new(&source).unwrap();
        for (label, inputs) in distributions {
            let warm = std::time::Instant::now();
            while warm.elapsed().as_secs_f64() < 1.0 {
                unary.throughput(inputs, 1 << 20, 64).unwrap();
            }
            let best = (0..10).map(|_| unary.throughput(inputs, 1 << 20, 64).unwrap()).fold(f64::INFINITY, f64::min);
            println!("{name:18} {label:>10} {:>14.2} {:>14.2}", best * 1e3, best * 1e3 / ops);
        }
    }

    let hard: Vec<f32> = metal::msl::SINF_HARD
        .split("uint2(0x")
        .skip(1)
        .flat_map(|entry| {
            let x = f32::from_bits(u32::from_str_radix(&entry[..8], 16).unwrap());
            [x, -x]
        })
        .collect();
    let inputs: Vec<f32> = hard.iter().copied().cycle().take(1 << 22).collect();
    println!("\non the {} hard inputs only:", hard.len());
    for (name, body) in [
        ("identity", "return x;"),
        ("sinf cr, table", table_chain),
        ("sinf cr, fixed", fixed_chain),
        ("table lookup only", "return sinf_hard(x);"),
        ("fixed only", "return sinf_fixed(x).value;"),
    ] {
        let unary = Unary::new(&sinf(body)).unwrap();
        let mut values = inputs.clone();
        let best = (0..10).map(|_| unary.eval(&mut values.clone()).unwrap()).fold(f64::INFINITY, f64::min);
        values.truncate(0);
        println!("{name:18} {:>10.1} ps per call", best * 1e3);
    }
}

#[cfg(not(target_os = "macos"))]
fn main() {}
