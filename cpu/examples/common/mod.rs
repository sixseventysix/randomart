use randomart::op::Op;

pub fn apply(op: Op, stack: &mut Vec<f32>, x: f32, y: f32) -> f32 {
    let value = match op {
        Op::X => x,
        Op::Y => y,
        Op::Const(v) => v,
        Op::Sqrt | Op::Sin | Op::Cos | Op::Exp => {
            let a = stack.pop().unwrap();
            match op {
                Op::Sqrt => a.sqrt().max(0.0),
                Op::Sin => math::sinf(a),
                Op::Cos => math::cosf(a),
                _ => math::expf(a),
            }
        }
        Op::Add | Op::Mult | Op::Div => {
            let a = stack.pop().unwrap();
            let b = stack.pop().unwrap();
            match op {
                Op::Add => (a + b) / 2.0,
                Op::Mult => a * b,
                _ => if b.abs() > 1e-6 { a / b } else { 0.0 },
            }
        }
        Op::Mix => {
            let (a, b, c, d) = (stack.pop().unwrap(), stack.pop().unwrap(), stack.pop().unwrap(), stack.pop().unwrap());
            (a * c + b * d) / (a + b + 1e-6)
        }
    };
    stack.push(value);
    value
}
