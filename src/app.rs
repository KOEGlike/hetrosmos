use crate::camera_input::CustomInputPlugin;
use crate::simulation::{
    Coord, Editable, Element, PCB, PcbEdit, PcbSnapshot, Running, SimulationState, dist, test_board,
};
use bevy::ecs::entity;
use bevy::input::common_conditions::{input_just_pressed, input_pressed};
use bevy::picking::hover::HoverMap;
use bevy::picking::pointer::PointerId;
use bevy::{
    asset::{AssetMetaCheck, RenderAssetUsages},
    camera_controller::pan_orbit_camera::prelude::*,
    mesh::{Indices, PrimitiveTopology},
    picking::hover::Hovered,
    prelude::{With as QueryWith, *},
    window::WindowResolution,
};
use leptos::either::EitherOf9Future::E;
use leptos::reactive::traits::Update;
use leptos::{leptos_dom::logging::console_log, prelude::*};
use leptos_bevy_canvas::prelude::*;
use petgraph::graph::{EdgeIndex, NodeIndex};
use petgraph::visit::IntoNodeReferences;
use std::collections::HashSet;

#[derive(Debug, Clone, Resource)]
struct SimStatus {
    pub running: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum TraceOrNode {
    Trace(EdgeIndex),
    Node(NodeIndex),
}

#[derive(Debug, Clone, PartialEq, Resource)]
struct SelectedElements {
    pub traces: Vec<EdgeIndex>,
    pub nodes: Vec<NodeIndex>,
    pub hovered: Option<TraceOrNode>,
}

#[component]
pub fn App() -> impl IntoView {
    let (status, status_duplex) = signal_synced(SimStatus { running: false });

    let (selected, selected_duplex) = signal_synced(SelectedElements {
        traces: Vec::new(),
        nodes: Vec::new(),
        hovered: None,
    });

    // Leptos asks for changes with `edits`, and Bevy answers with a new read-only `pcb`.
    let (edits, edit_receiver) = message_l2b::<PcbEdit>();
    let (pcb, snapshot_sender) = message_b2l::<PcbSnapshot>();
    // `Callback` and `Signal` are `Copy`, so any number of closures can use them.
    let pcb = Signal::derive(move || pcb.get());
    let edit_pcb = Callback::new(move |edit: PcbEdit| {
        edits.send(edit).expect("the Bevy app is running");
    });

    view! {
        <div class="h-screen w-screen">
            <BevyCanvas init=move || {
                init_bevy_app(status_duplex, selected_duplex, edit_receiver, snapshot_sender)
            } />
        </div>
        <div class="absolute top-0 left-0 h-screen w-96 p-4">
            <div class="border-kicad-red bg-kicad-schematic h-full w-fill border-2 border-solid p-4">
                <button on:click=move |_| {
                    status.update(|s| s.running = !s.running);
                }>{move || if status.get().running { "Pause" } else { "Play" }}</button>
                <br />
                "Selected traces:"
                <ul>
                    {move || {
                        let pcb = pcb.get()?;
                        let items = selected
                            .get()
                            .traces
                            .into_iter()
                            .filter_map(|trace_index| {
                                let trace = pcb.get_graph().edge_weight(trace_index)?;
                                let len = pcb.trace_len(trace_index)?;
                                Some(
                                    view! {
                                        <li>
                                            {format!(
                                                "Trace {}: {} Ω, {len:.2} m ",
                                                trace_index.index(),
                                                trace.impedance,
                                            )}
                                            <button on:click=move |_| edit_pcb.run(PcbEdit::RemoveTrace {
                                                trace_index,
                                            })>"Remove"</button>
                                        </li>
                                    },
                                )
                            })
                            .collect_view();
                        Some(items)
                    }}
                </ul>
                <br />
                "Selected nodes:"
                <ul>
                    {move || {
                        selected
                            .get()
                            .nodes
                            .into_iter()
                            .map(|node_index| {
                                view! {
                                    <li>
                                        {format!("Node {} ", node_index.index())}
                                        <button on:click=move |_| edit_pcb.run(PcbEdit::RemoveNode {
                                            node_index,
                                        })>"Remove"</button>
                                    </li>
                                }
                            })
                            .collect_view()
                    }}
                </ul>
                {move || {
                    let [a, b] = selected.get().nodes[..] else { return None };
                    Some(
                        view! {
                            <button on:click=move |_| edit_pcb.run(PcbEdit::AddTrace {
                                a,
                                b,
                            })>"Connect the two nodes"</button>
                        },
                    )
                }}
            </div>
        </div>

    }
}

fn init_bevy_app(
    status_duplex: BevyMessageDuplex<SimStatus>,
    selected_duplex: BevyMessageDuplex<SelectedElements>,
    edit_receiver: BevyMessageReceiver<PcbEdit>,
    snapshot_sender: BevyMessageSender<PcbSnapshot>,
) -> App {
    let mut app = App::new();

    app.add_plugins((
        DefaultPlugins
            .set(AssetPlugin {
                meta_check: AssetMetaCheck::Never,
                ..default()
            })
            .set(WindowPlugin {
                primary_window: Some(Window {
                    focused: false,
                    fit_canvas_to_parent: true,
                    canvas: Some("#bevy_canvas".into()),
                    resolution: WindowResolution::new(300, 500),
                    ..default()
                }),
                ..default()
            }),
        MeshPickingPlugin,
        // bevy_inspector_egui::quick::WorldInspectorPlugin::new(),
    ))
    .sync_leptos_signal_with_resource(status_duplex)
    .sync_leptos_signal_with_resource(selected_duplex)
    .import_message_from_leptos(edit_receiver)
    .export_message_to_leptos(snapshot_sender)
    .add_plugins(PCBVisualisationPlugin);

    app
}

struct PCBVisualisationPlugin;

impl Plugin for PCBVisualisationPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((DefaultPanOrbitCameraPlugins, CustomInputPlugin));
        app.insert_resource(test_board());

