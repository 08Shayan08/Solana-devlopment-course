// 001-lesson-rust-basics.rs
// Welcome to Rust for Solana Development!

// ===============================
// 1. Basic Syntax
// In Python: x = 5
// In Rust: variables must be inside a function or defined as const/static
// ===============================

// 2. Variables and Mutability (we’ll show inside main)


// 3. Data Types (important for Solana)
// - i8, i16, i32, i64, i128: Signed integers
// - u8, u16, u32, u64, u128: Unsigned integers (common in Solana)
// - f32, f64: Floating point numbers
// - bool: Boolean
// - char: Single Unicode character
// - Tuple: Fixed-size collection of values of different types
// - Array: Fixed-size collection of values of the same type

// ===============================
// 4. Ownership and Borrowing (Key Rust concept for Solana)
// ===============================
fn ownership_example() {
    let s = String::from("hello");  // s owns the string
    takes_ownership(s);
    // println!("{}", s);  // ❌ This would cause an error - s was moved
    
    let x = 5;
    makes_copy(x);
    println!("x is still valid: {}", x);  // i32 has Copy trait
}

fn takes_ownership(some_string: String) {
    println!("{}", some_string);
}  // some_string goes out of scope and is dropped

fn makes_copy(some_integer: i32) {
    println!("{}", some_integer);
}

// ===============================
// 5. Structs (Similar to Python classes but more lightweight)
// Important for defining Solana program accounts
// ===============================
#[derive(Debug)]
struct UserAccount {
    username: String,
    balance: u64,  // u64 is commonly used in Solana for token amounts
    is_active: bool,
}

// ===============================
// 6. Enums (Very important for Solana program instructions)
// ===============================
#[derive(Debug)]
enum ProgramInstruction {
    InitializeAccount,
    Transfer { amount: u64 },
    CloseAccount,
}

// ===============================
// 7. Match expressions
// (Like Python's match in 3.10+ but more powerful)
// ===============================
fn process_instruction(instruction: ProgramInstruction) {
    match instruction {
        ProgramInstruction::InitializeAccount => {
            println!("Initializing account");
        }
        ProgramInstruction::Transfer { amount } => {
            println!("Transferring {} tokens", amount);
        }
        ProgramInstruction::CloseAccount => {
            println!("Closing account");
        }
    }
}

// ===============================
// main function: where execution starts
// ===============================
fn main() {
    println!("Welcome to Rust for Solana!");

    // 1. Basic Syntax
    let x = 5;  // Rust is statically typed and requires semicolons
    println!("x = {}", x);

    // 2. Variables and Mutability
    let immutable = 5;      
    let mut mutable = 10;   
    mutable = 15;           
    println!("immutable = {}, mutable = {}", immutable, mutable);

    // Ownership demo
    ownership_example();

    // Create a new user account
    let user = UserAccount {
        username: String::from("shayan"),
        balance: 1000,
        is_active: true,
    };
    
    println!("User {} has {} tokens", user.username, user.balance);
    
    // Process different instructions
    let transfer = ProgramInstruction::Transfer { amount: 100 };
    process_instruction(transfer);
    
    let initialize = ProgramInstruction::InitializeAccount;
    process_instruction(initialize);
}
