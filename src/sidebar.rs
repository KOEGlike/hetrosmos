use crate::app::{Fps, SelectedElements, TraceOrNode};
use crate::example_pcbs::ExamplePCBs;
use crate::simulation::{Element, Node, PcbEdit, PcbSnapshot, SourceWaveform, Trace, TraceWaves};
use leptos::{ev, html, prelude::*, web_sys};
use petgraph::graph::{EdgeIndex, NodeIndex};

/// The most points a graph draws, so that long traces stay cheap.
const MAX_GRAPH_POINTS: usize = 300;

#[component]
pub fn Sidebar(
    #[prop(into)] running: Signal<bool>,
    #[prop(into)] on_toggle: Callback<()>,
    selected: Signal<SelectedElements>,
    pcb: Signal<Option<PcbSnapshot>>,
    waves: Signal<Option<TraceWaves>>,
    edit: Callback<PcbEdit>,
    steps_per_s: Signal<f64>,
    #[prop(into)] on_speed: Callback<f64>,
    opacity: Signal<f64>,
    #[prop(into)] on_opacity: Callback<f64>,
    #[prop(into)] on_hide: Callback<()>,
) -> impl IntoView {
    let selected_traces = Memo::new(move |_| selected.get().traces);
    let selected_nodes = Memo::new(move |_| selected.get().nodes);
    // False after a reset or an edit, because those set the time back to zero.
    let has_waves = move || waves.get().is_some_and(|waves| waves.t_s > 0.0);
    // Every trace has nodes, so there are no traces either.
    let is_empty = move || {
        pcb.get()
            .is_none_or(|pcb| pcb.get_graph().node_count() == 0)
    };
    let nothing_selected =
        move || selected_traces.read().is_empty() && selected_nodes.read().is_empty();

    view! {
        <div class="border-kicad-red bg-kicad-schematic flex h-full flex-col gap-4 overflow-y-auto border-2 p-4">
            <div class="flex justify-between">
                <div class="flex gap-2">
                    <Button on_click=on_toggle>
                        {move || if running.get() { "Pause" } else { "Play" }}
                    </Button>
                    <Button on_click=move |_| edit.run(PcbEdit::Reset)>"Reset"</Button>
                </div>
                <Button on_click=on_hide>"Hide sidebar"</Button>
            </div>
            <SpeedSlider pcb steps_per_s on_speed />
            <label class="bg-kicad-beige flex flex-col gap-1">
                <span class="tabular-nums">
                    "Board opacity: " {move || format!("{:.0}%", 100.0 * opacity.get())}
                </span>
                <Slider max=1.0 step=0.01 value=opacity on_change=on_opacity />
            </label>
            <div class="bg-kicad-beige flex flex-col gap-2">
                <NumberInput
                    label="PCB thickness"
                    unit="m"
                    min=0.01
                    max=5.0
                    disabled=running
                    value=Signal::derive(move || pcb.get().map_or(0.0, |pcb| pcb.pcb_thickness))
                    on_change=Callback::new(move |thickness| {
                        edit.run(PcbEdit::SetThickness { thickness })
                    })
                />
                // Shorter steps are more precise, but slower to calculate.
                <NumberInput
                    label="Time steps\n(higher -> lower res)"
                    unit="ps"
                    scale=1e-12
                    min=10.0
                    max=1000.0
                    disabled=running
                    value=Signal::derive(move || pcb.get().map_or(0.0, |pcb| pcb.dt_s()))
                    on_change=Callback::new(move |dt_s| edit.run(PcbEdit::SetTimeStep { dt_s }))
                />
            </div>

            <Button
                disabled=Signal::derive(move || running.get() || is_empty())
                on_click=move |_| edit.run(PcbEdit::Clear)
            >
                "Delete everything"
            </Button>

            <Show when=move || running.get() || has_waves()>
                <VoltageGraphs selected pcb waves />
            </Show>

            <Show when=move || !running.get() && nothing_selected()>
                <Controls />
            </Show>

            <For each=move || selected_traces.get() key=|trace| *trace let:trace_index>
                <TraceConfig trace_index pcb edit disabled=running />
            </For>
            <For each=move || selected_nodes.get() key=|node| *node let:node_index>
                <NodeConfig node_index pcb edit disabled=running />
            </For>

            {move || {
                let [a, b] = selected_nodes.get()[..] else { return None };
                Some(
                    view! {
                        <Button
                            disabled=running
                            on_click=move |_| edit.run(PcbEdit::AddTrace { a, b })
                        >
                            "Connect the two nodes"
                        </Button>
                    },
                )
            }}

            // Two nodes already have the button above.
            {move || {
                let nodes = selected_nodes.get();
                (nodes.len() > 2 && selected_traces.read().is_empty())
                    .then(|| {
                        view! {
                            <Button
                                disabled=running
                                on_click=move |_| {
                                    edit.run(PcbEdit::ChainNodes {
                                        nodes: nodes.clone(),
                                    })
                                }
                            >
                                "Chain the nodes with traces"
                            </Button>
                        }
                    })
            }}
        </div>
    }
}

