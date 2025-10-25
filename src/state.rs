use std::collections::HashMap;

use crate::{
    account::Account,
    transaction::{Transaction, TransactionType},
};

#[derive(Debug)]
pub struct State {
    pub accounts: HashMap<u16, Account>,
}

impl State {
    pub fn print_csv(&self) {
        println!("client, available, held, total, locked");
        for account in self.accounts.values() {
            println!(
                "{}, {:.4}, {:.4}, {:.4}, {}",
                account.client, account.available, account.held, account.total, account.locked
            );
        }
    }

    pub fn new() -> Self {
        State {
            accounts: HashMap::new(),
        }
    }

    pub fn apply_transactions(&mut self, transactions: Vec<Transaction>) {
        for tx in transactions {
            self.apply_transaction(tx);
        }
    }

    pub fn apply_transaction(&mut self, tx: Transaction) {
        let account = self.accounts.entry(tx.client).or_insert(Account {
            client: tx.client,
            available: 0.0,
            held: 0.0,
            total: 0.0,
            locked: false,
        });

        match tx.kind {
            TransactionType::Deposit => {
                if let Some(amount) = tx.amount {
                    account.available += amount;
                    account.total += amount;
                }
            }

            TransactionType::Withdrawal => {
                if let Some(amount) = tx.amount {
                    if account.available >= amount {
                        account.available -= amount;
                        account.total -= amount;
                    }
                }
            }

            _ => {
                // TODO: other transaction types (Dispute, Resolve, Chargeback)
            }
        }
    }
}
