//! # Utils
//!
//! Here are some crate utils, stretching from `Axis3D` all the way to `TransformLogger`.

pub mod acceleration;

use avian3d::dynamics::rigid_body::{AngularVelocity, LinearVelocity};
use bevy::prelude::*;
use serde::Deserialize;

pub(crate) const METRES_TO_FEET: f32 = 3.28084;
pub(crate) const M_S_TO_KTS: f32 = 1.943844;

#[derive(Reflect, Deserialize, Debug, Default, PartialEq)]
pub enum Axis3D {
    X,
    /// Up
    #[default]
    Y,
    Z,
}

#[derive(Copy, Clone, PartialEq, Deserialize, Debug, Default, Reflect)]
pub struct Coord {
    pub lat: f32,
    pub lon: f32,
}

impl Coord {
    pub fn from(lat: f32, lon: f32) -> Self {
        Self { lat, lon }
    }
}

#[derive(Component)]
pub struct DespawnAfter(pub Timer);

impl DespawnAfter {
    pub(super) fn tick_despawn_after_timers(
        mut query: Query<(Entity, &mut Self)>,
        time: Res<Time>,
        mut commands: Commands,
    ) {
        let delta = time.delta();
        query.iter_mut().for_each(|(entity, mut t)| {
            t.0.tick(delta);

            if t.0.is_finished() {
                commands.entity(entity).despawn();
            }
        });
    }
}

#[derive(Default, Clone, Copy, Debug, Reflect)]
pub struct Sides<T> {
    pub left: T,
    pub right: T,
}

pub trait ToSides {
    fn left_right(self) -> Sides<f32>;
}
impl ToSides for f32 {
    fn left_right(self) -> Sides<f32> {
        Sides {
            left: self,
            right: self,
        }
    }
}

#[derive(Component)]
pub struct TransformLogger;

pub fn print_transforms(
    transforms: Query<(&LinearVelocity, &AngularVelocity, &Transform), With<TransformLogger>>,
) {
    for (lin_vel, ang_vel, transform) in transforms {
        info!("Transform: {transform:#?}");
        info!("Linear Velocity: {lin_vel:#?}");
        info!("Angular Velocity: {ang_vel:#?}");
    }
}
