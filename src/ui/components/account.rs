use crate::ui::stores::account::*;

use dioxus::prelude::*;
//
// #[component]
// pub fn CategoryCreate() -> Element {
//     let store = use_categories();
//     let mut name = use_signal(String::new);
//     let mut error = use_signal(|| None::<String>);
//     let mut saving = use_signal(|| false);
//
//     rsx! {
//         form {
//             onsubmit: move |event| {
//                 event.prevent_default();
//                 let mut store = store.clone();
//
//                 async move {
//                     if saving() {
//                         return;
//                     }
//
//                     error.set(None);
//                     let category_name = CategoryName::new(&name().into_boxed_str());
//
//                     saving.set(true);
//                     match store.create(category_name).await {
//                         Ok(()) => name.set(String::new()),
//                         Err(err) => {
//                             error
//                                 .set(
//                                     Some(
//                                         format!(
//                                             "Не удалось создать категорию. {err}",
//                                         ),
//                                     ),
//                                 )
//                         }
//                     }
//                     saving.set(false);
//                 }
//             },
//
//             label { r#for: "category-name", "Название категории" }
//             input {
//                 id: "category-name",
//                 r#type: "text",
//                 placeholder: "Например, Видеокарты",
//                 value: name(),
//                 disabled: saving(),
//                 oninput: move |event| {
//                     name.set(event.value());
//                     error.set(None);
//                 },
//             }
//             button { r#type: "submit", disabled: saving(),
//                 if saving() {
//                     "Создание…"
//                 } else {
//                     "Создать категорию"
//                 }
//             }
//             if let Some(message) = error() {
//                 p { role: "alert", "{message}" }
//             }
//         }
//     }
// }
//
#[component]
pub fn AccountList() -> Element {
    let categories = use_account().accounts;
    let mut retry = categories;
    let result = categories.read();

    rsx! {
        match &*result {
            None => rsx! {
                p { "Загрузка Аккаунтов…" }
            },
            Some(Err(err)) => rsx! {
                p { role: "alert", "Не удалось загрузить аккаунты. {err}" }
                button { r#type: "button", onclick: move |_| retry.restart(), "Повторить" }
            },
            Some(Ok(items)) if items.is_empty() => rsx! {
                p { "Аккаунтов пока нет" }
            },
            Some(Ok(items)) => rsx! {
                ul {
                    for account in items {
                        li { key: "{account.id}", "{account.name.as_str()}" }
                    }
                }
            },
        }
    }
}
