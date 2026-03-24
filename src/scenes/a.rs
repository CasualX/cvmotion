use super::*;

const WIDTH: f32 = 960.0;
const HEIGHT: f32 = 540.0;
const DURATION: f32 = 6.0;

pub struct SceneA {
	duration: f32,
}

impl SceneA {
	pub fn new() -> SceneA {
		SceneA { duration: DURATION }
	}

	pub fn draw(&self, time: f32) -> String {
		let time = time.max(0.0);
		let phase = (time / self.duration).rem_euclid(1.0);
		let angle = Angle::TAU * phase;
		let orbit = Polar(115.0, angle).vec2();
		let center = Point2(WIDTH * 0.5, HEIGHT * 0.56);
		let mover = center + orbit;
		let dash_offset = -phase * 48.0;

		let mut svg = SvgWriter::new(WIDTH, HEIGHT);
		svg.rect(Bounds2 {
			mins: Point2(0.0, 0.0),
			maxs: Point2(WIDTH, HEIGHT),
		})
		.fill("#07131f");

		svg.rect(Bounds2 {
			mins: Point2(28.0, 28.0),
			maxs: Point2(WIDTH - 28.0, HEIGHT - 28.0),
		})
		.fill("#0d2133")
		.stroke("#18364d")
		.stroke_width(2.0);

		{
			let g = &mut svg;

			g.circle(Circle {
				center,
				radius: 115.0,
			})
			.fill("none")
			.stroke("#29506d")
			.stroke_width(2.0)
			.stroke_dasharray(&[12.0, 10.0])
			.stroke_dashoffset(dash_offset);

			g.circle_arc(Circle {
				center,
				radius: 80.0,
			}, Angle::ZERO, angle)
			.stroke("#f3c969")
			.stroke_width(4.0)
			.stroke_linecap("round");

			g.arrow(center, mover, 18.0)
			.stroke("#7be0ff")
			.stroke_width(4.0)
			.stroke_linecap("round");

			g.circle(Circle {
				center,
				radius: 10.0,
			})
			.fill("#f8fafc");

			g.line(Line2(center, mover))
			.stroke("#9fe870")
			.stroke_width(2.5)
			.stroke_dasharray(&[8.0, 8.0])
			.stroke_dashoffset(dash_offset * 0.5);
		}

		svg.text(Point2(48.0, 62.0), "timeline :: dash-offset proof of concept")
		.fill("#f8fafc")
		.font_size(28.0)
		.font_family("ui-monospace, SFMono-Regular, Consolas, monospace");

		svg.text(
			Point2(48.0, 98.0),
			&format!(
				"time {:.2}s   phase {:.3}   angle {:.1}deg   dash {:.1}",
				time,
				phase,
				phase * 360.0,
				dash_offset,
			),
		)
		.fill("#9db7cb")
		.font_size(18.0)
		.font_family("ui-monospace, SFMono-Regular, Consolas, monospace");

		svg.text(Point2(48.0, HEIGHT - 42.0), "The orbit ring and guide line animate by shifting stroke-dashoffset over time.")
		.fill("#9db7cb")
		.font_size(16.0)
		.font_family("ui-monospace, SFMono-Regular, Consolas, monospace");

		svg.close()
	}
}
