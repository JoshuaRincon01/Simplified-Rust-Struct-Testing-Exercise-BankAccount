mod bank_account;
use bank_account::BankAccount;

fn main() {
    println!("=== Bank Account Demo ===\n");

    let mut account = BankAccount::new(500.75);
    println!("New account created with balance: ${:.2}", account.balance());

    account.deposit(200.0);
    println!("After deposit $200   → balance: ${:.2}", account.balance());

    account.withdraw(150.25);
    println!("After withdraw $150.25 → balance: ${:.2}", account.balance());

    account.withdraw(1000.0);
    println!("Trying to withdraw $1000 (too much) → balance: ${:.2}", account.balance());

    account.deposit(-50.0);
    println!("Trying negative deposit → balance unchanged: ${:.2}", account.balance());

    println!("\nFinal balance: ${:.2}", account.balance());
}