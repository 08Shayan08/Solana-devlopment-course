// ===============================
// Lesson 2: Structs, Enums & Match
// ===============================
//
// In Solana, instructions are represented as enums
// and accounts are often modeled as structs.
// We use `match` to process instructions safely.
//
// Topics in this lesson:
// 1. Structs with methods (impl)
// 2. Enums for program instructions
// 3. Pattern matching with `match`

#[derive(Debug)]
struct UserAccount {
    name: String,
    balance: u64,
}

impl UserAccount {
    fn deposit(&mut self, amount: u64) {
        self.balance += amount;
    }

    fn withdraw(&mut self, amount: u64) {
        if self.balance >= amount {
            self.balance -= amount;
        } else {
            println!("Insufficient funds!");
        }
    
    }
}

#[derive(Debug)]
enum ProgramInstruction {
    Deposit(u64),   // deposit amount
    Withdraw(u64),  // withdraw amount
    CloseAccount,   // no data
    CheckBalance
}

fn process_instruction(user: &mut UserAccount, instruction: ProgramInstruction) {
    match instruction {
        ProgramInstruction::Deposit(amount) => {
            user.deposit(amount);
        }
        ProgramInstruction::Withdraw(amount) => {
            user.withdraw(amount);
        }
        ProgramInstruction::CloseAccount => {
            println!("Closing account for {}", user.name);
        }
        ProgramInstruction::CheckBalance(user) =>{
            user.balance
        }
    }
}

fn main() {
    // Example run
    let mut user = UserAccount {
        name: "shayan".to_string(),
        balance: 100,
    };

    println!("Initial: {:?}", user);

    process_instruction(&mut user, ProgramInstruction::Deposit(50));
    println!("After deposit: {:?}", user);

    process_instruction(&mut user, ProgramInstruction::Withdraw(30));
    println!("After withdraw: {:?}", user);
    process_instruction(&mut user, ProgramInstruction::CheckBalance(user));
    println!("the balnce of the user is {}", user.balance);

    process_instruction(&mut user, ProgramInstruction::CloseAccount);
    println!("Final state: {:?}", user);
}

// ===============================
// 🚀 TODO (Exercises)
// ===============================
//
// 1. Add a new instruction to the enum: `CheckBalance`.
//    - It should just print the user’s balance.
// 2. Update `process_instruction` to handle this new instruction.
// 3. In `main`, call `process_instruction` with `CheckBalance`.
// 4. Question: In `ProgramInstruction::Deposit(50)`
//    - what role does the `50` play?
//    - how does Rust make sure it matches the right enum variant?
//
// ===============================
