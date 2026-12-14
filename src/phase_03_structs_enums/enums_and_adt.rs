//! Lesson 3.2: Enums & Algebraic Data Types (ADTs)
//!
//! Key takeaways:
//! 1. Unlike C/Java enums (which are just named integers), Rust `enum`s are **sum types**:
//!    each variant can hold different types and amounts of data.
//! 2. Enums can have `impl` blocks with methods, just like structs.
//! 3. `match` destructures enum variants safely and exhaustively—if you add a new
//!    variant later, the compiler shows every `match` that needs updating.

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    /// Unit variant (no data)
    Quit,
    /// Tuple variant (unnamed fields)
    Move { x: i32, y: i32 },
    /// Tuple variant with a `String`
    Echo(String),
    /// Struct-like variant (named fields)
    ChangeColor { r: u8, g: u8, b: u8 },
}

impl Command {
    /// Executes/describes the command by destructuring every variant exhaustively.
    pub fn describe(&self) -> String {
        match self {
            Self::Quit => String::from("Shutting down"),
            Self::Move { x, y } => format!("Moving to ({x}, {y})"),
            Self::Echo(text) => format!("Echoing: '{text}'"),
            Self::ChangeColor { r, g, b } => format!("Color -> rgb({r}, {g}, {b})"),
        }
    }
}

pub fn run() {
    println!("\n--- 3.2 Enums & Algebraic Data Types ---");

    let commands = [
        Command::Move { x: 10, y: -5 },
        Command::Echo(String::from("Hello, ADTs!")),
        Command::ChangeColor { r: 255, g: 128, b: 0 },
        Command::Quit,
    ];

    for cmd in &commands {
        println!("  {}", cmd.describe());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn describes_all_command_variants() {
        assert_eq!(Command::Quit.describe(), "Shutting down");
        assert_eq!(Command::Move { x: 1, y: 2 }.describe(), "Moving to (1, 2)");
        assert_eq!(
            Command::Echo(String::from("hi")).describe(),
            "Echoing: 'hi'"
        );
        assert_eq!(
            Command::ChangeColor { r: 1, g: 2, b: 3 }.describe(),
            "Color -> rgb(1, 2, 3)"
        );
    }
}
