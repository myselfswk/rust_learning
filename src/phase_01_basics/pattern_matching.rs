//! Lesson 1.4: Pattern Matching (`match`, Guards, `if let`, `while let`)
//!
//! Key takeaways:
//! 1. Rust does **not** have `switch`. Instead, it has **`match`**, which is far more powerful.
//! 2. `match` is **exhaustive**: the compiler forces you to handle every possible case.
//! 3. `match` arms do **not** fall through (no `break;` needed at the end of each arm).
//! 4. Use `if let` when you only care about one pattern and want to ignore the rest.

pub fn run() {
    println!("\n--- 1.4 Pattern Matching (Rust's `switch`) ---");

    // 1. Basic `match` with literals, OR patterns (`|`), ranges (`..=`), and wildcard (`_`)
    for code in [200, 201, 404, 503, 418] {
        println!("HTTP {code} -> {}", describe_http_status(code));
    }

    // 2. `match` with bindings (`@`) and guards (`if`)
    let number = 14;
    let description = match number {
        n if n < 0 => format!("{n} is negative"),
        0 => String::from("zero"),
        n @ 1..=10 => format!("{n} is a small positive number (1..=10)"),
        n if n % 2 == 0 => format!("{n} is an even number > 10"),
        n => format!("{n} is an odd number > 10"),
    };
    println!("Match guard result: {description}");

    // 3. `if let`: concise alternative to `match` when you only care about one variant
    let maybe_port: Option<u16> = Some(8080);
    if let Some(port) = maybe_port {
        println!("Server listening on port {port}");
    }

    // 4. `while let`: loop as long as a pattern keeps matching
    let mut stack = vec![10, 20, 30];
    print!("Popping stack with `while let`: ");
    while let Some(top) = stack.pop() {
        print!("{top} ");
    }
    println!();
}

/// Demonstrates `match` as an expression with OR patterns, inclusive ranges, and `_`.
pub fn describe_http_status(code: u16) -> &'static str {
    match code {
        200 | 201 => "Success",
        301 | 302 => "Redirect",
        400..=499 => "Client Error",
        500..=599 => "Server Error",
        _ => "Unknown Status",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_http_codes() {
        assert_eq!(describe_http_status(200), "Success");
        assert_eq!(describe_http_status(201), "Success");
        assert_eq!(describe_http_status(404), "Client Error");
        assert_eq!(describe_http_status(500), "Server Error");
        assert_eq!(describe_http_status(999), "Unknown Status");
    }
}
