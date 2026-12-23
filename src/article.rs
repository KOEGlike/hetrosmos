use crate::sidebar::Button;
use leptos::prelude::*;

/// The text next to the 3D view. The classes style plain `h1`, `h2`, `p`, `ul` and `code` elements.
#[component]
pub fn Article(#[prop(into)] on_hide: Callback<()>) -> impl IntoView {
    view! {
        <article class="border-kicad-red bg-kicad-beige [&_h1]:text-kicad-red [&_h2]:text-kicad-red h-full overflow-y-auto border-2 p-8 leading-relaxed [&_code]:font-mono [&_h1]:mb-6 [&_h1]:text-3xl [&_h1]:font-bold [&_h2]:mt-8 [&_h2]:mb-3 [&_h2]:text-xl [&_h2]:font-bold [&_p]:mb-4 [&_ul]:mb-4 [&_ul]:list-disc [&_ul]:pl-6">
            <div class="float-right ml-4">
                <Button on_click=on_hide>"Hide article"</Button>
            </div>
            <h1>"Article title"</h1>
            <p>"Placeholder: write the introduction here."</p>
            <h2>"First section"</h2>
            <p>"Placeholder: write the first section here."</p>
        </article>
    }
}