/// Formats seconds with the unit that fits best, such as "6.40 ns".
fn format_time(seconds: f64) -> String {
    const UNITS: &[(f64, &str)] = &[(1.0, "s"), (1e-3, "ms"), (1e-6, "µs"), (1e-9, "ns")];

    // The factor makes sure that a rounding error doesn't turn 1 ns into 1000 ps.
    let (scale, unit) = UNITS
        .iter()
        .find(|(scale, _)| seconds * (1.0 + 1e-9) >= *scale)
        .unwrap_or(&(1e-12, "ps"));
    format!("{:.2} {unit}", seconds / scale)
}

/// Picks which example board and article are shown.
#[component]
pub fn ExampleSelect(
    #[prop(into)] example: Signal<ExamplePCBs>,
    #[prop(into)] on_change: Callback<ExamplePCBs>,
) -> impl IntoView {
    let select = move |event| {
        let title = event_target_value(&event);
        if let Some(example) = ExamplePCBs::ALL.into_iter().find(|e| e.title() == title) {
            on_change.run(example);
        }
    };

    view! {
        <label class="border-kicad-red bg-kicad-beige flex items-center gap-2 border-2 px-3 py-1">
            "Example:"
            <select
                class="outline-kicad-red bg-white px-2 outline-1 focus:outline-2"
                on:change=select
            >
                {ExamplePCBs::ALL
                    .map(|option| {
                        view! {
                            <option
                                value=option.title()
                                prop:selected=move || example.get() == option
                            >
                                {option.title()}
                            </option>
                        }
                    })
                    .into_iter()
                    .collect_view()}
            </select>
        </label>
    }
}

/// The simulated time since the wave started.
#[component]
pub fn ElapsedTime(waves: Signal<Option<TraceWaves>>) -> impl IntoView {
    let elapsed = move || waves.get().map_or(0.0, |waves| waves.t_s);

    view! {
        <p class="border-kicad-red bg-kicad-beige border-2 px-3 py-1 tabular-nums">
            "Time passed: " <span class="font-bold">{move || format_time(elapsed())}</span>
        </p>
    }
}

#[component]
pub fn FpsCounter(fps: Signal<Option<Fps>>) -> impl IntoView {
    view! {
        <p class="border-kicad-red bg-kicad-beige border-2 px-3 py-1 tabular-nums">
            "FPS: "
            <span class="font-bold">
                {move || fps.get().map_or("–".to_string(), |fps| format!("{:.0}", fps.0))}
            </span>
        </p>
    }
}

