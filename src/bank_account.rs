#[derive(Debug)]
pub struct BankAccount {
    balance: f64,
}

impl BankAccount {
    /// creates a new bank account with the given initial balance
    pub fn new(initial_balance: f64) -> BankAccount {
        BankAccount {
            balance: if initial_balance >= 0.0 { initial_balance } else { 0.0 },
        }
    }

    /// deposits the given amount. negative amounts are ignored
    pub fn deposit(&mut self, amount: f64) {
        if amount > 0.0 {
            self.balance += amount;
        }
    }

    /// withdraws the given amount if possible
    /// does nothing if amount is negative or exceeds current balance.
    pub fn withdraw(&mut self, amount: f64) {
        if amount > 0.0 && amount <= self.balance {
            self.balance -= amount;
        }
    }

    /// returns the current balance.
    pub fn balance(&self) -> f64 {
        self.balance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-10;

    #[test]
    fn test_new_account_normal() {
        let acc = BankAccount::new(100.0);
        assert!((acc.balance() - 100.0).abs() < EPS);
    }

    #[test]
    fn test_new_account_zero() {
        let acc = BankAccount::new(0.0);
        assert!((acc.balance() - 0.0).abs() < EPS);
    }

    #[test]
    fn test_new_account_negative_becomes_zero() {
        let acc = BankAccount::new(-50.0);
        assert!((acc.balance() - 0.0).abs() < EPS);
    }

    #[test]
    fn test_deposit_positive() {
        let mut acc = BankAccount::new(200.0);
        acc.deposit(50.0);
        assert!((acc.balance() - 250.0).abs() < EPS);
    }

    #[test]
    fn test_deposit_negative_ignored() {
        let mut acc = BankAccount::new(100.0);
        acc.deposit(-30.0);
        assert!((acc.balance() - 100.0).abs() < EPS);
    }

    #[test]
    fn test_withdraw_success() {
        let mut acc = BankAccount::new(500.0);
        acc.withdraw(180.0);
        assert!((acc.balance() - 320.0).abs() < EPS);
    }

    #[test]
    fn test_withdraw_too_much_ignored() {
        let mut acc = BankAccount::new(150.0);
        acc.withdraw(200.0);
        assert!((acc.balance() - 150.0).abs() < EPS);
    }

    #[test]
    fn test_withdraw_negative_ignored() {
        let mut acc = BankAccount::new(300.0);
        acc.withdraw(-100.0);
        assert!((acc.balance() - 300.0).abs() < EPS);
    }

    #[test]
    fn test_withdraw_exactly_balance() {
        let mut acc = BankAccount::new(75.50);
        acc.withdraw(75.50);
        assert!((acc.balance() - 0.0).abs() < EPS);
    }
}