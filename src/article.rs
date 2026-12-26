use crate::sidebar::Button;
use leptos::prelude::*;

/// The text next to the 3D view. The classes style plain `h1`, `h2`, `p`, `ul` and `code` elements.
#[component]
pub fn Article(#[prop(into)] on_hide: Callback<()>) -> impl IntoView {
    view! {
        <article class="border-kicad-red bg-kicad-schematic [&_h1]:text-kicad-red [&_h2]:text-kicad-red h-full overflow-y-auto border-2 p-8 leading-relaxed [&_a]:text-blue-700 [&_a]:underline [&_a:hover]:text-blue-900 [&_code]:font-mono [&_h1]:mb-6 [&_h1]:text-3xl [&_h1]:font-bold [&_h2]:mt-8 [&_h2]:mb-3 [&_h2]:text-xl [&_h2]:font-bold [&_p]:mb-4 [&_ul]:mb-4 [&_ul]:list-disc [&_ul]:pl-6">
            <div class="float-right ml-4">
                <Button on_click=on_hide>"Hide article"</Button>
            </div>

            <h1>"HETROSMOS: Traveling Electromagnetic Wave Sim"</h1>
            <p>
                "In this lil explorable you'll learn about how electromagnetic waves travel in transmission lines, how they are affected by junctions and what the hell impedance is"
            </p>

            <h2>"What do all these words mean???"</h2>
            <ul>
                {
                    let meanings = [
                        [
                            "electromagnetic waves",
                            "a lot of things fall into the category of EM waves, like light, radio waves, x-rays, etc., but what's most important to us is that electrical signals travel as EM waves",
                        ],
                        [
                            "transmission line",
                            "a pair of \"positive\" and \"negative\" wires, which guide the EM wave/electricity",
                        ],
                        [
                            "impedance",
                            "the load which a wave \"sees\", before the information about what's at the other end (for example a load) reaches it",
                        ],
                        ["junction", "a point where multiple transmission lines meet"],
                    ];
                    meanings
                        .into_iter()
                        .map(|[w, m]| {

                            view! {
                                <li>
                                    <b>
                                        <i>{w}</i>
                                    </b>
                                    " - "
                                    {m}
                                </li>
                            }
                        })
                        .collect_view()
                }
            </ul>

            <h2>"What am I looking at????"</h2>
            <p>
                "The green box is a PCB(Printed Circuit Board), and the transmission lines in our case are pairs of traces (top and bottom) on the PCB"
            </p>
            <p>
                "Each junction/node can be one of three things:"
                <ul>
                    {
                        let meanings = [
                            [
                                "nothing",
                                "this does not connect the top and bottom trace on the PCB",
                            ],
                            [
                                "resistor to negative/GND",
                                "this connects the top and bottom part of the junction with a resistor/load",
                            ],
                            [
                                "source",
                                "this is where our electricity comes from, think of it like a battery",
                            ],
                        ];
                        meanings
                            .into_iter()
                            .map(|[w, m]| {

                                view! {
                                    <li>
                                        <b>
                                            <i>{w}</i>
                                        </b>
                                        " - "
                                        {m}
                                    </li>
                                }
                            })
                            .collect_view()
                    }
                </ul>
            </p>
            <p>
                "You can drag the nodes around, select them with Ctrl + Left click, connect two selected nodes together, and edit their properties in the left panel"
            </p>

            <h2>"Press Play!"</h2>
            <p>
                "When the wave hits the first junction, we can see part of it goes through to the other branches, but part of it gets reflected back. This is because of "
                <b>
                    <i>"IMPEDANCE MISMATCH"</i>
                </b> "."
            </p>
            <p>
                "Each transmission line has an impedance, which can be varied by changing the conductor spacing and size. Even a lossless transmission line has an impedance."
            </p>
            <p>
                "If two traces have the same impedance, the wave doesn't reflect and just passes through the node. But if there is a mismatch, part of the wave reflects back."
            </p>
            <p>
                "If you have already selected the three traces in this junction, you may have noticed that all three have the same impedance (50 ohms). But then why do the waves reflect back if the impedances are the same?
                Well, from the wave's point of view, they aren't. The wave comes from a 50 ohm trace, and \"sees\" two 50 ohm traces up next in parallel, which combine to a 25 ohm impedance, and the wave gets reflected"
            </p>

            <h2>"Other phenomena"</h2>
            <p>
                "The simulator can also show how termination resistors work, but explaining that is for another time!"
            </p>
            <p>
                "If you want to dive deeper, I can highly recommend "
                <a
                    href="https://youtu.be/2AXv49dDQJw?t=603"
                    target="_blank"
                    rel="noopener noreferrer"
                >
                    "this video"
                </a>
            </p>

        </article>
    }
}
