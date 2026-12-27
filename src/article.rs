use crate::{example_pcbs::ExamplePCBs, sidebar::Button};
use leptos::prelude::*;
use pulldown_cmark::{Parser, html};

/// Raw HTML in the Markdown is kept as it is.
fn markdown_to_html(markdown: &str) -> String {
    let mut out = String::new();
    html::push_html(&mut out, Parser::new(markdown));
    out
}

/// The text next to the 3D view, written in `articles/*.md`. Styled by the `prose` classes of the Tailwind typography plugin.
#[component]
pub fn Article(
    #[prop(into)] on_hide: Callback<()>,
    #[prop(into)] example: Signal<ExamplePCBs>,
) -> impl IntoView {
    view! {
        <article class="border-kicad-red bg-kicad-schematic h-full overflow-y-auto border-2 p-8">
            <div class="float-right ml-4">
                <Button on_click=on_hide>"Hide article"</Button>
            </div>

            <div
                class="prose inline-code-box prose-headings:text-kicad-red prose-h1:mb-3 prose-h2:mt-5 prose-h2:mb-2 prose-h3:mt-4 prose-h3:mb-1 prose-a:text-blue-700 prose-a:hover:text-blue-900 prose-code:before:content-none prose-code:after:content-none prose-li:marker:text-kicad-red max-w-none text-black"
                inner_html=move || markdown_to_html(example.get().article())
            />
        </article>
    }
}
