use crate::renderer::{asset::AssetManager, math::transform::Transform};

use super::{camera::Camera, light::{directional::DirectionalLight, point::PointLight, Light}, Scene};
use glam::{Quat, Vec3};
use serde_json::Value;

impl Scene {
    pub fn load_scene(asset_manager: &mut AssetManager) -> Self {
        let json_path = std::path::absolute("assets/settings.json").unwrap();
        println!("Absolute path: {:?}", json_path);
        let json_str = std::fs::read_to_string(json_path).unwrap();
        let parsed: Value = serde_json::from_str(&json_str.to_string()).unwrap();
        
        let scene_path = parsed["scene"].as_str().unwrap();
        let scene_path = std::path::absolute(format!("assets/{}", scene_path)).unwrap();
        println!("{:?}", scene_path);
        let objects = asset_manager.load_gltf(scene_path.to_str().unwrap()).unwrap();
        
        let camera = Camera::new(
            Transform {
                position: Vec3::new(
                    parsed["camera"]["position"][0].as_f64().unwrap() as f32,
                    parsed["camera"]["position"][1].as_f64().unwrap() as f32,
                    parsed["camera"]["position"][2].as_f64().unwrap() as f32,
                ),
                rotation: Quat::from_axis_angle(
                    Vec3::new(
                        parsed["camera"]["direction"][0].as_f64().unwrap() as f32,
                        parsed["camera"]["direction"][1].as_f64().unwrap() as f32,
                        parsed["camera"]["direction"][2].as_f64().unwrap() as f32,
                    ),
                    0.0
                ),
                ..Default::default()
            },
            1.0,
            parsed["camera"]["fov"].as_f64().unwrap().to_radians() as f32,
            parsed["camera"]["near"].as_f64().unwrap() as f32,
            parsed["camera"]["far"].as_f64().unwrap() as f32,
            parsed["camera"]["move speed"].as_f64().unwrap() as f32,
            parsed["camera"]["turn speed"].as_f64().unwrap().to_radians() as f32,
        );

        let mut lights = Vec::<Light>::new();

        for light in parsed["lights"].as_array().unwrap() {
            match light["type"].as_str().unwrap() {
                "directional" => lights.push(DirectionalLight::new(
                    Vec3::new(
                        light["direction"][0].as_f64().unwrap() as f32,
                        light["direction"][1].as_f64().unwrap() as f32,
                        light["direction"][2].as_f64().unwrap() as f32,
                    ),
                    Vec3::new(
                        light["color"][0].as_f64().unwrap() as f32,
                        light["color"][1].as_f64().unwrap() as f32,
                        light["color"][2].as_f64().unwrap() as f32,
                    ),
                    light["intensity"].as_f64().unwrap() as f32,
                ).into()),
                "point" => lights.push(PointLight::new(
                    Vec3::new(
                        light["position"][0].as_f64().unwrap() as f32,
                        light["position"][1].as_f64().unwrap() as f32,
                        light["position"][2].as_f64().unwrap() as f32,
                    ),
                    Vec3::new(
                        light["color"][0].as_f64().unwrap() as f32,
                        light["color"][1].as_f64().unwrap() as f32,
                        light["color"][2].as_f64().unwrap() as f32,
                    ),
                    light["intensity"].as_f64().unwrap() as f32,
                ).into()),
                _ => {}
            }
        }

        Scene {
            objects,
            camera,
            lights
        } 
    }
}
