// Rust Data Types - Beginner Examples
// Run: rustc rust_data_types_beginner.rs && ./rust_data_types_beginner

fn main() {
    // 1. Integers: whole numbers
    // Signed: i8, i16, i32, i64, i128, isize
    // Unsigned: u8, u16, u32, u64, u128, usize
    // The number indicates the size in bits.
    // isize and usize depend on the machine architecture.
    let number: i32 = -42; // Default integer type
    let age: u8 = 25; // Range: 0 to 255
    println!("Integers: {number}, {age}");

    // 2. Floating-point: decimal numbers
    let price: f32 = 10.5;
    let pi: f64 = 3.14159; // Default floating-point type
    println!("Floats: {price}, {pi}");

    // 3. Boolean: true or false (1 byte)
    let is_active: bool = true;
    println!("Boolean: {is_active}");

    // 4. Character: one Unicode scalar value (4 bytes)
    let letter: char = 'A'; // Single quotes
    println!("Character: {letter}");

    // 5. Tuple: fixed number of values of different types
    let person: (&str, u8) = ("Alice", 25);
    println!("Tuple: {}, {}", person.0, person.1);

    // 6. Array: fixed number of values of the same type
    let numbers: [i32; 3] = [10, 20, 30];
    println!("Array: {:?}", numbers);
    println!("First element: {}", numbers[0]);

    // 7. Strings: text uses double quotes
    let name: &str = "Rust"; // Borrowed string slice
    let mut text: String = String::from("Hello"); // Owned, growable text
    text.push_str(" Rust");
    println!("Strings: {name}, {text}");

    // 8. Vector: growable collection of the same type
    let mut values: Vec<i32> = vec![1, 2, 3];
    values.push(4);
    println!("Vector: {:?}", values);

    // 9. Slice: borrowed view of part of an array
    let part: &[i32] = &numbers[0..2];
    println!("Slice: {:?}", part);

    // 10. Useful basics
    let x = 10; // Rust infers i32
    let mut y = 20; // Variables are immutable unless marked mut
    y += 1;
    let decimal = x as f64; // Explicit numeric conversion
    println!("Values: {x}, {y}, {decimal}");
    println!("Size of i32: {} bytes", std::mem::size_of::<i32>());
}