        app.add_systems(Startup, setup.run_if(resource_exists::<PCB<Editable>>));

        app.add_systems(
            Update,
            animate_walls::<Running>.run_if(resource_exists::<PCB<Running>>),
        );

        app.add_systems(
            FixedUpdate,
            step_simulation.run_if(resource_exists::<PCB<Running>>),
        );

        app.add_systems(
            Update,
            (
                toggle_status.run_if(input_just_pressed(KeyCode::Space)),
                // Leaves the PCB editable, so that the systems below see the change.
                apply_pcb_edits.run_if(on_message::<PcbEdit>),
                (
                    sync_parts,
                    (sync_transforms, sync_board, sync_node_material, publish_pcb),
                )
                    .chain()
                    .run_if(resource_exists_and_changed::<PCB<Editable>>),
                // Last, so that a running simulation continues after an edit.
                apply_status.run_if(status_out_of_date),
            )
                .chain(),
        );

        app.add_systems(Update, update_part_materials);

        app.add_systems(
            Update,
            toggle_select.run_if(
                input_pressed(KeyCode::ControlLeft)
                    .and_eager(input_just_pressed(MouseButton::Left)),
            ),
        );

        app.add_systems(
            Update,
            remove_all_selection.run_if(input_just_pressed(MouseButton::Left)),
        );

        app.add_systems(Update, report_elements);

        app.add_observer(lock_camera);
        app.add_observer(unlock_camera);
        app.add_observer(drag_node);

        app.insert_resource(ClearColor(Color::srgb_u8(245, 245, 239)));
        app.insert_resource(GlobalAmbientLight {
            brightness: 500.0,
            ..default()
        });
    }
}

#[derive(Debug, Clone, Copy, Component)]
struct TraceRef(EdgeIndex);

#[derive(Debug, Clone, Copy, Component)]
struct NodeRef(NodeIndex);

#[derive(Debug, Clone, Copy, Component)]
struct Board;

#[derive(Debug, Clone, Copy, Component)]
struct Selected;

