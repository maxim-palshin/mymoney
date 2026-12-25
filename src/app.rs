use crate::{app_state::*, ui::ui::start_ui};
use sqlx::SqlitePool;

pub struct App {}
impl App {
    pub fn new() -> Self {
        Self {}
    }

    pub async fn run(self) -> Result<(), Box<dyn std::error::Error>> {
        let pool = SqlitePool::connect("sqlite::memory:").await?;
        sqlx::migrate!("./migrations").run(&pool).await?;

        let app_state = AppState::new(pool);
        start_ui(app_state);
        Ok(())
    }
}
