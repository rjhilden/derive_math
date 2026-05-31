# `derive_math`

Provides derive macros for the 5 binary mathematical operators (`+`, `-`, `*`, `/`, `%`) and their assign variants (`+=`, `-=`, `*=`, `/=`, `%=`) as well as the unary negation operator.

Works on standard named-field structs and tuple structs. Implementation is derived by composing the operator implementations for each field's type. This means that if any field does not implement an operator, that operator cannot be derived in the parent struct.

All operators can be derived using `#[derive(MathOperators)]`. `#[derive(UnsignedMathOperators)]` is also provided for types which do not support unary negation, like unsigned integers.
If necessary, individual operators can be derived with `#[derive(AddOperator, RemOperator, MulAssignOperator)]` etc. Note that the names for individual operator macros are just the name of the operator's trait + "Operator".

Only depends on syn, quote, and proc_macro2, which you likely already depend on if you're using other crates.

## Example usage
```rust
use derive_math::MathOperators;

#[derive(MathOperators, /* ... */)]
struct MyType {
    x: i32,
    y: f64,
}

let a = MyType{ x: 1, y: 2.0 };
let b = MyType{ x: 2, y: -1.0 };
assert_eq!(MyType{ x: 3, y: 1.0 }, a + b);
```

## All derive macros available
- `MathOperators`: all of the operators below
- `UnsignedMathOperators`: all of the operators below, except for unary `-`
- `AddOperator`: the `+` operator
- `SubOperator`: the binary `-` operator
- `NegOperator`: the unary `-` operator
- `MulOperator`: the `*` operator
- `DivOperator`: the `/` operator
- `RemOperator`: the `%` operator
- `AddAssignOperator`: the `+=` operator
- `SubAssignOperator`: the `-=` operator
- `MulAssignOperator`: the `*=` operator
- `DivAssignOperator`: the `/=` operator
- `RemAssignOperator`: the `%=` operator

### Note about maintenance
I cannot promise this crate will be actively maintained. I made it for myself after wishing for something like it in multiple projects, and just figured I'd publish it.
If you want to use it, I'd recommend reading the source first to ensure it's up to your standards before adding it. It's not very much code.
