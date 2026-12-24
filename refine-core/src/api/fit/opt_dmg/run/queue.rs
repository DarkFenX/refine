use std::{
    collections::BinaryHeap,
    sync::{
        Arc, Condvar, Mutex,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
};

use super::{
    set::SetSearch,
    task::{SearchTask, Task, TaskPriority},
};
use crate::{
    PValue,
    api::fit::opt_dmg::{
        error::OptDmgError, plan::OptDmgPlan, result::OptDmgResult, search::SearchCandidates, support::MAX_SETS,
    },
};

// Sets which can differ only in the last bits of the stat are not skipped, since they can be
// cheaper
const MIN_DPS_MULT: PValue = PValue::from_finite_f64_clamped(1.0 - 1e-12);

/// Search for the best combination of a plan, which can run on several clones of a solar system.
pub struct OptDmgSearch<'p> {
    pub(super) plan: &'p OptDmgPlan,
    best: Mutex<Option<OptDmgResult>>,
    // Copy of the best stat, to check it without locking
    best_dps: AtomicU64,
    set_count: AtomicUsize,
    // Modules which are left for the search after those it does not support are gone
    suitable_candidates: Mutex<Vec<Arc<SearchCandidates>>>,
    has_too_many: AtomicBool,
    queue: Mutex<Queue>,
    queue_changed: Condvar,
    waiting_count: AtomicUsize,
}
struct Queue {
    tasks: BinaryHeap<QueuedTask>,
    added_count: usize,
    active_count: usize,
}
impl Queue {
    fn add(&mut self, task: Task) {
        self.added_count += 1;
        self.tasks.push(QueuedTask {
            priority: task.get_priority(),
            position: self.added_count,
            task,
        });
    }
}

// Tasks with the same priority are taken in the order they were added
struct QueuedTask {
    priority: TaskPriority,
    position: usize,
    task: Task,
}
impl Ord for QueuedTask {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (self.priority.cmp(&other.priority)).then(other.position.cmp(&self.position))
    }
}
impl PartialOrd for QueuedTask {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Eq for QueuedTask {}
impl PartialEq for QueuedTask {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl<'p> OptDmgSearch<'p> {
    pub(in crate::api::fit::opt_dmg) fn new(plan: &'p OptDmgPlan) -> Self {
        let mut queue = Queue {
            tasks: BinaryHeap::new(),
            added_count: 0,
            active_count: 0,
        };
        for set in plan.sets.iter() {
            queue.add(Task::Set(set.clone()));
        }
        Self {
            plan,
            best: Mutex::new(None),
            best_dps: AtomicU64::new(0),
            set_count: AtomicUsize::new(plan.sets.len()),
            suitable_candidates: Mutex::new(Vec::new()),
            has_too_many: AtomicBool::new(false),
            queue: Mutex::new(queue),
            queue_changed: Condvar::new(),
            waiting_count: AtomicUsize::new(0),
        }
    }
    /// Get the best combination, once everyone who took part in the search is done.
    pub fn into_result(self) -> Result<OptDmgResult, OptDmgError> {
        match self.has_too_many.into_inner() {
            true => Err(OptDmgError::TooManyCombinations),
            // Nothing can be fitted, not even empty slots
            false => self.best.into_inner().unwrap().ok_or(OptDmgError::FitFailsValidation),
        }
    }
    // Results
    /// Sets with lower stat are not better than the best one.
    pub(in crate::api::fit::opt_dmg) fn get_min_dps(&self) -> PValue {
        PValue::from_f64_unchecked(f64::from_bits(self.best_dps.load(Ordering::Relaxed))) * MIN_DPS_MULT
    }
    pub(in crate::api::fit::opt_dmg) fn add_result(&self, result: OptDmgResult) {
        if result.price > self.plan.budget {
            return;
        }
        // Bits of non-negative numbers go in the same order as the numbers
        self.best_dps
            .fetch_max(result.dps.into_f64().to_bits(), Ordering::Relaxed);
        let mut best = self.best.lock().unwrap();
        if best.as_ref().is_none_or(|best| result.is_better_than(best)) {
            *best = Some(result);
        }
    }
    // Flow
    /// Checks if someone has nothing to do.
    pub(in crate::api::fit::opt_dmg) fn needs_tasks(&self) -> bool {
        self.waiting_count.load(Ordering::Relaxed) > 0
    }
    /// Count one more set. Returns false if there are too many of them.
    pub(super) fn count_set(&self) -> bool {
        self.set_count.fetch_add(1, Ordering::Relaxed) < MAX_SETS
    }
    pub(super) fn get_suitable_candidates(&self) -> Vec<Arc<SearchCandidates>> {
        self.suitable_candidates.lock().unwrap().clone()
    }
    pub(super) fn add_suitable_candidates(&self, candidates: Arc<SearchCandidates>) {
        self.suitable_candidates.lock().unwrap().push(candidates);
    }
    /// Stops everyone, since there is too much to try.
    pub(super) fn give_up(&self) {
        let _queue = self.queue.lock().unwrap();
        self.has_too_many.store(true, Ordering::Relaxed);
        self.queue_changed.notify_all();
    }
    pub(in crate::api::fit::opt_dmg) fn is_stopped(&self) -> bool {
        self.has_too_many.load(Ordering::Relaxed)
    }
    pub(super) fn add_tasks(&self, tasks: impl IntoIterator<Item = Task>) {
        let mut queue = self.queue.lock().unwrap();
        for task in tasks {
            queue.add(task);
        }
        self.queue_changed.notify_all();
    }
    pub(in crate::api::fit::opt_dmg) fn add_search_tasks(
        &self,
        search: &Arc<SetSearch>,
        tasks: impl ExactSizeIterator<Item = SearchTask>,
    ) {
        search.add_task_count(tasks.len());
        self.add_tasks(tasks.map(|task| Task::Search(search.clone(), task)));
    }
    /// Takes a task, waiting for it if needed. Returns nothing when there will be no more tasks.
    pub(super) fn take_task(&self) -> Option<(Task, ActiveTask<'_, 'p>)> {
        let mut queue = self.queue.lock().unwrap();
        loop {
            if self.is_stopped() {
                return None;
            }
            if let Some(queued) = queue.tasks.pop() {
                queue.active_count += 1;
                return Some((queued.task, ActiveTask { search: self }));
            }
            // Only tasks add other tasks
            if queue.active_count == 0 {
                return None;
            }
            self.waiting_count.fetch_add(1, Ordering::Relaxed);
            queue = self.queue_changed.wait(queue).unwrap();
            self.waiting_count.fetch_sub(1, Ordering::Relaxed);
        }
    }
}

/// While it exists, more tasks can be added.
pub(super) struct ActiveTask<'s, 'p> {
    search: &'s OptDmgSearch<'p>,
}
impl Drop for ActiveTask<'_, '_> {
    fn drop(&mut self) {
        let mut queue = self.search.queue.lock().unwrap();
        queue.active_count -= 1;
        if queue.active_count == 0 {
            self.search.queue_changed.notify_all();
        }
    }
}
