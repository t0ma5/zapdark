//! ZapDark's flat shapes: no rounded corners and no shadows, anywhere.
//!
//! The interface asks for corner radii and shadows in more than a hundred
//! places, and upstream keeps adding more. Instead of changing each one, this
//! plugin goes over the shapes of a finished pass: every rectangle gets
//! square corners (pictures are rectangles with a texture, so avatars become
//! square too), circles become squares as large, and blurred rectangles,
//! which is what shadows are, are not drawn. Lines, text and meshes stay as
//! they are.

use egui::epaint::RectShape;
use egui::{Context, CornerRadius, FullOutput, Rect, Shape, StrokeKind, Vec2};

struct Square;

impl egui::plugin::Plugin for Square {
    fn debug_name(&self) -> &'static str {
        "zapdark-square"
    }

    fn output_hook(&mut self, _ctx: &Context, output: &mut FullOutput) {
        for clipped in &mut output.shapes {
            square(&mut clipped.shape);
        }
    }
}

/// Adds the plugin to `ctx`. Calling it again changes nothing.
pub fn install(ctx: &Context) {
    ctx.add_plugin(Square);
}

fn square(shape: &mut Shape) {
    match shape {
        Shape::Rect(rect) if rect.blur_width > 0.0 => *shape = Shape::Noop,
        Shape::Rect(rect) => rect.corner_radius = CornerRadius::ZERO,
        Shape::Circle(circle) => {
            *shape = Shape::Rect(RectShape::new(
                Rect::from_center_size(circle.center, Vec2::splat(circle.radius * 2.0)),
                CornerRadius::ZERO,
                circle.fill,
                circle.stroke,
                StrokeKind::Middle,
            ));
        }
        Shape::Vec(shapes) => shapes.iter_mut().for_each(square),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Color32, pos2, vec2};

    fn rect() -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(20.0, 20.0))
    }

    #[test]
    fn rounded_rectangles_become_square_also_inside_groups() {
        let round = Shape::rect_filled(rect(), 8.0, Color32::WHITE);
        let mut shape = Shape::Vec(vec![round.clone(), Shape::Vec(vec![round])]);
        square(&mut shape);
        let Shape::Vec(shapes) = shape else {
            panic!("the group stays a group");
        };
        let Shape::Vec(inner) = &shapes[1] else {
            panic!("the inner group stays a group");
        };
        for shape in [&shapes[0], &inner[0]] {
            let Shape::Rect(rect) = shape else {
                panic!("a rectangle stays a rectangle");
            };
            assert_eq!(rect.corner_radius, CornerRadius::ZERO);
        }
    }

    #[test]
    fn circles_become_squares_of_the_same_size() {
        let mut shape = Shape::circle_filled(pos2(10.0, 10.0), 10.0, Color32::WHITE);
        square(&mut shape);
        let Shape::Rect(square) = shape else {
            panic!("a circle becomes a rectangle");
        };
        assert_eq!((square.rect, square.fill), (rect(), Color32::WHITE));
    }

    #[test]
    fn shadows_are_not_drawn() {
        let shadow = egui::epaint::Shadow {
            offset: [0, 6],
            blur: 20,
            spread: 0,
            color: Color32::BLACK,
        };
        let mut shape = Shape::Rect(shadow.as_shape(rect(), 8.0));
        square(&mut shape);
        assert!(matches!(shape, Shape::Noop));
    }

    #[test]
    fn a_whole_pass_comes_out_square() {
        let ctx = Context::default();
        install(&ctx);
        install(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.painter().rect_filled(rect(), 8.0, Color32::RED);
        });
        output.textures_delta.clear();
        let drawn = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                Shape::Rect(rect) if rect.fill == Color32::RED => Some(rect.corner_radius),
                _ => None,
            });
        assert_eq!(drawn, Some(CornerRadius::ZERO));
    }
}
