use crate::domain::category::*;
use sqlx::SqlitePool;
use uuid::Uuid;

#[derive(Debug, sqlx::FromRow)]
struct CategoryRow {
    id: Uuid,
    name: String,
}

impl From<CategoryRow> for Category {
    fn from(row: CategoryRow) -> Self {
        Self {
            id: CategoryId(row.id),
            name: CategoryName(row.name),
        }
    }
}

#[derive(Clone)]
pub struct CategoryRepository {
    pool: SqlitePool,
}

impl CategoryRepository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn get_all(&self) -> sqlx::Result<Vec<Category>> {
        let rows = sqlx::query_as::<_, CategoryRow>("SELECT id, name FROM categories")
            .fetch_all(&self.pool)
            .await?;

        Ok(rows.into_iter().map(Category::from).collect())
    }

    pub async fn insert(&self, cat: &Category) -> sqlx::Result<()> {
        sqlx::query("INSERT INTO categories (id, name) VALUES (?, ?)")
            .bind(cat.id.0)
            .bind(cat.name.0.as_str())
            .execute(&self.pool)
            .await?;

        Ok(())
    }
}
