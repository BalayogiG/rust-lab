# rust-lab

Small programs written while learning Rust. Each file in `src/bin/` is a standalone example.

| Example | Shows |
|---------|-------|
| `hello_world` | Printing a line |
| `immutable_variable` | Variables can't be reassigned by default |
| `mutable_variable` | `let mut` allows reassignment |
| `datatypes_in_rust` | Integers, floats, `bool`, `char`, tuples, arrays, strings, vectors, slices |
| `constants_in_rust` | `const` with explicit types, compile-time expressions, `const` vs `let mut` |

## Run

Needs Rust 1.85 or newer (2024 edition).

```sh
cargo run --bin hello_world
```

**Note:** `immutable_variable` fails to compile on purpose, to show error `E0384`. For the same reason, a plain `cargo build` fails too.
