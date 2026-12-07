pub struct Account {
    pub owner: String,
    pub(crate) id: u64,
    balance: i64,
}

impl Account {
    pub fn open(owner: String) -> Account {
        Account {
            owner,
            id: 1,
            balance: 0,
        }
    }

    pub fn balance(&self) -> i64 {
        self.balance
    }
}

mod audit {
    pub(super) fn check(account: &super::Account) -> bool {
        account.id > 0
    }
}

pub fn is_valid(account: &Account) -> bool {
    audit::check(account)
}
