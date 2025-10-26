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
    // Remember which transactions are under dispute to not allow resolve of undisputed tx etc.
    pub under_dispute: HashMap<u32, bool>,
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
            under_dispute: HashMap::new(),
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
                if let Some(amount) = tx.amount && amount > 0.0 {
                    account.available += amount;
                    account.total += amount;
                }
                self.deposits.insert(tx.tx, tx.clone());
            }

            TransactionType::Withdrawal => {
                if let Some(amount) = tx.amount && amount > 0.0 {
                    if account.available >= amount {
                        account.available -= amount;
                        account.total -= amount;
                    }
                }
            }

            TransactionType::Dispute => {
                let disputed_tx = self.deposits.get(&tx.tx);
                if let Some(disputed_tx) = disputed_tx {
                    let under_dispute = self.under_dispute.entry(tx.tx).or_insert(false);
                    if let Some(amount) = disputed_tx.amount {
                        if disputed_tx.client == tx.client && !*under_dispute {
                            account.available -= amount;
                            account.held += amount;
                            *under_dispute = true;
                        }
                    }
                }
            }

            TransactionType::Resolve => {
                let disputed_tx = self.deposits.get(&tx.tx);
                if let Some(disputed_tx) = disputed_tx {
                    let under_dispute = self.under_dispute.entry(tx.tx).or_insert(false);
                    if let Some(amount) = disputed_tx.amount {
                        if disputed_tx.client == tx.client && *under_dispute {
                            account.held -= amount;
                            account.available += amount;
                        }
                    }
                }
            }

            TransactionType::Chargeback => {
                let disputed_tx = self.deposits.get(&tx.tx);
                if let Some(disputed_tx) = disputed_tx {
                    let under_dispute = self.under_dispute.entry(tx.tx).or_insert(false);
                    if let Some(amount) = disputed_tx.amount && *under_dispute {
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

    #[test]
    fn test_deposit_dispute_resolve() {
        let mut state = State::new();

        let txs = vec![
            Transaction { client: 4, kind: TT::Deposit, amount: Some(200.0), tx: 6 },
            Transaction { client: 4, kind: TT::Dispute, amount: None, tx: 6 },
            Transaction { client: 4, kind: TT::Resolve, amount: None, tx: 6 },
        ];
        state.apply_transactions(txs);

        let account = state.accounts.get(&4).unwrap();
        assert_eq!(account.available, 200.0);
        assert_eq!(account.total, 200.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn test_deposit_dispute_chargeback() {
        let mut state = State::new();

        let txs = vec![
            Transaction { client: 5, kind: TT::Deposit, amount: Some(300.0), tx: 7 },
            Transaction { client: 5, kind: TT::Dispute, amount: None, tx: 7 },
            Transaction { client: 5, kind: TT::Chargeback, amount: None, tx: 7 },
        ];
        state.apply_transactions(txs);

        let account = state.accounts.get(&5).unwrap();
        assert_eq!(account.available, 0.0);
        assert_eq!(account.total, 0.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(account.locked, true);
    }

    #[test]
    fn test_operations_on_locked_account() {
        let mut state = State::new();

        let txs = vec![
            Transaction { client: 6, kind: TT::Deposit, amount: Some(400.0), tx: 8 },
            Transaction { client: 6, kind: TT::Dispute, amount: None, tx: 8 },
            Transaction { client: 6, kind: TT::Chargeback, amount: None, tx: 8 },
            // Following operations should have no effect
            Transaction { client: 6, kind: TT::Deposit, amount: Some(100.0), tx: 9 },
            Transaction { client: 6, kind: TT::Withdrawal, amount: Some(50.0), tx: 10 },
        ];
        state.apply_transactions(txs);

        let account = state.accounts.get(&6).unwrap();
        assert_eq!(account.available, 0.0);
        assert_eq!(account.total, 0.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(account.locked, true);
    }

    #[test]
    fn test_dispute_nonexistent_transaction() {
        let mut state = State::new();

        let txs = vec![
            Transaction { client: 7, kind: TT::Deposit, amount: Some(150.0), tx: 11 },
            Transaction { client: 7, kind: TT::Dispute, amount: None, tx: 999 }, // Non-existent tx
        ];
        state.apply_transactions(txs);

        let account = state.accounts.get(&7).unwrap();
        assert_eq!(account.available, 150.0);
        assert_eq!(account.total, 150.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn test_resolve_non_disputed_transaction() {
        let mut state = State::new();

        let txs = vec![
            Transaction { client: 8, kind: TT::Deposit, amount: Some(250.0), tx: 12 },
            Transaction { client: 8, kind: TT::Resolve, amount: None, tx: 12 }, // Not disputed
        ];
        state.apply_transactions(txs);

        let account = state.accounts.get(&8).unwrap();
        assert_eq!(account.available, 250.0);
        assert_eq!(account.total, 250.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn test_chargeback_non_disputed_transaction() {
        let mut state = State::new();

        let txs = vec![
            Transaction { client: 9, kind: TT::Deposit, amount: Some(350.0), tx: 13 },
            Transaction { client: 9, kind: TT::Chargeback, amount: None, tx: 13 }, // Not disputed
        ];
        state.apply_transactions(txs);

        let account = state.accounts.get(&9).unwrap();
        assert_eq!(account.available, 350.0);
        assert_eq!(account.total, 350.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn test_multiple_disputes_on_same_transaction() {
        let mut state = State::new();

        let txs = vec![
            Transaction { client: 10, kind: TT::Deposit, amount: Some(500.0), tx: 14 },
            Transaction { client: 10, kind: TT::Dispute, amount: None, tx: 14 },
            Transaction { client: 10, kind: TT::Dispute, amount: None, tx: 14 }, // Duplicate dispute
        ];
        state.apply_transactions(txs);

        let account = state.accounts.get(&10).unwrap();
        assert_eq!(account.available, 0.0);
        assert_eq!(account.held, 500.0);
        assert_eq!(account.total, 500.0);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn test_resolve_after_chargeback() {
        let mut state = State::new();

        let txs = vec![
            Transaction { client: 11, kind: TT::Deposit, amount: Some(600.0), tx: 15 },
            Transaction { client: 11, kind: TT::Dispute, amount: None, tx: 15 },
            Transaction { client: 11, kind: TT::Chargeback, amount: None, tx: 15 },
            Transaction { client: 11, kind: TT::Resolve, amount: None, tx: 15 }, // Resolve after chargeback
        ];

        state.apply_transactions(txs);
        let account = state.accounts.get(&11).unwrap();
        assert_eq!(account.available, 0.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(account.total, 0.0);
        assert_eq!(account.locked, true);
    }

    #[test]
    fn test_dispute_different_client() {
        let mut state = State::new();

        let txs = vec![
            Transaction { client: 12, kind: TT::Deposit, amount: Some(700.0), tx: 16 },
            Transaction { client: 99, kind: TT::Dispute, amount: None, tx: 16 }, // Different client
        ];
        state.apply_transactions(txs);

        let account = state.accounts.get(&12).unwrap();
        assert_eq!(account.available, 700.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(account.total, 700.0);
        assert_eq!(account.locked, false);
    }

    #[test]
    fn test_negative_deposit_withdrawal() {
        let mut state = State::new();

        let txs = vec![
            Transaction { client: 13, kind: TT::Deposit, amount: Some(-100.0), tx: 17 },
            Transaction { client: 13, kind: TT::Withdrawal, amount: Some(-50.0), tx: 18 },
        ];
        state.apply_transactions(txs);

        let account = state.accounts.get(&13).unwrap();
        assert_eq!(account.available, 0.0);
        assert_eq!(account.total, 0.0);
        assert_eq!(account.held, 0.0);
        assert_eq!(account.locked, false);
    }
}
