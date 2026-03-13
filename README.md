# Bank Account in Rust

A simple Rust exercise demonstrating structs, methods, mutable references, and unit testing.

This project implements a `BankAccount` struct with basic banking operations (deposit, withdraw, check balance) while enforcing rules like no negative deposits, no overdrafts, and handling invalid inputs.

## Features

- Private `balance` field 
- Constructor: `BankAccount::new(initial_balance: f64)`
- Methods:
  - `deposit(&mut self, amount: f64)` — ignores negative amounts
  - `withdraw(&mut self, amount: f64)` — ignores negative amounts or insufficient funds
  - `balance(&self) -> f64` — returns current balance
