use cvmath::*;

mod svg;
mod scenes;

use scenes::Scene;

#[link(wasm_import_module = "timeline")]
unsafe extern "C" {
	fn sceneDrawResult(s: *const u8, len: usize);
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sceneCreateA() -> *mut Scene {
	Box::into_raw(Box::new(Scene::a()))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sceneCreateB() -> *mut Scene {
	Box::into_raw(Box::new(Scene::b()))
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sceneDestroy(scene: *mut Scene) {
	if !scene.is_null() {
		drop(unsafe { Box::from_raw(scene) });
	}
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sceneDraw(scene: *mut Scene, time: f32) {
	if scene.is_null() {
		return;
	}
	let scene = unsafe { &*scene };
	let svg = scene.draw(time);
	unsafe {
		sceneDrawResult(svg.as_ptr(), svg.len());
	}
}