/// The slider is logarithmic: every whole step doubles the speed.
#[component]
fn SpeedSlider(
    pcb: Signal<Option<PcbSnapshot>>,
    steps_per_s: Signal<f64>,
    on_speed: Callback<f64>,
) -> impl IntoView {
    let simulated = move || Some(format_time(pcb.get()?.dt_s() * steps_per_s.get()));

    view! {
        <label class="bg-kicad-beige flex flex-col gap-1">
            "Speed"
            <Slider
                max=10.0
                step=0.1
                value=Signal::derive(move || steps_per_s.get().log2())
                on_change=move |exponent: f64| on_speed.run(exponent.exp2())
            /> <span class="tabular-nums">"1 second = " {simulated} " in the simulation"</span>
        </label>
    }
}

/// Goes from 0 to `max`, and reports every movement.
#[component]
fn Slider(
    max: f64,
    step: f64,
    value: Signal<f64>,
    #[prop(into)] on_change: Callback<f64>,
) -> impl IntoView {
    view! {
        <input
            type="range"
            min="0"
            max=max
            step=step
            class="accent-kicad-red cursor-pointer"
            prop:value=move || value.get()
            on:input=move |event| {
                if let Ok(value) = event_target_value(&event).parse() {
                    on_change.run(value);
                }
            }
        />
    }
}

const CONTROLS: &[(&str, &str)] = &[
    ("Space", "Play or pause"),
    ("R", "Stop and reset"),
    ("A", "Place a node"),
    ("Drag a node", "Move it"),
    ("Left click", "Select single node or trace"),
    ("Ctrl + Left click", "Select multiple nodes and/or traces"),
    ("Click empty space", "Deselect everything"),
    ("Left drag", "Move the camera"),
    ("Right drag or Shift + Left drag", "Rotate the camera"),
    ("Scroll", "Zoom"),
];

#[component]
fn Controls() -> impl IntoView {
    view! {
        <section class="border-kicad-red bg-kicad-beige flex flex-col gap-3 border p-3">
            <h2 class="font-bold">"Controls"</h2>
            <dl class="grid grid-cols-2 gap-x-3 gap-y-2 text-sm">
                {CONTROLS
                    .iter()
                    .map(|(input, action)| {
                        view! {
                            <dt class="font-bold">{*input}</dt>
                            <dd>{*action}</dd>
                        }
                    })
                    .collect_view()}
            </dl>
            <p class="text-sm">"Select two nodes to connect them with a trace."</p>
            <p class="text-sm">"Select three or more nodes to chain them in that order."</p>
            <p class="text-sm">"Keys only work after you click the 3D view."</p>
        </section>
    }
}

#[component]
fn TraceConfig(
    trace_index: EdgeIndex,
    pcb: Signal<Option<PcbSnapshot>>,
    edit: Callback<PcbEdit>,
    disabled: Signal<bool>,
) -> impl IntoView {
    let trace = move |pcb: Option<PcbSnapshot>| pcb?.get_graph().edge_weight(trace_index).cloned();
    let get = move |property: fn(&Trace) -> f64| {
        Signal::derive(move || trace(pcb.get()).map_or(0.0, |t| property(&t)))
    };
    let set = move |update: fn(&mut Trace, f64)| {
        Callback::new(move |value| {
            if let Some(mut trace) = trace(pcb.get_untracked()) {
                update(&mut trace, value);
                edit.run(PcbEdit::UpdateTrace { trace_index, trace });
            }
        })
    };
    let len = move || pcb.get()?.trace_len(trace_index);

    view! {
        <Card
            title=format!("Trace {}", trace_index.index())
            disabled
            on_remove=move |_| {
                edit.run(PcbEdit::RemoveTrace {
                    trace_index,
                })
            }
        >
            <p>{move || len().map(|len| format!("Length: {len:.2} m"))}</p>
            <NumberInput
                label="Impedance"
                unit="Ω"
                min=1.0
                max=1000.0
                disabled
                value=get(|t| t.impedance)
                on_change=set(|t, value| t.impedance = value)
            />
            <NumberInput
                label="Resistance"
                unit="Ω/m"
                min=0.0
                disabled
                value=get(|t| t.r_per_m)
                on_change=set(|t, value| t.r_per_m = value)
            />
            // A slower wave needs more cells, so the lower limit keeps the simulation fast.
            <NumberInput
                label="Wave speed"
                unit="cm/ns"
                scale=1e7
                min=1.0
                max=30.0
                disabled
                value=get(|t| t.velocity_m_per_s)
                on_change=set(|t, value| t.velocity_m_per_s = value)
            />
        </Card>
    }
}

