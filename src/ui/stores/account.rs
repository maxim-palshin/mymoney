use crate::{app_state::AppState, domain::account::*, repositories::account::*};

use dioxus::prelude::*;
#[derive(Clone)]
pub struct AccountStore {
    repository: AccountRepository,
    pub accounts: Resource<sqlx::Result<Vec<Account>>>,
}

impl AccountStore {
    pub async fn create(&mut self, name: String) -> Result<(), Box<dyn std::error::Error>> {
        self.repository.insert(&Account::new(&name)).await?;
        self.accounts.restart();
        Ok(())
    }
}

pub fn use_account_provider() {
    let repository = use_context::<AppState>().account_repository;
    let reader: AccountRepository = repository.clone();

    let accounts = use_resource(move || {
        let reader = reader.clone();
        async move { reader.get_all().await }
    });

    use_context_provider(move || AccountStore {
        repository,
        accounts,
    });
}

pub fn use_account() -> AccountStore {
    use_context::<AccountStore>()
}
