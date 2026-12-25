use crate::{app_state::AppState, ui::{components::{account::*, category::*}, stores::{account::use_account_provider, category::*}}};

use dioxus::prelude::*;

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

pub fn start_ui(app: AppState) {
    dioxus::LaunchBuilder::new().with_context(app).launch(UiApp);
}

#[component]
fn UiApp() -> Element {
    use_category_provider();
    use_account_provider();

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        main {
            h1 { "Категории" }
            CategoryCreate {}
            br {}
            CategoryList {}
            br {}
            AccountList {}
        }
    }
}
