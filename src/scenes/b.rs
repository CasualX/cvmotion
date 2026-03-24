use super::*;

const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 960.0;
const PADDING: f32 = 64.0;
const GRID_RADIUS: i32 = 20;
const AXIS_EXTENT: f32 = GRID_RADIUS as f32 + 1.0;
const ARROW_HEAD: f32 = 10.0;
const DURATION: f32 = 6.0;
const INPUT_GRID_COLOR: &str = "#25323D";
const INPUT_AXIS_COLOR: &str = "#5F7382";
const INPUT_LABEL_COLOR: &str = "#8FA3B1";
const TRANSFORMED_GRID_COLOR: &str = "#2C6570";
const TRANSFORMED_AXIS_COLOR: &str = "#63B5C4";
const TRANSFORMED_LABEL_COLOR: &str = "#8ED6DD";
const PANEL_FILL: &str = "#121A22";
const PANEL_STROKE: &str = "#243645";

pub struct Stage {
	pub name: &'static str,
	pub transform: Transform2f,
}

#[derive(Copy, Clone)]
struct View {
	transform: Transform2f,
}

impl View {
	fn screen(self, point: Vec2f) -> Vec2f {
		self.transform * point
	}
}

pub struct SceneB {
	duration: f32,
	stages: Vec<Stage>,
	view: View,
	samples: Vec<Vec2f>,
}

impl SceneB {
	pub fn new() -> SceneB {
		SceneB::with_stages(default_stages())
	}

	pub fn with_stages(stages: Vec<Stage>) -> SceneB {
		let samples = sample_points(GRID_RADIUS);
		let view = build_view(&samples, &stages, GRID_RADIUS);
		SceneB {
			duration: DURATION,
			stages,
			view,
			samples,
		}
	}

	pub fn set_stages(&mut self, stages: Vec<Stage>) {
		self.view = build_view(&self.samples, &stages, GRID_RADIUS);
		self.stages = stages;
	}

	pub fn draw(&self, time: f32) -> String {
		let (transform, stage_index, stage_t) = self.transform_at(time);

		let mut svg = SvgWriter::new(WIDTH, HEIGHT);
		draw_background(&mut svg);
		draw_input_grid(&mut svg, &self.view, GRID_RADIUS);
		draw_input_axes(&mut svg, &self.view);
		draw_transformed_grid(&mut svg, &self.view, transform, GRID_RADIUS);
		draw_transformed_axes(&mut svg, &self.view, transform);
		draw_unit_square(&mut svg, &self.view, transform);
		draw_stage_panel(&mut svg, time, &self.stages, stage_index, stage_t, self.samples.len());

		svg.close()
	}

	fn transform_at(&self, time: f32) -> (Transform2f, Option<usize>, f32) {
		if self.stages.is_empty() {
			return (Transform2f::IDENTITY, None, 0.0);
		}

		let segment = self.duration / self.stages.len() as f32;
		let stage_index = ((time / segment) as usize).min(self.stages.len() - 1);
		let stage_start = stage_index as f32 * segment;
		let stage_t = ((time - stage_start) / segment).clamp(0.0, 1.0);
		let source = composed_transform(&self.stages[..stage_index]);
		let target = source * self.stages[stage_index].transform;
		(lerp(source, target, stage_t), Some(stage_index), stage_t)
	}
}

fn default_stages() -> Vec<Stage> {
	// let transform = Transform2f::rotation(Angle::deg(45.0)).around(Vec2f(5.0, 5.0));

	// let transform =
	// 	Transform2f::reflection(Plane2(Vec2f(0.0, 1.0), 0.0)) *
	// 	Transform2f::rotation(Angle::deg(28.0)) *
	// 	Transform2f::translation(Vec2f(1.0, -1.0)) *
	// 	Transform2f::skewing(Vec2f(0.45, -0.2)) *
	// 	Transform2f::scaling(Vec2f(1.35, 0.75));

	vec![
		Stage { name: "reflection", transform: Transform2f::reflection(Plane2(Vec2f(0.0, 1.0), 0.0)) },
		Stage { name: "rotation", transform: Transform2f::rotation(Angle::deg(28.0)) },
		Stage { name: "translation", transform: Transform2f::translation(Vec2f(1.0, -1.0)) },
		Stage { name: "skewing", transform: Transform2f::skewing(Vec2f(0.45, -0.2)) },
		Stage { name: "scaling", transform: Transform2f::scaling(Vec2f(1.35, 0.75)) },

		// Stage { name: "translation", transform: Transform2f::translation(Vec2f(5.0, 5.0)) },
		// Stage { name: "rotation", transform: Transform2f::rotation(Angle::deg(45.0)) },
		// Stage { name: "translation", transform: Transform2f::translation(Vec2f(-5.0, -5.0)) },

		// Stage { name: "combined", transform },
	]
}

