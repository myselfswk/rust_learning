//! Lesson 1.3: Control Flow (`if`/`else`, `loop`, `while`, `for`)
//!
//! Key takeaways:
//! 1. `if` conditions **must** be `bool` (no truthy/falsy integers like `if 1` in C/JS).
//! 2. `if`/`else` is an **expression**, so it replaces the ternary operator (`cond ? a : b`).
//! 3. Rust has three loop kinds:
//!    - `loop`: infinite loop until `break` (can even return a value via `break value;`).
//!    - `while`: condition-based loop.
//!    - `for`: the safest, most idiomatic loop for ranges (`1..5`, `1..=5`) and collections.

pub fn run() {
    println!("\n--- 1.3 Control Flow (if/else & loops) ---");

    // 1. Standard if / else if / else (no parentheses needed around condition)
    let temperature = 24;
    if temperature > 30 {
        println!("Weather: Hot");
    } else if temperature >= 18 {
        println!("Weather: Pleasant");
    } else {
        println!("Weather: Cold");
    }

    // 2. `if` as an expression (Rust has no `? :` ternary operator because `if` does it)
    let is_member = true;
    let ticket_price = if is_member { 10 } else { 20 };
    println!("Ticket price: ${ticket_price}");
    println!("Score 85 -> grade {}", classify_score(85));

    // 3. `loop`: infinite loop that can return a value on `break`
    let mut counter = 0;
    let doubled_at_five = loop {
        counter += 1;
        if counter == 5 {
            break counter * 2; // Breaks out of `loop` AND yields 10
        }
    };
    println!("`loop` returned: {doubled_at_five}");

    // 4. Loop labels: break or continue an outer loop cleanly
    'outer: for x in 1..=3 {
        for y in 1..=3 {
            if x * y == 4 {
                println!("Found x*y == 4 at ({x}, {y}); breaking 'outer");
                break 'outer;
            }
        }
    }

    // 5. `while` loop: runs while condition is true
    let mut countdown = 3;
    print!("Countdown: ");
    while countdown > 0 {
        print!("{countdown}... ");
        countdown -= 1;
    }
    println!("Go!");

    // 6. `for` loop with ranges and collections
    // `1..4`  is exclusive: 1, 2, 3
    // `1..=4` is inclusive: 1, 2, 3, 4
    let sum_inclusive: i32 = (1..=4).sum();
    println!("Sum of 1..=4: {sum_inclusive}");

    let languages = ["Rust", "Go", "Python"];
    for (index, lang) in languages.iter().enumerate() {
        println!("  [{index}] {lang}");
    }
}

/// Classifies a numeric score into a letter grade using `if / else if / else`.
pub fn classify_score(score: u8) -> &'static str {
    if score >= 90 {
        "A"
    } else if score >= 80 {
        "B"
    } else if score >= 70 {
        "C"
    } else if score >= 60 {
        "D"
    } else {
        "F"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_scores_correctly() {
        assert_eq!(classify_score(95), "A");
        assert_eq!(classify_score(82), "B");
        assert_eq!(classify_score(70), "C");
        assert_eq!(classify_score(65), "D");
        assert_eq!(classify_score(40), "F");
    }
}
