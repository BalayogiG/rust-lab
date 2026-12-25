// Rust Constants - Beginner Examples
// Constants are immutable and must have an explicit data type.
// Naming convention: UPPER_CASE_WITH_UNDERSCORES.

// Constants can be declared outside functions.
const MAX_USERS: u32 = 100;
const PI: f64 = 3.14159;
const APP_NAME: &str = "Rust Demo";

// Constant expressions are evaluated at compile time.
const SECONDS_IN_HOUR: u32 = 60 * 60;

fn main() {
    println!("Maximum users: {}", MAX_USERS);
    println!("Pi: {}", PI);
    println!("Application: {}", APP_NAME);
    println!("Seconds in an hour: {}", SECONDS_IN_HOUR);

    // Constants can also be declared inside functions.
    const DAYS_IN_WEEK: u8 = 7;
    println!("Days in a week: {}", DAYS_IN_WEEK);

    // Difference between let and const:
    let mut score = 10; // A mutable variable
    println!("Initial score: {}", score);
    score = 20; // Allowed
    println!("Updated score: {}", score);

    // Common mistakes (uncomment to see compiler errors):
    // const LIMIT = 100;       // Type annotation is required.
    // const mut LIMIT: u32 = 100; // Constants cannot be mutable.
    // MAX_USERS = 200;         // Constants cannot be reassigned.
    // const VALUE: i32 = score; // Runtime variables are not allowed.
}
