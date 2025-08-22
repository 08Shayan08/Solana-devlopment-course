// 002-exercise-token-account.rs

#[derive(Debug)]
struct TokenAccount {
    owner: String,
    balance: u64,
}
fn deposit(account: &mut UserAccount, amount: u64) {
    account.balance += amount;
}
fn withdraw(account: &mut UserAccount, amount: u64) {
    account.balance -= amount;
}



fn main() {
    // TODO: Create a TokenAccount for yourself with balance 100
    let mut user = TokenAccount {
        owner: String::from("shayan"),
        balance: 100,
    };
    // TODO: Print it out with println!
    println!("User {} has {} tokens", user.owner, user.balance);
    // TODO: Transfer 10 tokens to another user
    deposit(&mut user, 50);;
    println!("User {} has {} tokens", user.owner, user.balance);
}