const ELEMENTS: &[&str] = &["None", "Resistor to ground", "Source"];
const WAVEFORMS: &[&str] = &["Step", "Cosine ramp", "Pulse", "Sine burst"];

fn element_name(node: &Node) -> &'static str {
    match node.element {
        None => ELEMENTS[0],
        Some(Element::RToGND(_)) => ELEMENTS[1],
        Some(Element::Source { .. }) => ELEMENTS[2],
    }
}

fn default_element(name: &str) -> Option<Element> {
    match name {
        "Resistor to ground" => Some(Element::RToGND(50.0)),
        "Source" => Some(Element::Source {
            voltage: 3.0,
            voltage_ramp: default_waveform("Cosine ramp"),
            r: 50.0,
        }),
        _ => None,
    }
}

fn waveform_name(node: &Node) -> &'static str {
    match waveform(node) {
        SourceWaveform::Step { .. } => WAVEFORMS[0],
        SourceWaveform::CosineRamp { .. } => WAVEFORMS[1],
        SourceWaveform::Pulse { .. } => WAVEFORMS[2],
        SourceWaveform::SineBurst { .. } => WAVEFORMS[3],
    }
}

fn default_waveform(name: &str) -> SourceWaveform {
    match name {
        "Cosine ramp" => SourceWaveform::CosineRamp { rise_s: 5e-9 },
        "Pulse" => SourceWaveform::Pulse {
            t0_s: 10e-9,
            width_s: 3e-9,
        },
        "Sine burst" => SourceWaveform::SineBurst {
            freq_hz: 100e6,
            cycles: 3.0,
        },
        _ => SourceWaveform::Step { rise_s: 0.0 },
    }
}

fn waveform(node: &Node) -> SourceWaveform {
    match node.element {
        Some(Element::Source { voltage_ramp, .. }) => voltage_ramp,
        _ => default_waveform("Step"),
    }
}

fn set_waveform(node: &mut Node, new: SourceWaveform) {
    if let Some(Element::Source { voltage_ramp, .. }) = &mut node.element {
        *voltage_ramp = new;
    }
}

