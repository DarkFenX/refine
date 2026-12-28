use std::{
    collections::{BinaryHeap, binary_heap::PeekMut},
    mem::ManuallyDrop,
};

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

////////////////////////////////////////////////////////////////////////////////////////////////////
// Sorted vector
////////////////////////////////////////////////////////////////////////////////////////////////////
// Should be sorted, the next event is the last one
impl CapSimEventQueue for Vec<CapSimEvent> {
    fn get_next(&self) -> Option<&CapSimEvent> {
        self.last()
    }
    fn add(&mut self, event: CapSimEvent) {
        self.push(event);
        reposition_last(self);
    }
    fn update_next(&mut self, func: impl FnOnce(&mut CapSimEventData) -> Option<PValue>) -> Option<CapSimEvent> {
        let event = self.last_mut()?;
        match func(&mut event.data) {
            Some(time) => {
                event.set_time(time);
                reposition_last(self);
                None
            }
            None => self.pop(),
        }
    }
}

fn reposition_last(events: &mut [CapSimEvent]) {
    // Search and move in one loop, so that CPU does not have to wait for the search to end
    let Some(mut idx) = events.len().checked_sub(1) else {
        return;
    };
    let ptr = events.as_mut_ptr();
    // SAFETY: indices are within the slice, comparison cannot panic, and the event which was read
    // is written back once without being dropped here
    unsafe {
        let event = ManuallyDrop::new(ptr.add(idx).read());
        while idx > 0 && *ptr.add(idx - 1) > *event {
            ptr.add(idx).copy_from_nonoverlapping(ptr.add(idx - 1), 1);
            idx -= 1;
        }
        ptr.add(idx).copy_from_nonoverlapping(&*event, 1);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Binary heap
////////////////////////////////////////////////////////////////////////////////////////////////////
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
