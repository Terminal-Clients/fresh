use raqote::Path;
use raqote::PathBuilder;
use skrifa::outline::OutlinePen;

pub(crate) mod plan_cache;
pub(crate) mod text_atlas;

pub(crate) struct Outline {
    path: PathBuilder,
}

impl Default for Outline {
    fn default() -> Self {
        Self {
            path: PathBuilder::new(),
        }
    }
}

impl Outline {
    pub(crate) fn finish(self) -> Path {
        self.path.finish()
    }
}

impl OutlinePen for Outline {
    fn move_to(
        &mut self,
        x: f32,
        y: f32,
    ) {
        self.path.move_to(x, y);
    }

    fn line_to(
        &mut self,
        x: f32,
        y: f32,
    ) {
        self.path.line_to(x, y);
    }

    fn quad_to(
        &mut self,
        x1: f32,
        y1: f32,
        x: f32,
        y: f32,
    ) {
        self.path.quad_to(x1, y1, x, y)
    }

    fn curve_to(
        &mut self,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        x: f32,
        y: f32,
    ) {
        self.path.cubic_to(x1, y1, x2, y2, x, y);
    }

    fn close(&mut self) {
        self.path.close();
    }
}
