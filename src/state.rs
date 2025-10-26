use std::collections::HashMap;

use crate::{
    account::Account,
    transaction::{Transaction, TransactionType},
};

#[derive(Debug)]
pub struct State {
    pub accounts: HashMap<u16, Account>,
    // We store deposits as they may be referenced by disputes later.
    pub deposits: HashMap<u32, Transaction>,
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
            deposits: HashMap::new(),
        }
    }

    #[allow(dead_code)]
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

        if account.locked {
            return; // No operations allowed on locked accounts
        }

        match tx.kind {
            TransactionType::Deposit => {
                if let Some(amount) = tx.amount {
                    account.available += amount;
                    account.total += amount;
                }
                self.deposits.insert(tx.tx, tx.clone());
            }

            TransactionType::Withdrawal => {
                if let Some(amount) = tx.amount {
                    if account.available >= amount {
                        account.available -= amount;
                        account.total -= amount;
                    }
                }
            }

            TransactionType::Dispute => {
                let disputed_tx = self.deposits.get(&tx.tx);
                if let Some(disputed_tx) = disputed_tx {
                    if let Some(amount) = disputed_tx.amount {
                        if disputed_tx.client == tx.client {
                            account.available -= amount;
                            account.held += amount;
                        }
                    }
                }
            }

            TransactionType::Resolve => {
                let disputed_tx = self.deposits.get(&tx.tx);
                if let Some(disputed_tx) = disputed_tx {
                    if let Some(amount) = disputed_tx.amount {
                        if disputed_tx.client == tx.client {
                            account.held -= amount;
                            account.available += amount;
                        }
                    }
                }
            }

            TransactionType::Chargeback => {
                let disputed_tx = self.deposits.get(&tx.tx);
                if let Some(disputed_tx) = disputed_tx {
                    if let Some(amount) = disputed_tx.amount {
                        if disputed_tx.client == tx.client {
                            account.held -= amount;
                            account.total -= amount;
                            account.locked = true;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::state::State;
    use crate::transaction::{Transaction, TransactionType as TT};

    #[test]
    fn test_deposit_and_withdrawal() {
        let mut state = State::new();

        let txs = vec![
            Transaction { client: 1, kind: TT::Deposit, amount: Some(100.0), tx: 1 },
            Transaction { client: 1, kind: TT::Withdrawal, amount: Some(40.0), tx: 2 },
        ];
        state.apply_transactions(txs);

        let account = state.accounts.get(&1).unwrap();
        assert_eq!(account.available, 60.0);
        assert_eq!(account.total, 60.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn test_withdrawal_exceeding_available() {
        let mut state = State::new();

        let txs = vec![
            Transaction { client: 2, kind: TT::Deposit, amount: Some(50.0), tx: 3 },
            Transaction { client: 2, kind: TT::Withdrawal, amount: Some(100.0), tx: 4 },
        ];
        state.apply_transactions(txs);

        let account = state.accounts.get(&2).unwrap();
        assert_eq!(account.available, 50.0);
        assert_eq!(account.total, 50.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn test_withdrawal_from_nonexistent_account() {
        let mut state = State::new();

        let tx = Transaction { client: 3, kind: TT::Withdrawal, amount: Some(30.0), tx: 5 };
        state.apply_transaction(tx);

        let account = state.accounts.get(&3).unwrap();
        assert_eq!(account.available, 0.0);
        assert_eq!(account.total, 0.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(account.locked, false);
    }
}
