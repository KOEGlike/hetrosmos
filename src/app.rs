use bevy::{
    asset::{AssetMetaCheck, RenderAssetUsages},
    mesh::{Indices, PrimitiveTopology},
    prelude::{With as QueryWith, *},
    render::render_resource::encase::private::Length,
    window::WindowResolution,
};
use leptos::{leptos_dom::logging::console_log, prelude::*};
use leptos_bevy_canvas::prelude::*;
use petgraph::graph::EdgeIndex;

use crate::simulation::{Editable, PCB, dist, test_board};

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
        app.insert_resource(test_board());
        app.add_systems(Startup, setup);
    }
}

#[derive(Component)]
struct TraceRef(EdgeIndex);

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    pcb: Res<PCB<Editable>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(5.0, 5.0, 5.0).looking_at(
            Vec3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            Vec3::Y,
        ),
    ));
    let pad_mesh = meshes.add(Sphere::new(0.1));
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
            0.5,
            dist(start.coordinates, end.coordinates) as f32,
        ));
    }

    commands.spawn((PointLight::default(), Transform::from_xyz(0.0, 6.0, 4.0)));
}

fn trace_transform(a: Vec3, b: Vec3) -> (Transform, f32) {
    let len = ((a.x - b.x).powi(2) + (a.z - b.z).powi(2)).sqrt();
    let rot_pos = Transform::from_translation((a + b) / 2.0)
        .with_rotation(Quat::from_rotation_arc(Vec3::X, (b - a).normalize()));
    (rot_pos, len)
}

fn spawn_trace(
    commands: &mut Commands,
    trace_mesh: Handle<Mesh>,
    pad_mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    visibility: Visibility,
    a: Vec3,
    b: Vec3,
) {
    let (rot_pos, len) = trace_transform(a, b);
    commands
        .spawn((rot_pos, visibility))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d(trace_mesh),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(Vec3::ZERO.with_x(-len / 2.0)),
            ));
            parent.spawn((
                Mesh3d(pad_mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(Vec3::ZERO.with_x(len / 2.0)),
            ));
            parent.spawn((
                Mesh3d(pad_mesh),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(Vec3::ZERO.with_x(-len / 2.0)),
            ));
        });
}

fn wall_mesh(heights: &[f32], depth: f32, len: f32) -> Mesh {
    let mut positions: Vec<Vec3> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    let mut colors: Vec<[f32; 4]> = Vec::new();

    let cell_length = len / (heights.len() as f32 - 1.0);

    // TODO 1: for each cell, push its 4 points, in our order:
    //         front bottom, front top, back bottom, back top
    //         (front is z = +depth/2, back is z = -depth/2)
    for (i, h) in heights.iter().enumerate() {
        let init = Vec3::ZERO.with_x(i as f32 * cell_length);

        let front = init.with_z(depth / 2.0);
        positions.push(front);
        positions.push(front.with_y(*h));

        let back = init.with_z(-depth / 2.0);
        positions.push(back);
        positions.push(back.with_y(*h));
    }

    // TODO 2: for each gap between cells, push the indices of its
    //         6 triangles: 2 front, 2 back, 2 top
    for i in 0..(heights.len() - 1) {
        let offset = (i * 4) as u32;
        let ind = [
            4, 1, 0, // front 1
            4, 5, 1, // front 2
            2, 3, 6, // back 1
            3, 7, 6, // back 2
            1, 5, 3, // top 1
            5, 7, 3, // top 2
        ];
        for j in ind {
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

    for h in heights {
        let v = voltage_color(*h, 0.0, 3.0);
        let min = voltage_color(0.0, 0.0, 3.0);
        for i in 0..4 {
            colors.push(if i % 2 == 0 { min } else { v });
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

fn voltage_color(v: f32, min: f32, max: f32) -> [f32; 4] {
    let blue = LinearRgba::rgb(0.0, 0.0, 1.0);
    let red = LinearRgba::rgb(1.0, 0.0, 0.0);

    let t = (v - min) / (max - min);

    blue.mix(&red, t).to_f32_array()
}
