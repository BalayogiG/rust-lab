# rust-lab

Small programs written while learning Rust. Each file in `src/bin/` is a standalone example.

| Example | Shows |
|---------|-------|
| `hello_world` | Printing a line |
| `immutable_variable` | Variables can't be reassigned by default |
| `mutable_variable` | `let mut` allows reassignment |
| `datatypes_in_rust` | Integers, floats, `bool`, `char`, tuples, arrays, strings, vectors, slices |
| `constants_in_rust` | `const` with explicit types, compile-time expressions, `const` vs `let mut` |
| `control_flow_in_rust` | `if` expressions, `if let` with `Option`, `match`, `loop`, `while`, `for`, `break`, and `continue` |

## Run

Requires Rust 1.85 or newer (2024 edition).

To run an example, use its name from the table.

```sh
cargo run --bin hello_world
cargo run --bin control_flow_in_rust
```

All examples build with `cargo build`. To see error `E0384`, add `x = 6;` after the `println!` call in [immutable_variable.rs](src/bin/immutable_variable.rs) and run `cargo check --bin immutable_variable`. Rust rejects the reassignment because `x` is immutable.
