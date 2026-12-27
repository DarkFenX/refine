use std::collections::{BinaryHeap, binary_heap::PeekMut};

use super::event::{CapSimEvent, CapSimEventData};
use crate::PValue;

/// The fastest queue for given count of events. Results of the sim do not depend on it.
pub(super) enum CapSimEventQueueKind {
    Vec(Vec<CapSimEvent>),
    Heap(BinaryHeap<CapSimEvent>),
}
impl CapSimEventQueueKind {
    pub(super) fn make(mut events: Vec<CapSimEvent>) -> Self {
        // Sorted vector is faster up to 20-30 events
        match get_avg_count(&events) <= PValue::from_f64_clamped(24.0) {
            true => {
                events.sort_unstable();
                Self::Vec(events)
            }
            false => Self::Heap(BinaryHeap::from(events)),
        }
    }
}

// Average count of events during the sim, it can be higher than the initial one
fn get_avg_count(events: &[CapSimEvent]) -> PValue {
    events
        .iter()
        .map(|event| match &event.data {
            CapSimEventData::CycleCheck(event_data) => PValue::ONE + event_data.source.get_avg_delayed_count(),
            _ => PValue::ONE,
        })
        .sum()
}

/// Events which wait for their time.
pub(super) trait CapSimEventQueue {
    fn get_next(&self) -> Option<&CapSimEvent>;
    fn add(&mut self, event: CapSimEvent);
    /// Runs the function on data of the next event.
    ///
    /// The event is moved to time returned by the function. If there is no time, the event is
    /// removed from the queue and returned.
    fn update_next(&mut self, func: impl FnOnce(&mut CapSimEventData) -> Option<PValue>) -> Option<CapSimEvent>;
}

// Should be sorted, the next event is the last one
impl CapSimEventQueue for Vec<CapSimEvent> {
    fn get_next(&self) -> Option<&CapSimEvent> {
        self.last()
    }
    fn add(&mut self, event: CapSimEvent) {
        let idx = self.partition_point(|other| *other <= event);
        self.insert(idx, event);
    }
    fn update_next(&mut self, func: impl FnOnce(&mut CapSimEventData) -> Option<PValue>) -> Option<CapSimEvent> {
        match func(&mut self.last_mut()?.data) {
            Some(time) => {
                let event = self.pop()?.with_time(time);
                self.add(event);
                None
            }
            None => self.pop(),
        }
    }
}

impl CapSimEventQueue for BinaryHeap<CapSimEvent> {
    fn get_next(&self) -> Option<&CapSimEvent> {
        self.peek()
    }
    fn add(&mut self, event: CapSimEvent) {
        self.push(event);
    }
    fn update_next(&mut self, func: impl FnOnce(&mut CapSimEventData) -> Option<PValue>) -> Option<CapSimEvent> {
        let mut event = self.peek_mut()?;
        match func(&mut event.data) {
            Some(time) => {
                event.set_time(time);
                None
            }
            None => Some(PeekMut::pop(event)),
        }
    }
}
