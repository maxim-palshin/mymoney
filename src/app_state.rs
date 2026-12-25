use crate::repositories::{account::AccountRepository, category::CategoryRepository};
use sqlx::SqlitePool;

#[derive(Clone)]
pub struct AppState {
    pub category_repository: CategoryRepository,
    pub account_repository: AccountRepository,
}

impl AppState {
    pub fn new(pool: SqlitePool) -> Self {
        Self {
            category_repository: CategoryRepository::new(pool.clone()),
            account_repository: AccountRepository::new(pool),
        }
    }
}