/// The material a part has when it's neither hovered nor selected.
#[derive(Debug, Clone, Component)]
struct BaseMaterial(Handle<StandardMaterial>);

#[derive(Debug, Clone, Resource)]
struct BoardMaterials {
    pub white: Handle<StandardMaterial>,
    pub hovered: Handle<StandardMaterial>,
    pub selected: Handle<StandardMaterial>,
    pub electrical_source: Handle<StandardMaterial>,
    pub resistor: Handle<StandardMaterial>,
}

/// The mesh that all nodes share.
#[derive(Debug, Clone, Resource)]
struct PadMesh(Handle<Mesh>);

/// Space between the outermost nodes and the board edge. Must be larger than `BOARD_CORNER_RADIUS`.
const BOARD_MARGIN: f32 = 1.0;
const BOARD_CORNER_RADIUS: f32 = 0.5;
/// How much taller a pad is than the board, split over both sides.
const PAD_EXTRA_HEIGHT: f32 = 0.3;

const HOVERED_COLOR: Color = Color::srgb_u8(77, 190, 250);
const SELECTED_COLOR: Color = Color::srgb_u8(255, 248, 122);

/// Applies the edits from Leptos. If the simulation is running, this stops it, and
/// `apply_status` starts it again at the end of the same frame.
fn apply_pcb_edits(world: &mut World) {
    let edits: Vec<_> = world.resource_mut::<Messages<PcbEdit>>().drain().collect();

    if let Some(pcb) = world.remove_resource::<PCB<Running>>() {
        world.insert_resource(pcb.edit());
    }
    let Some(mut pcb) = world.get_resource_mut::<PCB<Editable>>() else {
        return;
    };

    for edit in edits {
        if pcb.apply(edit.clone()).is_none() {
            warn!("could not apply {edit:?}");
        }
    }
}

/// Sends Leptos a read-only copy of the PCB.
fn publish_pcb(pcb: Res<PCB<Editable>>, mut snapshots: MessageWriter<PcbSnapshot>) {
    snapshots.write(pcb.snapshot());
}

fn status_out_of_date(status: Res<SimStatus>, running: Option<Res<PCB<Running>>>) -> bool {
    status.running != running.is_some()
}

fn apply_status(world: &mut World) {
    let Some(state) = world.get_resource::<SimStatus>() else {
        return;
    };

    match (
        state.running,
        world.remove_resource::<PCB<Editable>>(),
        world.remove_resource::<PCB<Running>>(),
    ) {
        (true, Some(pcb), None) => {
            world.insert_resource(pcb.simulate());
        }
        (false, None, Some(pcb)) => {
            world.insert_resource(pcb.edit());
        }
        (_, Some(pcb), _) => {
            world.insert_resource(pcb);
        }
        (_, _, Some(pcb)) => {
            world.insert_resource(pcb);
        }
        _ => {}
    };
}

fn toggle_status(mut state: ResMut<SimStatus>) {
    state.running = !state.running;
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    pcb: Res<PCB<Editable>>,
) {
    commands.spawn((
        Camera3d::default(),
        PanOrbitCamera::default(),
        Transform::from_xyz(10.0, 7.5, 10.0).looking_at(
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Vec3::Y,
        ),
    ));

    // `sync_parts` spawns the traces and nodes.
    commands.insert_resource(PadMesh(meshes.add(Cylinder::new(
        0.75 / 2.0,
        PAD_EXTRA_HEIGHT + pcb.pcb_thickness as f32,
    ))));

    // `sync_board` gives it its real shape, on the first frame and after every edit.
    commands.spawn((
        Board,
        Mesh3d(meshes.add(board_mesh(
            Vec2::splat(2.0 * BOARD_MARGIN),
            pcb.pcb_thickness as f32,
        ))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgba(0.533, 0.91, 0.56, 0.8),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.6,
            ..default()
        })),
        Transform::default(),
    ));

    commands.insert_resource(BoardMaterials {
        white: materials.add(Color::WHITE),
        hovered: materials.add(HOVERED_COLOR),
        selected: materials.add(SELECTED_COLOR),
        electrical_source: materials.add(Color::srgb(1.0, 0.0, 0.0)),
        resistor: materials.add(Color::srgb(0.0, 0.0, 0.0)),
    });

    commands.spawn((PointLight::default(), Transform::from_xyz(0.0, 6.0, 4.0)));
}

