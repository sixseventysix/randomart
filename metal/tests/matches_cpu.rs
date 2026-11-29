#![cfg(target_os = "macos")]

use randomart::{op::Op, pcfg::OpGenerator, seed::derive_seeds};

const SIZES: [(u32, u32); 6] = [(128, 128), (1, 9), (9, 1), (33, 17), (300, 200), (2, 2)];

fn without_transcendentals(text: &str, depth: u32) -> [Vec<Op>; 3] {
    derive_seeds(text).map(|seed| {
        OpGenerator::new(seed, depth)
            .map(|op| match op {
                Op::Sin | Op::Cos | Op::Exp => Op::Sqrt,
                op => op,
            })
            .collect()
    })
}

fn assert_same(channels: &[Vec<Op>; 3], label: &str) {
    for (w, h) in SIZES {
        let expected = cpu::render::render(channels, w, h).unwrap();
        let actual = metal::render(channels, w, h).unwrap();
        assert_eq!(actual, expected, "{label} at {w}x{h}");
    }
}

#[test]
fn exact_ops_match_cpu_bit_for_bit() {
    for (text, depth) in [("hello world", 8), ("randomart", 12), ("colour", 16), ("metal", 10), ("gpu", 14)] {
        assert_same(&without_transcendentals(text, depth), &format!("{text:?} depth {depth}"));
    }
}

#[test]
fn operand_order_matches_cpu() {
    use Op::*;
    let xy = |op: Op| vec![op, X, Y];
    let mut div = vec![Div];
    div.extend(xy(Add));
    div.extend(xy(Mult));
    let mut mix = vec![Mix];
    for op in [Add, Mult, Div] {
        mix.extend(xy(op));
    }
    mix.extend([Div, Y, X]);
    let mut sqrt = vec![Sqrt];
    sqrt.extend(xy(Add));
    assert_same(&[div, mix, sqrt], "hand-built");
}

#[test]
fn fully_precomputed_channels_match_cpu() {
    use Op::*;
    assert_same(&[vec![Sin, Const(0.3)], vec![Exp, X], vec![Cos, Y]], "precomputed");
}

#[test]
fn infinities_and_nans_match_cpu() {
    use Op::*;
    let xy = [Mult, X, Y];
    let mut huge = vec![Div, Const(1e30)];
    huge.extend(xy);
    let mut overflow = vec![Mult, Const(3e38), Mult, Const(3e38)];
    overflow.extend(xy);
    let mut nan = vec![Mult, Const(0.0), Mult, Const(f32::INFINITY)];
    nan.extend(xy);
    assert_same(&[huge, overflow, nan], "inf/nan");
}

#[test]
#[ignore = "the GPU flushes subnormals to zero; the CPU keeps them"]
fn subnormals_match_cpu() {
    use Op::*;
    let subnormal = vec![Mult, Const(1e38), Mult, Const(1e-20), Mult, Const(1e-19), Mult, X, Y];
    assert_same(&[subnormal.clone(), subnormal.clone(), subnormal], "subnormal");
}

#[test]
fn empty_image_is_empty() {
    let channels = without_transcendentals("empty", 6);
    assert!(metal::render(&channels, 0, 10).unwrap().data.is_empty());
}

#[test]
fn full_trees_match_cpu_bit_for_bit() {
    for (text, depth) in [("hello world", 8), ("randomart", 12), ("colour", 16), ("metal", 10), ("gpu", 14)] {
        let channels = derive_seeds(text).map(|seed| OpGenerator::new(seed, depth).collect());
        assert_same(&channels, &format!("{text:?} depth {depth}"));
    }
}
