use crate::{example_pcbs::ExamplePCBs, sidebar::Button};
use leptos::prelude::*;
use pulldown_cmark::{Parser, html};

/// Raw HTML in the Markdown is kept as it is.
fn markdown_to_html(markdown: &str) -> String {
    let mut out = String::new();
    html::push_html(&mut out, Parser::new(markdown));
    out
}

/// The text next to the 3D view, written in `articles/*.md`. The classes style plain `h1`, `h2`, `p`, `ul` and `code` elements.
#[component]
pub fn Article(
    #[prop(into)] on_hide: Callback<()>,
    #[prop(into)] example: Signal<ExamplePCBs>,
) -> impl IntoView {
    view! {
        <article class="border-kicad-red bg-kicad-schematic [&_h1]:text-kicad-red [&_h2]:text-kicad-red h-full overflow-y-auto border-2 p-8 leading-relaxed [&_a]:text-blue-700 [&_a]:underline [&_a:hover]:text-blue-900 [&_code]:font-mono [&_h1]:mb-6 [&_h1]:text-3xl [&_h1]:font-bold [&_h2]:mt-8 [&_h2]:mb-3 [&_h2]:text-xl [&_h2]:font-bold [&_p]:mb-4 [&_ul]:mb-4 [&_ul]:list-disc [&_ul]:pl-6">
            <div class="float-right ml-4">
                <Button on_click=on_hide>"Hide article"</Button>
            </div>

            <div inner_html=move || markdown_to_html(example.get().article()) />
        </article>
    }
}