#[component]
fn NodeConfig(
    node_index: NodeIndex,
    pcb: Signal<Option<PcbSnapshot>>,
    edit: Callback<PcbEdit>,
    disabled: Signal<bool>,
) -> impl IntoView {
    let node = Memo::new(move |_| pcb.get()?.get_graph().node_weight(node_index).copied());
    let get = move |property: fn(&Node) -> f64| {
        Signal::derive(move || node.get().map_or(0.0, |n| property(&n)))
    };
    let update = move |change: &dyn Fn(&mut Node)| {
        if let Some(mut node) = node.get_untracked() {
            change(&mut node);
            edit.run(PcbEdit::UpdateNode { node_index, node });
        }
    };
    let set = move |change: fn(&mut Node, f64)| {
        Callback::new(move |value| update(&|node| change(node, value)))
    };

    // These only change with the kind of element, so typing a value doesn't rebuild the inputs.
    let element = Memo::new(move |_| node.get().map_or(ELEMENTS[0], |n| element_name(&n)));
    let wave = Memo::new(move |_| node.get().map_or(WAVEFORMS[0], |n| waveform_name(&n)));

    let resistance = move |label| {
        view! {
            <NumberInput
                label
                unit="Ω"
                min=0.0
                disabled
                value=get(|n| n.element.map_or(0.0, |e| e.r()))
                on_change=set(|n, value| match &mut n.element {
                    Some(Element::RToGND(r) | Element::Source { r, .. }) => *r = value,
                    None => {}
                })
            />
        }
    };

    let waveform_inputs = move || match wave.get() {
        "Pulse" => view! {
            <NumberInput
                label="Peak at"
                unit="ns"
                scale=1e-9
                min=0.0
                disabled
                value=get(|n| match waveform(n) {
                    SourceWaveform::Pulse { t0_s, .. } => t0_s,
                    _ => 0.0,
                })
                on_change=set(|n, value| {
                    if let SourceWaveform::Pulse { width_s, .. } = waveform(n) {
                        set_waveform(
                            n,
                            SourceWaveform::Pulse {
                                t0_s: value,
                                width_s,
                            },
                        );
                    }
                })
            />
            <NumberInput
                label="Width"
                unit="ns"
                scale=1e-9
                min=0.01
                disabled
                value=get(|n| match waveform(n) {
                    SourceWaveform::Pulse { width_s, .. } => width_s,
                    _ => 0.0,
                })
                on_change=set(|n, value| {
                    if let SourceWaveform::Pulse { t0_s, .. } = waveform(n) {
                        set_waveform(
                            n,
                            SourceWaveform::Pulse {
                                t0_s,
                                width_s: value,
                            },
                        );
                    }
                })
            />
        }
        .into_any(),
        "Sine burst" => view! {
            <NumberInput
                label="Frequency"
                unit="MHz"
                scale=1e6
                min=0.01
                disabled
                value=get(|n| match waveform(n) {
                    SourceWaveform::SineBurst { freq_hz, .. } => freq_hz,
                    _ => 0.0,
                })
                on_change=set(|n, value| {
                    if let SourceWaveform::SineBurst { cycles, .. } = waveform(n) {
                        set_waveform(
                            n,
                            SourceWaveform::SineBurst {
                                freq_hz: value,
                                cycles,
                            },
                        );
                    }
                })
            />
            <NumberInput
                label="Cycles"
                unit=""
                min=0.0
                disabled
                value=get(|n| match waveform(n) {
                    SourceWaveform::SineBurst { cycles, .. } => cycles,
                    _ => 0.0,
                })
                on_change=set(|n, value| {
                    if let SourceWaveform::SineBurst { freq_hz, .. } = waveform(n) {
                        set_waveform(
                            n,
                            SourceWaveform::SineBurst {
                                freq_hz,
                                cycles: value,
                            },
                        );
                    }
                })
            />
        }
        .into_any(),
        // Both have only a rise time.
        _ => view! {
            <NumberInput
                label="Rise time"
                unit="ns"
                scale=1e-9
                min=0.0
                disabled
                value=get(|n| match waveform(n) {
                    SourceWaveform::Step { rise_s } | SourceWaveform::CosineRamp { rise_s } => {
                        rise_s
                    }
                    _ => 0.0,
                })
                on_change=set(|n, value| match waveform(n) {
                    SourceWaveform::Step { .. } => {
                        set_waveform(
                            n,
                            SourceWaveform::Step {
                                rise_s: value,
                            },
                        )
                    }
                    SourceWaveform::CosineRamp { .. } => {
                        set_waveform(
                            n,
                            SourceWaveform::CosineRamp {
                                rise_s: value,
                            },
                        )
                    }
                    _ => {}
                })
            />
        }
        .into_any(),
    };

    let element_inputs = move || match element.get() {
        "Resistor to ground" => resistance("Resistance").into_any(),
        "Source" => view! {
            <NumberInput
                label="Voltage"
                unit="V"
                disabled
                value=get(|n| match n.element {
                    Some(Element::Source { voltage, .. }) => voltage,
                    _ => 0.0,
                })
                on_change=set(|n, value| {
                    if let Some(Element::Source { voltage, .. }) = &mut n.element {
                        *voltage = value;
                    }
                })
            />
            {resistance("Source resistance")}
            <Select
                label="Waveform"
                options=WAVEFORMS
                disabled
                value=wave
                on_change=move |name: String| {
                    update(&|node| set_waveform(node, default_waveform(&name)))
                }
            />
            {waveform_inputs}
        }
        .into_any(),
        _ => ().into_any(),
    };

    view! {
        <Card
            title=format!("Node {}", node_index.index())
            disabled
            on_remove=move |_| edit.run(PcbEdit::RemoveNode { node_index })
        >
            <NumberInput
                label="X"
                unit="m"
                min=-50.0
                max=50.0
                disabled
                value=get(|n| n.coordinates.0)
                on_change=set(|n, value| n.coordinates.0 = value)
            />
            <NumberInput
                label="Y"
                unit="m"
                min=-50.0
                max=50.0
                disabled
                value=get(|n| n.coordinates.1)
                on_change=set(|n, value| n.coordinates.1 = value)
            />
            <Select
                label="Element"
                options=ELEMENTS
                disabled
                value=element
                on_change=move |name: String| update(&|node| node.element = default_element(&name))
            />
            {element_inputs}
        </Card>
    }
}

