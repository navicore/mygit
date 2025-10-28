//! Page components

use leptos::prelude::*;

#[component]
pub fn Home() -> impl IntoView {
    view! {
        <div class="container">
            <h1>"MyGit"</h1>
            <p>"Self-hosted Git platform built with Rust and Leptos"</p>
        </div>
    }
}