/// Spawns an entity for every new trace and node in the PCB, and despawns the removed ones.
fn sync_parts(
    traces: Query<(Entity, &TraceRef)>,
    nodes: Query<(Entity, &NodeRef)>,
    pcb: Res<PCB<Editable>>,
    pad_mesh: Res<PadMesh>,
    materials: Res<BoardMaterials>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut commands: Commands,
) {
    let graph = pcb.get_graph();

    for (entity, trace) in &traces {
        if graph.edge_weight(trace.0).is_none() {
            commands.entity(entity).despawn();
        }
    }
    for (entity, node) in &nodes {
        if graph.node_weight(node.0).is_none() {
            commands.entity(entity).despawn();
        }
    }

    let existing_traces: HashSet<_> = traces.iter().map(|(_, t)| t.0).collect();
    for t in graph.edge_indices() {
        if existing_traces.contains(&t) {
            continue;
        }
        let Some((trace, start, end)) = pcb.get_trace_and_endpoints(t) else {
            continue;
        };

        let heights: Vec<f32> = trace.cell_voltages().map(|v| v as f32).collect();

        let mesh = meshes.add(wall_mesh(
            &heights,
            trace_depth(trace.impedance),
            dist(start.coordinates, end.coordinates) as f32,
            pcb.pcb_thickness as f32,
        ));

        spawn_trace(
            &mut commands,
            mesh,
            materials.white.clone(),
            t,
            pcb_to_world(start.coordinates),
            pcb_to_world(end.coordinates),
            Visibility::default(),
        );
    }

    let existing_nodes: HashSet<_> = nodes.iter().map(|(_, n)| n.0).collect();
    for (node_index, node) in graph.node_references() {
        if existing_nodes.contains(&node_index) {
            continue;
        }

        spawn_node(
            &mut commands,
            pad_mesh.0.clone(),
            materials.white.clone(),
            node_index,
            pcb_to_world(node.coordinates),
            Visibility::default(),
        );
    }
}

/// Fits the board around all nodes.
fn sync_board(
    board: Single<(&Mesh3d, &mut Transform), QueryWith<Board>>,
    pcb: Res<PCB<Editable>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    let (mesh3d, mut transform) = board.into_inner();

    let bounds = pcb
        .get_graph()
        .node_weights()
        .map(|n| pcb_to_world(n.coordinates))
        .fold(None, |bounds: Option<(Vec3, Vec3)>, p| {
            let (min, max) = bounds.unwrap_or((p, p));
            Some((min.min(p), max.max(p)))
        });
    let Some((min, max)) = bounds else { return };

    transform.translation = (min + max) / 2.0;

    let size = (max - min).xz() + Vec2::splat(2.0 * BOARD_MARGIN);
    if let Some(mut mesh) = meshes.get_mut(&mesh3d.0) {
        *mesh = board_mesh(size, pcb.pcb_thickness as f32);
    }
}

/// A flat box with rounded corners, centered on the origin.
fn board_mesh(size: Vec2, thickness: f32) -> Mesh {
    const STEPS: usize = 16; // points per corner
    let half = size / 2.0 - Vec2::splat(BOARD_CORNER_RADIUS);
    let corners = [
        Vec2::new(1.0, 1.0),
        Vec2::new(-1.0, 1.0),
        Vec2::new(-1.0, -1.0),
        Vec2::new(1.0, -1.0),
    ];

    let mut outline = Vec::new();
    for (i, corner) in corners.into_iter().enumerate() {
        for step in 0..=STEPS {
            let angle = (i as f32 + step as f32 / STEPS as f32) * std::f32::consts::FRAC_PI_2;
            outline.push(corner * half + BOARD_CORNER_RADIUS * Vec2::from_angle(angle));
        }
    }

    let shape = ConvexPolygon::new(outline).expect("board must be larger than its corners");
    Extrusion::new(shape, thickness)
        .mesh()
        .build()
        .rotated_by(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))
}