/// One selected item, with its name and a button to remove it.
#[component]
fn Card(
    title: String,
    disabled: Signal<bool>,
    #[prop(into)] on_remove: Callback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="border-kicad-red bg-kicad-beige flex flex-col gap-2 border p-3">
            <div class="flex items-center justify-between">
                <h2 class="font-bold">{title}</h2>
                <Button disabled on_click=on_remove>
                    "Remove"
                </Button>
            </div>
            {children()}
        </section>
    }
}

#[component]
pub fn Button(
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into)] on_click: Callback<()>,
    children: Children,
) -> impl IntoView {
    view! {
        <button
            class="bg-kicad-red text-kicad-beige cursor-pointer px-3 py-1 hover:opacity-85 disabled:cursor-not-allowed disabled:opacity-40"
            disabled=move || disabled.get()
            on:click=move |_| on_click.run(())
        >
            {children()}
        </button>
    }
}

/// A number that is sent on every valid keystroke. `min` and `max` are in the displayed unit,
/// and `scale` is how much one of that unit is in SI units.
#[component]
fn NumberInput(
    label: &'static str,
    unit: &'static str,
    #[prop(default = 1.0)] scale: f64,
    #[prop(default = f64::NEG_INFINITY)] min: f64,
    #[prop(default = f64::INFINITY)] max: f64,
    value: Signal<f64>,
    disabled: Signal<bool>,
    on_change: Callback<f64>,
) -> impl IntoView {
    let input = NodeRef::<html::Input>::new();
    let focused = StoredValue::new(false);

    // Rounded, because e.g. 5e-9 / 1e-9 isn't exactly 5.
    let shown = Memo::new(move |_| (value.get() / scale * 1e9).round() / 1e9);
    let show_value = move |value: f64| {
        if let Some(input) = input.get_untracked() {
            input.set_value(&value.to_string());
        }
    };

    // Never replaces the text while the user is typing. It's corrected when they leave the field.
    Effect::new(move |_| {
        let value = shown.get();
        input.track();
        if !focused.get_value() {
            show_value(value);
        }
    });

    let on_input = move |event| {
        if let Ok(number) = event_target_value(&event).parse::<f64>()
            && number.is_finite()
            && (min..=max).contains(&number)
        {
            on_change.run(number * scale);
        }
    };

    view! {
        <label class="flex items-center gap-2">
            <span class="flex-1 whitespace-pre-line">{label}</span>
            <input
                node_ref=input
                type="number"
                step="any"
                min=min.is_finite().then_some(min)
                max=max.is_finite().then_some(max)
                class="outline-kicad-red w-28 bg-white px-2 py-1 outline-1 focus:outline-2 disabled:opacity-50"
                disabled=move || disabled.get()
                on:input=on_input
                on:focus=move |_| focused.set_value(true)
                on:blur=move |_| {
                    focused.set_value(false);
                    show_value(shown.get_untracked());
                }
            />
            <span class="w-12">{unit}</span>
        </label>
    }
}

