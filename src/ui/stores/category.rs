use crate::{
    app_state::AppState,
    domain::category::{Category, CategoryName},
    repositories::category::CategoryRepository,
};

use dioxus::prelude::*;

#[derive(Clone)]
pub struct CategoryStore {
    repository: CategoryRepository,
    pub categories: Resource<sqlx::Result<Vec<Category>>>,
}

impl CategoryStore {
    pub async fn create(&mut self, name: CategoryName) -> Result<(), Box<dyn std::error::Error>> {
        let category = Category::new(name);
        self.repository.insert(&category).await?;
        self.categories.restart();
        Ok(())
    }
}

pub fn use_category_provider() {
    let repository = use_context::<AppState>().category_repository;
    let reader: CategoryRepository = repository.clone();

    let categories = use_resource(move || {
        let reader = reader.clone();
        async move { reader.get_all().await }
    });

    use_context_provider(move || CategoryStore {
        repository,
        categories,
    });
}

pub fn use_categories() -> CategoryStore {
    use_context::<CategoryStore>()
}
