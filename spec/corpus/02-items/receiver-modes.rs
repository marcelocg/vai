pub struct Account {
    owner: String,
    balance: i64,
}

impl Account {
    pub fn open(owner: String) -> Account {
        Account { owner, balance: 0 }
    }

    pub fn balance(&self) -> i64 {
        self.balance
    }

    pub fn deposit(&mut self, amount: i64) {
        self.balance += amount;
    }

    pub fn into_owner(self) -> String {
        self.owner
    }

    pub fn with_bonus(mut self, amount: i64) -> Account {
        self.balance += amount;
        self
    }
}
