
use bevy::app::Plugin;
use bevy::{
    prelude::*,
};
pub mod remote_control;
pub mod prelude {
    use bevy::prelude::{InheritedVisibility, Visibility, Resource, Handle, Image, Color, Component};
use bevy_ecs::event::Event;

    #[derive(Debug, Component)]
    pub struct NavigatorMarker;

    #[derive(Debug, Default, Clone, Copy, PartialEq, Component)]
    //#[require(Visibility, InheritedVisibility)]
    pub struct Replicated;

#[derive(Debug, Resource)]
pub struct EnvironmentLighting {
    pub intensity: f32,
    pub diffuse: Handle<Image>,
    pub specular: Handle<Image>,
    pub skybox_color: Option<Color>,
}
/// Stub for the joystick button enum
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoystickButton {
    Y,       
    TR,
    TL,
    Back,
    Unknown, // Fallback variant
}

/// Stub for the observer event trigger
#[derive(Event, Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlobalActivate {
    pub button: JoystickButton,
}

}



/// Primary entry point for your application
///
/// As this is a multiprocess application, we need to steal control from normal execution paths.
/// This function takes care of this for you; pass in a plugin that defines your application.
/// See examples for demonstrations of this approach.
///
pub fn run(user_plugin: impl Plugin) -> bevy::app::AppExit {
        App::new().add_plugins(user_plugin)
        .run()
}