fn lock_camera(
    press: On<PointerPress>,
    nodes: Query<&NodeRef>,
    mut camera: Single<&mut PanOrbitCamera>,
    pcb: Option<Res<PCB<Editable>>>,
) {
    if nodes.contains(press.entity) && pcb.is_some() {
        camera.enabled_motion.pan = false;
    }
}

fn unlock_camera(_press: On<PointerRelease>, mut camera: Single<&mut PanOrbitCamera>) {
    camera.enabled_motion.pan = true;
}

fn sync_transforms(
    mut trace_query: Query<(&TraceRef, &Mesh3d, &mut Transform), Without<NodeRef>>,
    mut node_query: Query<(&NodeRef, &mut Transform), Without<TraceRef>>,
    pcb: Res<PCB<Editable>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (trace_index, mesh3d, mut transform) in &mut trace_query {
        let (trace, start, end) = match pcb.get_trace_and_endpoints(trace_index.0) {
            Some(l) => l,
            None => continue,
        };

        let len = dist(start.coordinates, end.coordinates) as f32;

        let heights: Vec<f32> = trace.cell_voltages().map(|v| v as f32).collect();

        if let Some(mut mesh) = meshes.get_mut(&mesh3d.0) {
            *mesh = wall_mesh(
                &heights,
                trace_depth(trace.impedance),
                len,
                pcb.pcb_thickness as f32,
            );
        }

        *transform = match trace_transform(
            pcb_to_world(start.coordinates),
            pcb_to_world(end.coordinates),
        ) {
            Some(t) => t,
            None => continue,
        };
    }

    for (node_index, mut transform) in &mut node_query {
        if let Some(node) = pcb.get_graph().node_weight(node_index.0) {
            *transform = Transform::from_translation(pcb_to_world(node.coordinates));
        };
    }
}

fn step_simulation(mut pcb: ResMut<PCB<Running>>) {
    pcb.step();
}

fn trace_transform(a: Vec3, b: Vec3) -> Option<Transform> {
    let arc = (b - a).try_normalize()?;
    Some(Transform::from_translation(a).with_rotation(Quat::from_rotation_arc(Vec3::X, arc)))
}

fn spawn_trace(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    trace_index: EdgeIndex,
    a: Vec3,
    b: Vec3,
    visibility: Visibility,
) -> Option<()> {
    let t = trace_transform(a, b)?;
    commands.spawn((
        Mesh3d(mesh),
        BaseMaterial(material.clone()),
        MeshMaterial3d(material),
        TraceRef(trace_index),
        Hovered::default(),
        t,
        visibility,
    ));
    Some(())
}

fn spawn_node(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    node_index: NodeIndex,
    pos: Vec3,
    visibility: Visibility,
) {
    commands.spawn((
        Mesh3d(mesh),
        BaseMaterial(material.clone()),
        MeshMaterial3d(material),
        Transform::from_translation(pos),
        NodeRef(node_index),
        Hovered::default(),
        visibility,
    ));
}

fn animate_walls<S: SimulationState>(
    query: Query<(&TraceRef, &Mesh3d)>,
    pcb: Res<PCB<S>>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for (trace_index, mesh3d) in &query {
        let (trace, start, end) = match pcb.get_trace_and_endpoints(trace_index.0) {
            Some(l) => l,
            None => continue,
        };

        let len = dist(start.coordinates, end.coordinates) as f32;

        let heights: Vec<f32> = trace.cell_voltages().map(|v| v as f32).collect();

        if let Some(mut mesh) = meshes.get_mut(&mesh3d.0) {
            *mesh = wall_mesh(
                &heights,
                trace_depth(trace.impedance),
                len,
                pcb.pcb_thickness as f32,
            );
        }
    }
}

