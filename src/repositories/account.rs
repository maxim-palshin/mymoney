use crate::domain::account::*;
use sqlx::SqlitePool;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
struct AccountRow {
    id: Uuid,
    name: String,
}

impl From<AccountRow> for Account {
    fn from(row: AccountRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
        }
    }
}

#[derive(Clone)]
pub struct AccountRepository {
    pool: SqlitePool,
}

impl AccountRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn get_all(&self) -> sqlx::Result<Vec<Account>> {
        let rows = sqlx::query_as::<_, AccountRow>("SELECT id, name FROM accounts")
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(Account::from).collect())
    }

    pub async fn insert(&self, acc: &Account) -> sqlx::Result<()> {
        sqlx::query("INSERT INTO categories (id, name) VALUES (?, ?)")
            .bind(acc.id)
            .bind(acc.name.as_str())
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}