fn composed_transform(stages: &[Stage]) -> Transform2f {
	stages.iter().fold(Transform2f::IDENTITY, |transform, stage| transform * stage.transform)
}

fn sample_points(grid_radius: i32) -> Vec<Vec2f> {
	let mut points = Vec::with_capacity(((grid_radius * 2 + 1) * (grid_radius * 2 + 1)) as usize);
	for y in -grid_radius..=grid_radius {
		for x in -grid_radius..=grid_radius {
			points.push(Vec2f(x as f32, y as f32));
		}
	}
	points
}

fn build_view(samples: &[Vec2f], stages: &[Stage], grid_radius: i32) -> View {
	let mut bounds = Bounds2::EMPTY;

	for &sample in samples {
		bounds = bounds.include(sample);
		let mut transform = Transform2f::IDENTITY;
		for stage in stages {
			transform *= stage.transform;
			bounds = bounds.include(transform * sample);
		}
	}

	for axis in [
		Vec2f(-AXIS_EXTENT, 0.0),
		Vec2f(AXIS_EXTENT, 0.0),
		Vec2f(0.0, -AXIS_EXTENT),
		Vec2f(0.0, AXIS_EXTENT),
		Vec2f::ZERO,
	] {
		bounds = bounds.include(axis);
	}

	let mut transform = Transform2f::IDENTITY;
	for stage in stages {
		transform *= stage.transform;
		for axis in [
			Vec2f(-AXIS_EXTENT, 0.0),
			Vec2f(AXIS_EXTENT, 0.0),
			Vec2f(0.0, -AXIS_EXTENT),
			Vec2f(0.0, AXIS_EXTENT),
			Vec2f::ZERO,
			Vec2f::X,
			Vec2f::Y,
		] {
			bounds = bounds.include(transform * axis);
		}
	}

	let margin = (grid_radius as f32 * 0.2).max(0.75);
	bounds = bounds.include(Vec2f::dup(margin));
	bounds = bounds.include(Vec2f::dup(margin));

	let span = bounds.size();
	let scale_x = (WIDTH - PADDING * 2.0) / span.x;
	let scale_y = (HEIGHT - PADDING * 2.0) / span.y;
	let scale = scale_x.min(scale_y);

	View {
		transform: Transform2f::translation(Vec2f(WIDTH * 0.5, HEIGHT * 0.5))
			* Transform2f::scaling(Vec2f(scale, -scale))
			* Transform2f::translation(-bounds.center()),
	}
}

fn draw_background(svg: &mut SvgWriter) {
	svg.rect(Bounds2(Point2(0.0, 0.0), Point2(WIDTH, HEIGHT)))
		.fill("#11161C");
}

fn draw_input_grid(svg: &mut SvgWriter, view: &View, grid_radius: i32) {
	for y in -grid_radius..=grid_radius {
		svg.polyline((-grid_radius..=grid_radius).map(|x| view.screen(Vec2f(x as f32, y as f32))))
			.stroke(INPUT_GRID_COLOR)
			.stroke_width(0.9)
			.fill("none");
	}

	for x in -grid_radius..=grid_radius {
		svg.polyline((-grid_radius..=grid_radius).map(|y| view.screen(Vec2f(x as f32, y as f32))))
			.stroke(INPUT_GRID_COLOR)
			.stroke_width(0.9)
			.fill("none");
	}
}

fn draw_input_axes(svg: &mut SvgWriter, view: &View) {
	draw_axis_pair(svg, view, |point| point, INPUT_AXIS_COLOR, INPUT_LABEL_COLOR, 1.35, "x", "y");
}

