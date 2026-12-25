use std::num::NonZeroUsize;

use evictor::Lru;
use harfrust::Buffer;
use harfrust::Direction;
use harfrust::Script;
use harfrust::ShapePlan;

use crate::Font;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    face_id: u64,
    direction: Direction,
    script: Option<Script>,
}

pub(crate) struct PlanCache {
    lru: Lru<Key, ShapePlan>,
}

impl PlanCache {
    pub(crate) fn new(capacity: usize) -> Self {
        Self {
            lru: Lru::new(NonZeroUsize::new(capacity).expect("Capacity must be non-zero")),
        }
    }

    pub(crate) fn get(
        &mut self,
        font: &Font,
        buffer: &mut Buffer,
    ) -> &ShapePlan {
        buffer.guess_segment_properties();
        let key = Key {
            face_id: font.id(),
            direction: buffer.direction(),
            script: buffer.script(),
        };

        let (plan, _) = self.lru.get_or_insert_with(key, |_| {
            ShapePlan::new(
                font.font(),
                buffer.direction(),
                buffer.script(),
                buffer.language(),
                &[],
            )
        });

        plan
    }
}