#[component]
fn Select(
    label: &'static str,
    options: &'static [&'static str],
    #[prop(into)] value: Signal<&'static str>,
    disabled: Signal<bool>,
    #[prop(into)] on_change: Callback<String>,
) -> impl IntoView {
    view! {
        <label class="flex items-center gap-2">
            <span class="flex-1 whitespace-pre-line">{label}</span>
            <select
                class="outline-kicad-red w-42 bg-white px-2 py-1 outline-1 focus:outline-2 disabled:opacity-50"
                disabled=move || disabled.get()
                on:change=move |event| on_change.run(event_target_value(&event))
            >
                {options
                    .iter()
                    .map(|option| {
                        view! {
                            <option value=*option prop:selected=move || value.get() == *option>
                                {*option}
                            </option>
                        }
                    })
                    .collect_view()}
            </select>
        </label>
    }
}

/// The voltage along every trace. All graphs share one voltage range, so they can be compared.
#[component]
fn VoltageGraphs(
    selected: Signal<SelectedElements>,
    pcb: Signal<Option<PcbSnapshot>>,
    waves: Signal<Option<TraceWaves>>,
) -> impl IntoView {
    let traces = Memo::new(move |_| {
        waves.get().map_or(Vec::new(), |waves| {
            waves.iter().map(|w| w.trace_index).collect::<Vec<_>>()
        })
    });

    // Starts at the source voltages and only grows, so that the axis doesn't jump around.
    let range = Memo::new(move |previous: Option<&(f64, f64)>| {
        let mut range = previous.copied().unwrap_or((0.0, 0.0));
        let mut include = |voltage: f64| {
            // Whole tenths, with some room for rounding errors around 0.
            range.0 = range.0.min(((voltage + 1e-3) * 10.0).floor() / 10.0);
            range.1 = range.1.max(((voltage - 1e-3) * 10.0).ceil() / 10.0);
        };

        if let Some(pcb) = pcb.get() {
            for node in pcb.get_graph().node_weights() {
                if let Some(Element::Source { voltage, .. }) = node.element {
                    include(voltage);
                }
            }
        }
        if let Some(waves) = waves.get() {
            for voltage in waves.iter().flat_map(|w| &w.voltages) {
                include(*voltage as f64);
            }
        }
        range
    });

    view! {
        <For each=move || traces.get() key=|trace| *trace let:trace_index>
            <VoltageGraph trace_index range selected pcb waves />
        </For>
    }
}

