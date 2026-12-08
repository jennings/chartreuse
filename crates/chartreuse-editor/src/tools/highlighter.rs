//! The highlighter: draw a wide, translucent freehand stroke by dragging
//! (see [`FreehandTool`] and [`highlighter`](crate::model::highlighter)).
//! Shift straightens the stroke into a line at a multiple of 45°.

use super::{FreehandShape, FreehandTool, ToolKind};
use crate::model::{Point, Polyline, Shape};

/// The highlighter tool: press, drag, and release to highlight along a path;
/// Shift makes it a straight line at 45°.
pub type HighlighterTool = FreehandTool<Highlighter>;

/// The highlighter tool's geometry (see [`FreehandShape`]).
#[derive(Debug)]
pub struct Highlighter;

impl FreehandShape for Highlighter {
    const KIND: ToolKind = ToolKind::Highlighter;
    const STRAIGHTENS: bool = true;

    fn shape(points: Vec<Point>) -> Shape {
        Shape::Highlighter(Polyline { points })
    }
}

#[cfg(test)]
mod tests {
    use super::super::drag::testing::{document, send};
    use super::super::{Pointer, Preview, Tool};
    use super::*;

    fn previewed(tool: &HighlighterTool) -> Vec<Point> {
        let Preview::New(Shape::Highlighter(line)) = tool.preview() else {
            panic!("expected a highlighter preview");
        };
        line.points
    }

    #[test]
    fn shift_straightens_the_stroke_until_it_is_let_go() {
        let mut document = document();
        let mut tool = HighlighterTool::default();
        let start = Point::new(10.0, 10.0);
        let press = Pointer::Press {
            at: start,
            clicks: 1,
        };
        send(&mut tool, &mut document, false, press);
        let path = [(20.0, 14.0), (30.0, 8.0), (40.0, 13.0)];
        for (x, y) in path {
            let at = Point::new(x, y);
            send(&mut tool, &mut document, true, Pointer::Move { at });
        }
        // Nearly horizontal: straight along the axis, to the pointer's x.
        let straight = vec![start, Point::new(40.0, 10.0)];
        assert_eq!(previewed(&tool), straight);

        // Letting go of Shift (with no move) shows the path dragged so far.
        let at = Point::new(40.0, 13.0);
        send(&mut tool, &mut document, false, Pointer::Move { at });
        let dragged: Vec<Point> = std::iter::once(start)
            .chain(path.map(|(x, y)| Point::new(x, y)))
            .collect();
        assert_eq!(previewed(&tool), dragged);

        // Holding it again straightens it again, and releasing keeps that.
        send(&mut tool, &mut document, true, Pointer::Move { at });
        assert_eq!(previewed(&tool), straight);
        send(&mut tool, &mut document, true, Pointer::Release { at });
        let [added] = document.annotations() else {
            panic!("expected one annotation");
        };
        assert_eq!(
            added.shape,
            Shape::Highlighter(Polyline { points: straight })
        );
    }

    #[test]
    fn releasing_shift_before_the_button_keeps_the_dragged_path() {
        let mut document = document();
        let mut tool = HighlighterTool::default();
        let press = Pointer::Press {
            at: Point::new(10.0, 10.0),
            clicks: 1,
        };
        send(&mut tool, &mut document, true, press);
        for (x, y) in [(30.0, 10.0), (50.0, 10.0), (50.0, 30.0)] {
            let at = Point::new(x, y);
            send(&mut tool, &mut document, true, Pointer::Move { at });
        }
        let at = Point::new(50.0, 50.0);
        send(&mut tool, &mut document, false, Pointer::Release { at });
        let [added] = document.annotations() else {
            panic!("expected one annotation");
        };
        let Shape::Highlighter(line) = &added.shape else {
            panic!("not a highlighter stroke: {:?}", added.shape);
        };
        // The freehand path, around the corner, not a 45° line.
        assert!(line.points.len() > 2, "{line:?}");
        assert_eq!(line.points.last(), Some(&at));
    }
}
