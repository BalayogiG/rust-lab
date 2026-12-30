// Rust Control Flow - Beginner Examples
// Run: rustc rust_control_flow.rs && ./rust_control_flow

fn main() {
    // 1. if, else if, else
    // Conditions must be Boolean. Parentheses are not required.
    let number = 10;
    if number > 0 {
        println!("Positive");
    } else if number == 0 {
        println!("Zero");
    } else {
        println!("Negative");
    }

    // 2. if as an expression
    // Both branches must return the same type.
    let result = if number % 2 == 0 { "Even" } else { "Odd" };
    println!("{result}");

    // 3. match - compare a value against patterns.
    // All possible cases must be covered; _ matches remaining values.
    let day = 2;
    match day {
        1 => println!("Monday"),
        2 => println!("Tuesday"),
        3..=5 => println!("Other weekday"),
        6 | 7 => println!("Weekend"),
        _ => println!("Invalid day"),
    }

    // 4. loop - repeats until break is executed.
    // A loop can also return a value using break.
    let mut count = 0;
    let result = loop {
        count += 1;
        if count == 3 {
            break count;
        }
    };
    println!("Loop result: {result}");

    // 5. while - repeats while a condition is true.
    let mut count = 3;
    while count > 0 {
        println!("Countdown: {count}");
        count -= 1;
    }

    // 6. for - iterate over a range or collection.
    // 1..4 excludes 4; 1..=4 includes 4.
    for i in 1..=4 {
        println!("Number: {i}");
    }
    for fruit in ["Apple", "Mango", "Banana"] {
        println!("Fruit: {fruit}");
    }

    // 7. break and continue
    // break exits the loop; continue skips the current iteration.
    for i in 1..=10 {
        if i == 3 {
            continue;
        }
        if i == 6 {
            break;
        }
        println!("Value: {i}");
    }

    // 8. if let - matches a pattern and binds variables.
    // Useful for working with Option and Result types.
    let number = Some(10);

    if let Some(value) = number {
        println!("Value: {}", value);
    }
}
