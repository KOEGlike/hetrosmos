use crate::camera_input::CustomInputPlugin;
use crate::simulation::{Coord, Editable, PCB, Running, SimulationState, dist, test_board};
use bevy::ecs::relationship::RelationshipSourceCollection;
use bevy::input::common_conditions::input_just_pressed;
use bevy::{
    asset::{AssetMetaCheck, RenderAssetUsages},
    camera_controller::pan_orbit_camera::prelude::*,
    mesh::{Indices, PrimitiveTopology},
    prelude::{With as QueryWith, *},
    window::WindowResolution,
};
use leptos::{leptos_dom::logging::console_log, prelude::*};
use leptos_bevy_canvas::prelude::*;
use petgraph::graph::{EdgeIndex, NodeIndex};
use petgraph::visit::IntoNodeReferences;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <div class="h-screen w-screen">
            <BevyCanvas init=move || { init_bevy_app() } />
        </div>

    }
}

fn init_bevy_app() -> App {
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
            Update,
            sync_transforms.run_if(resource_exists_and_changed::<PCB<Editable>>),
        );

        app.add_systems(
            FixedUpdate,
            step_simulation.run_if(resource_exists::<PCB<Running>>),
        );

        app.add_systems(
            Update,
            toggle_simulation.run_if(input_just_pressed(KeyCode::Space)),
        );

        app.add_observer(lock_camera);
        app.add_observer(unlock_camera);
        app.add_observer(drag_node);
    }
}

#[derive(Component)]
struct TraceRef(EdgeIndex);

#[derive(Component)]
struct NodeRef(NodeIndex);

fn toggle_simulation(world: &mut World) {
    if let Some(pcb) = world.remove_resource::<PCB<Editable>>() {
        world.insert_resource(pcb.simulate());
        return;
    }

    if let Some(pcb) = world.remove_resource::<PCB<Running>>() {
        world.insert_resource(pcb.edit());
        return;
    }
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

    let material = materials.add(Color::WHITE);

    let graph = pcb.get_graph();

    for t in graph.edge_indices() {
        let (trace, start, end) = match pcb.get_trace_and_endpoints(t) {
            Some(l) => l,
            None => continue,
        };

        let heights: Vec<f32> = trace.cell_voltages().map(|v| v as f32).collect();

        let mesh = meshes.add(wall_mesh(
            &heights,
            trace_depth(trace.impedance),
            dist(start.coordinates, end.coordinates) as f32,
        ));

        spawn_trace(
            &mut commands,
            mesh,
            material.clone(),
            t,
            pcb_to_world(start.coordinates),
            pcb_to_world(end.coordinates),
            Visibility::default(),
        );
    }

    let pad_mesh = meshes.add(Sphere::new(0.1));
    for (node_index, node) in graph.node_references() {
        spawn_node(
            &mut commands,
            pad_mesh.clone(),
            material.clone(),
            node_index,
            pcb_to_world(node.coordinates),
            Visibility::default(),
        );
    }

    commands.spawn((PointLight::default(), Transform::from_xyz(0.0, 6.0, 4.0)));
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
            *mesh = wall_mesh(&heights, trace_depth(trace.impedance), len);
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
        MeshMaterial3d(material),
        TraceRef(trace_index),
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
        MeshMaterial3d(material),
        Transform::from_translation(pos),
        NodeRef(node_index),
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
            *mesh = wall_mesh(&heights, trace_depth(trace.impedance), len);
        }
    }
}

fn wall_mesh(heights: &[f32], depth: f32, len: f32) -> Mesh {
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
            let base = init.with_z(depth / if front { 2.0 } else { -2.0 });
            let mut pos = [base, base.with_y(*h)];

            if *h < 0.0 {
                pos.reverse();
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
    let Some(mut pcb) = pcb else { return };

    // TODO 1: get the NodeRef of drag.entity, or return if it has none
    let Ok(node_index) = nodes.get(drag.entity).map(|e| e.0) else {
        return;
    };

    let (camera, camera_transform) = *camera;
    let Ok(ray) = camera.viewport_to_world(camera_transform, drag.pointer.position) else {
        return;
    };

    // TODO 2: find the point on the board that the ray hits
    let Some(point) =
        ray.plane_intersection_point(Vec3::ZERO, InfinitePlane3d::new(Vec3::ZERO.with_y(1.0)))
    else {
        return;
    };

    // TODO 3: update the node's coordinates in the PCB
    pcb.update_node(node_index, |n| n.coordinates = world_to_pcb(point));
}