#[component]
fn VoltageGraph(
    trace_index: EdgeIndex,
    range: Memo<(f64, f64)>,
    selected: Signal<SelectedElements>,
    pcb: Signal<Option<PcbSnapshot>>,
    waves: Signal<Option<TraceWaves>>,
) -> impl IntoView {
    // Where the pointer is along the trace, from 0 to 1.
    let (pointer, set_pointer) = signal(None::<f64>);

    let wave = move || {
        let waves = waves.get()?;
        waves.iter().find(|w| w.trace_index == trace_index).cloned()
    };
    // Percent from the top of the plot.
    let height = move |voltage: f64| {
        let (low, high) = range.get();
        100.0 * (high - voltage) / (high - low).max(1e-9)
    };

    let line = move || {
        let voltages = wave()?.voltages;
        let last = voltages.len().checked_sub(1)?;
        let step = voltages.len().div_ceil(MAX_GRAPH_POINTS);
        let points = (0..last)
            .step_by(step)
            .chain([last])
            .map(|i| {
                let x = 100.0 * i as f64 / last.max(1) as f64;
                format!("{x:.2},{:.2}", height(voltages[i] as f64))
            })
            .collect::<Vec<_>>();
        Some(points.join(" "))
    };

    let title = move || {
        let pcb = pcb.get()?;
        let (a, b) = pcb.get_graph().edge_endpoints(trace_index)?;
        Some(format!(
            "Trace {}: node {} → {}",
            trace_index.index(),
            a.index(),
            b.index()
        ))
    };
    let is_selected = move || selected.read().traces.contains(&trace_index);
    let hovered =
        Memo::new(move |_| selected.read().hovered == Some(TraceOrNode::Trace(trace_index)));

    // Scrolls the sidebar just enough to show the whole card, and not at all if it's already visible.
    let card = NodeRef::<html::Figure>::new();
    Effect::new(move |_| {
        if hovered.get()
            && let Some(card) = card.get()
        {
            let options = web_sys::ScrollIntoViewOptions::new();
            options.set_block(web_sys::ScrollLogicalPosition::Nearest);
            options.set_behavior(web_sys::ScrollBehavior::Smooth);
            card.scroll_into_view_with_scroll_into_view_options(&options);
        }
    });

    // Position along the trace from 0 to 1, distance in meters and voltage.
    let under_pointer = move || {
        let wave = wave()?;
        let last = wave.voltages.len().checked_sub(1)?;
        let i = (pointer.get()? * last as f64).round() as usize;
        let position = i as f64 / last.max(1) as f64;
        Some((position, position * wave.len, *wave.voltages.get(i)? as f64))
    };
    let on_move = move |event: ev::PointerEvent| {
        let plot = event_target::<web_sys::Element>(&event);
        let width = plot.client_width().max(1) as f64;
        set_pointer.set(Some((event.offset_x() as f64 / width).clamp(0.0, 1.0)));
    };

    view! {
        <figure
            node_ref=card
            class="bg-kicad-beige border-2 p-3 text-sm"
            class:border-kicad-red=move || !hovered.get()
            class:border-kicad-blue=hovered
        >
            <figcaption class="flex justify-between gap-2">
                <span class="font-bold" class:bg-kicad-yellow=is_selected>
                    {title}
                </span>
                <span class="tabular-nums">
                    {move || {
                        under_pointer()
                            .map(|(_, distance, voltage)| {
                                format!("{distance:.2} m: {voltage:.2} V")
                            })
                    }}
                </span>
            </figcaption>
            <div class="mt-2 grid grid-cols-[3.5rem_1fr] gap-x-2 tabular-nums">
                <div class="flex flex-col justify-between text-right">
                    <span>{move || format!("{:.1} V", range.get().1)}</span>
                    <span>{move || format!("{:.1} V", range.get().0)}</span>
                </div>
                // The children ignore the pointer, so its position is always relative to this div.
                <div
                    class="border-kicad-grid relative h-24 cursor-crosshair border-l *:pointer-events-none"
                    on:pointermove=on_move
                    on:pointerleave=move |_| set_pointer.set(None)
                >
                    <div
                        class="bg-kicad-grid absolute h-px w-full"
                        style:top=move || format!("{}%", height(0.0))
                    ></div>
                    <svg
                        class="absolute size-full overflow-visible"
                        viewBox="0 0 100 100"
                        preserveAspectRatio="none"
                    >
                        <polyline
                            class="stroke-kicad-green fill-none stroke-2"
                            stroke-linejoin="round"
                            vector-effect="non-scaling-stroke"
                            points=line
                        />
                    </svg>
                    {move || {
                        under_pointer()
                            .map(|(position, _, voltage)| {
                                let left = format!("{}%", 100.0 * position);
                                view! {
                                    <div
                                        class="absolute h-full w-px bg-black/40"
                                        style:left=left.clone()
                                    ></div>
                                    <div
                                        class="bg-kicad-green ring-kicad-beige absolute size-2 -translate-1/2 rounded-full ring-2"
                                        style:left=left
                                        style:top=format!("{}%", height(voltage))
                                    ></div>
                                }
                            })
                    }}
                </div>
                <div class="col-start-2 flex justify-between">
                    <span>"0 m"</span>
                    <span>{move || wave().map(|w| format!("{:.2} m", w.len))}</span>
                </div>
            </div>
        </figure>
    }
}