fn draw_transformed_grid(svg: &mut SvgWriter, view: &View, transform: Transform2f, grid_radius: i32) {
	for y in -grid_radius..=grid_radius {
		svg.polyline((-grid_radius..=grid_radius).map(|x| view.screen(transform * Vec2f(x as f32, y as f32))))
			.stroke(TRANSFORMED_GRID_COLOR)
			.stroke_width(1.1)
			.stroke_opacity(0.92)
			.fill("none");
	}

	for x in -grid_radius..=grid_radius {
		svg.polyline((-grid_radius..=grid_radius).map(|y| view.screen(transform * Vec2f(x as f32, y as f32))))
			.stroke(TRANSFORMED_GRID_COLOR)
			.stroke_width(1.1)
			.stroke_opacity(0.92)
			.fill("none");
	}
}

fn draw_transformed_axes(svg: &mut SvgWriter, view: &View, transform: Transform2f) {
	draw_axis_pair(svg, view, |point| transform * point, TRANSFORMED_AXIS_COLOR, TRANSFORMED_LABEL_COLOR, 1.55, "T(x)", "T(y)");
}

fn draw_axis_pair(
	svg: &mut SvgWriter,
	view: &View,
	map: impl Fn(Vec2f) -> Vec2f,
	axis_color: &str,
	label_color: &str,
	axis_width: f32,
	x_label: &str,
	y_label: &str,
) {
	let x0 = view.screen(map(Vec2f(-AXIS_EXTENT, 0.0)));
	let x1 = view.screen(map(Vec2f(AXIS_EXTENT, 0.0)));
	let y0 = view.screen(map(Vec2f(0.0, -AXIS_EXTENT)));
	let y1 = view.screen(map(Vec2f(0.0, AXIS_EXTENT)));

	svg.arrow(x0, x1, ARROW_HEAD).stroke(axis_color).stroke_width(axis_width).stroke_opacity(0.95);
	svg.arrow(y0, y1, ARROW_HEAD).stroke(axis_color).stroke_width(axis_width).stroke_opacity(0.95);
	svg.text(x1 + Vec2(10.0, -6.0), x_label).fill(label_color).font_size(14.0);
	svg.text(y1 + Vec2(10.0, -6.0), y_label).fill(label_color).font_size(14.0);
}

fn draw_unit_square(svg: &mut SvgWriter, view: &View, transform: Transform2f) {
	let corners = [
		Vec2f(0.0, 0.0),
		Vec2f(1.0, 0.0),
		Vec2f(1.0, 1.0),
		Vec2f(0.0, 1.0),
		Vec2f(0.0, 0.0),
	];
	svg.polyline(corners.into_iter().map(|point| view.screen(transform * point)))
		.stroke("#FF8A5B")
		.stroke_width(2.0)
		.fill("none");

	let transformed_origin = view.screen(transform * Vec2f::ZERO);
	svg.circle(Circle(transformed_origin, 4.0)).fill("#FF8A5B");
}

fn draw_stage_panel(
	svg: &mut SvgWriter,
	time: f32,
	stages: &[Stage],
	stage_index: Option<usize>,
	stage_t: f32,
	sample_count: usize,
) {
	let panel = Bounds2(Point2(22.0, 22.0), Point2(760.0, 144.0));
	svg.rect(panel)
		.fill(PANEL_FILL)
		.fill_opacity(0.92)
		.stroke(PANEL_STROKE)
		.stroke_width(1.0);

	svg.text(Point2(40.0, 50.0), "SceneB :: staged Transform2 interpolation")
		.fill("#F5F7FA")
		.font_size(22.0);
	let active_step = stage_index.map(|index| index + 1).unwrap_or(0);
	svg.text(Point2(40.0, 78.0), &format!("time {:.2}s   step {}/{}   local {:.2}   samples {}", time, active_step, stages.len(), stage_t, sample_count))
		.fill("#8ED6DD")
		.font_size(15.0);

	let mut x = 40.0;
	let y = 112.0;
	for (index, stage) in stages.iter().enumerate() {
		let color = if stage_index == Some(index) { "#FF8A5B" }
		else if stage_index.is_some_and(|active| index < active) { "#C6D0DB" }
		else { "#72879A" };
		let label = if stage_index == Some(index) {
			format!("{} {:.0}%", stage.name, stage_t * 100.0)
		}
		else {
			stage.name.to_string()
		};
		svg.text(Point2(x, y), &label)
			.fill(color)
			.font_size(15.0)
			.font_family("ui-monospace, SFMono-Regular, Consolas, monospace");
		x += (stage.name.len() + 5) as f32 * 8.7;

		if index + 1 < stages.len() {
			x += 26.0;
		}
	}
}
