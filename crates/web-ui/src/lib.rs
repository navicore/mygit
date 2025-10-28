//! Leptos web UI for MyGit
//!
//! Provides repository browsing, user management UI, and more

use leptos::prelude::*;
use leptos_meta::{provide_meta_context, Stylesheet, Title};
use leptos_router::{
    components::{Route, Router, Routes},
    StaticSegment,
};

pub mod components;
pub mod pages;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();

    view! {
        <Stylesheet id="leptos" href="/pkg/web-ui.css"/>
        <Title text="MyGit"/>

        <Router>
            <main>
                <Routes fallback=|| "Not found.">
                    <Route path=StaticSegment("") view=pages::Home/>
                </Routes>
            </main>
        </Router>
    }
}
