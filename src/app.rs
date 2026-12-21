use bevy::{
    asset::AssetMetaCheck,
    prelude::{With as QueryWith, *},
    window::WindowResolution,
};
use leptos::{leptos_dom::logging::console_log, prelude::*};
use leptos_bevy_canvas::prelude::*;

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
    .add_systems(Startup, add_people)
    .add_systems(Update, (update, greet).chain());

    app
}

#[derive(Component)]
struct Person;

#[derive(Component)]
struct Name(String);

fn add_people(mut commands: Commands) {
    commands.spawn((Person, Name("John".to_string())));
    commands.spawn((Person, Name("Jona".to_string())));
    commands.spawn((Person, Name("Jane".to_string())));
}

fn greet(query: Query<&Name, QueryWith<Person>>) {
    for name in &query {
        console_log(&format!("hello {}", name.0));
    }
}

fn update(mut query: Query<&mut Name, QueryWith<Person>>) {
    for mut name in &mut query {
        if name.0 == "Jona" {
            name.0 = "Mrs. Jona".to_string();
            break;
        }
    }
}
