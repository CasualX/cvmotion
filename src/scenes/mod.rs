use cvmath::*;
use crate::svg::*;

mod a;
mod b;

pub use a::SceneA;
pub use b::SceneB;

pub enum Scene {
	A(SceneA),
	B(SceneB),
}

impl Scene {
	pub fn a() -> Scene {
		Scene::A(SceneA::new())
	}

	pub fn b() -> Scene {
		Scene::B(SceneB::new())
	}

	pub fn draw(&self, time: f32) -> String {
		match self {
			Scene::A(scene) => scene.draw(time),
			Scene::B(scene) => scene.draw(time),
		}
	}
}