fn wall_mesh(heights: &[f32], depth: f32, len: f32, pcb_thickness: f32) -> Mesh {
    let mut positions: Vec<Vec3> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();

    let cell_length = len / (heights.len().max(2) - 1) as f32;

    // TODO 1: for each cell, push its 4 points, in our order:
    //         front bottom, front top, back bottom, back top
    //         (front is z = +depth/2, back is z = -depth/2)
    for (i, h) in heights.iter().enumerate() {
        let calc_pos = |front: bool| -> [Vec3; 2] {
            let init = Vec3::ZERO.with_x(i as f32 * cell_length);
            let base = init
                .with_z(depth / if front { 2.0 } else { -2.0 })
                .with_y(pcb_thickness / 2.0 + 0.1);

            let mut pos = [base.with_y(-base.y), base];

            // The bottom point must stay first, or the triangles would face inwards.
            if *h < 0.0 {
                pos[0].y += *h;
            } else {
                pos[1].y += *h;
            }

            pos
        };

        for p in calc_pos(true)
            .into_iter()
            .chain(calc_pos(false).into_iter())
        {
            positions.push(p);
            colors.push(voltage_color(p.y, 1.5));
        }
    }

    // TODO 2: for each gap between cells, push the indices of its
    //         6 triangles: 2 front, 2 back, 2 top
    for i in 0..(heights.len() - 1) {
        let offset = (i * 4) as u32;
        let side_ind = [
            [4, 1, 0], // front 1
            [4, 5, 1], // front 2
        ];
        let upper_ind = [
            [1, 5, 3], // top 1
            [5, 7, 3], // top 2
        ];
        let it = side_ind
            .into_iter()
            .flat_map(|tri| {
                tri.into_iter()
                    .chain(tri.into_iter().rev().map(|ii| ii + 2))
            })
            .chain(upper_ind.into_iter().flat_map(|tri| {
                tri.into_iter()
                    .chain(tri.into_iter().rev().map(|ii| ii - 1))
            }));

        for j in it {
            indices.push(offset + j);
        }
    }

    let end_cap = [[0, 1, 3], [0, 3, 2]];

    for t in end_cap {
        for i in t {
            indices.push(i);
        }
        for i in t.into_iter().rev() {
            indices.push((heights.len() as u32 - 1) * 4 + i);
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_indices(Indices::U32(indices))
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_duplicated_vertices()
    .with_computed_flat_normals()
}

fn voltage_color(v: f32, max_abs: f32) -> [f32; 4] {
    let blue = LinearRgba::rgb(0.0, 0.0, 1.0);
    let red = LinearRgba::rgb(1.0, 0.0, 0.0);
    let white = LinearRgba::WHITE;

    let end = if v > 0.0 { red } else { blue };

    let t = (v.abs() / max_abs).min(1.0);

    white.mix(&end, t).to_f32_array()
}

fn trace_depth(impedance: f64) -> f32 {
    0.5
}

fn pcb_to_world(coord: Coord) -> Vec3 {
    Vec3 {
        x: coord.0 as f32,
        y: 0.0,
        z: coord.1 as f32,
    }
}

fn world_to_pcb(pos: Vec3) -> Coord {
    (pos.x as f64, pos.z as f64)
}

fn drag_node(
    drag: On<PointerDrag>, // the event: which entity, where the cursor is
    nodes: Query<&NodeRef>,
    camera: Single<(&Camera, &GlobalTransform)>,
    pcb: Option<ResMut<PCB<Editable>>>, // None while the simulation runs
) {
    if drag.button != PointerButton::Primary {
        return;
    }

    let Some(mut pcb) = pcb else { return };

    // TODO 1: get the NodeRef of drag.entity, or return if it has none
    let Ok(node_index) = nodes.get(drag.entity).map(|e| e.0) else {
        return;
    };

    let (camera, camera_transform) = *camera;
    let Ok(ray) = camera.viewport_to_world(camera_transform, drag.pointer.position) else {
        return;
    };

    // Use the height of the pad's top, since that's what the user grabs.
    let pad_top = Vec3::ZERO.with_y((PAD_EXTRA_HEIGHT + pcb.pcb_thickness as f32) / 2.0);
    let Some(point) =
        ray.plane_intersection_point(pad_top, InfinitePlane3d::new(Vec3::ZERO.with_y(1.0)))
    else {
        return;
    };

    // TODO 3: update the node's coordinates in the PCB
    pcb.update_node(node_index, |n| n.coordinates = world_to_pcb(point));
}

/// Picks the material of every trace and node. Hovered wins over selected, and
/// otherwise the part gets its own `BaseMaterial`.
fn update_part_materials(
    mut parts: Query<
        (
            &Hovered,
            Has<Selected>,
            &BaseMaterial,
            &mut MeshMaterial3d<StandardMaterial>,
        ),
        Or<(QueryWith<TraceRef>, QueryWith<NodeRef>)>,
    >,
    materials: Res<BoardMaterials>,
) {
    for (hovered, is_selected, base, mut material) in &mut parts {
        let wanted = if hovered.get() {
            &materials.hovered
        } else if is_selected {
            &materials.selected
        } else {
            &base.0
        };

        if material.0 != *wanted {
            material.0 = wanted.clone();
        }
    }
}

fn toggle_select(
    parts: Query<(Entity, &Hovered, Has<Selected>), Or<(QueryWith<TraceRef>, QueryWith<NodeRef>)>>,
    mut commands: Commands,
) {
    for (entity, hovered, is_selected) in &parts {
        if hovered.get() {
            if is_selected {
                commands.entity(entity).remove::<Selected>();
            } else {
                commands.entity(entity).insert(Selected);
            }
        }
    }
}

fn remove_all_selection(
    parts: Query<Entity, (Or<(QueryWith<TraceRef>, QueryWith<NodeRef>)>,)>,
    hover_map: Res<HoverMap>,
    mut commands: Commands,
) {
    let Some(hits) = hover_map.get(&PointerId::Mouse) else {
        return;
    };

    if hits
        .into_iter()
        .filter(|e| parts.get(*e.0).is_ok())
        .next()
        .is_some()
    {
        return;
    }

    for entity in parts {
        commands.entity(entity).remove::<Selected>();
    }
}

fn sync_node_material(
    mut parts: Query<(&NodeRef, &mut BaseMaterial)>,
    pcb: Res<PCB<Editable>>,
    materials: Res<BoardMaterials>,
) {
    for (node_ref, mut base) in &mut parts {
        let node_index = node_ref.0;

        let Some(node) = pcb.get_graph().node_weight(node_index) else {
            continue;
        };

        let mat = match node.element {
            Some(Element::RToGND(_)) => &materials.resistor,
            Some(Element::Source { .. }) => &materials.electrical_source,
            None => &materials.white,
        };

        base.0 = mat.clone();
    }
}

fn report_elements(
    traces: Query<(&TraceRef, &Hovered, Has<Selected>)>,
    nodes: Query<(&NodeRef, &Hovered, Has<Selected>)>,
    mut elements: ResMut<SelectedElements>,
) {
    let mut hovered = None;

    let mut selected_traces = Vec::new();
    let mut selected_nodes = Vec::new();

    for (trace, h, selected) in &traces {
        if h.get() && hovered.is_none() {
            hovered = Some(TraceOrNode::Trace(trace.0));
        }
        if selected {
            selected_traces.push(trace.0);
        }
    }

    for (node, h, selected) in &nodes {
        if h.get() && hovered.is_none() {
            hovered = Some(TraceOrNode::Node(node.0));
        }
        if selected {
            selected_nodes.push(node.0);
        }
    }

    // Only counts as a change if something is different. Otherwise the sidebar would be rebuilt
    // on every frame, and its buttons couldn't be clicked.
    elements.set_if_neq(SelectedElements {
        traces: selected_traces,
        nodes: selected_nodes,
        hovered,
    });
}
