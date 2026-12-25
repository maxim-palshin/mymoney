mod app;
mod app_state;
mod domain;
mod repositories;
mod ui;

use app::App;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    App::new().run().await?;
    Ok(())
}
