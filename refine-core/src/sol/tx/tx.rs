use std::ops::{Deref, DerefMut};

use crate::sol::{Savepoint, TxTarget};

/// Transaction on a solar system.
///
/// It is started on one of main API types (sol, fleet, fit, item) and derefs to that type. Commit
/// to keep changes, roll back or drop to revert them.
///
/// Transactions nest: one started within another is committed into it, and it is the outer one
/// which finally keeps or reverts those changes.
///
/// A guard dropped while panicking neither rolls back nor commits, since rolling back half-done
/// changes could panic again; the solar system has to be discarded then.
///
/// A fleet, fit or item must not be replaced through the guard with one of another solar system
/// (e.g. with [`std::mem::swap`]): the transaction would end on that solar system.
#[expect(private_bounds)]
pub struct Tx<'a, T>
where
    T: TxTarget + ?Sized,
{
    target: &'a mut T,
    // Taken on commit and rollback
    savepoint: Option<Savepoint>,
}

#[expect(private_bounds)]
impl<'a, T> Tx<'a, T>
where
    T: TxTarget + ?Sized,
{
    pub(crate) fn new(target: &'a mut T) -> Self {
        let savepoint = target.get_sol_core_mut().internal_tx_savepoint();
        Self {
            target,
            savepoint: Some(savepoint),
        }
    }
    pub fn commit(mut self) {
        let savepoint = self.savepoint.take().unwrap();
        self.target.get_sol_core_mut().internal_tx_commit(savepoint);
    }
    pub fn rollback(mut self) {
        let savepoint = self.savepoint.take().unwrap();
        self.target.get_sol_core_mut().internal_tx_rollback(savepoint);
    }
}
impl<T> Deref for Tx<'_, T>
where
    T: TxTarget + ?Sized,
{
    type Target = T;

    fn deref(&self) -> &T {
        self.target
    }
}
impl<T> DerefMut for Tx<'_, T>
where
    T: TxTarget + ?Sized,
{
    fn deref_mut(&mut self) -> &mut T {
        self.target
    }
}
impl<T> Drop for Tx<'_, T>
where
    T: TxTarget + ?Sized,
{
    fn drop(&mut self) {
        if let Some(savepoint) = self.savepoint.take()
            && !std::thread::panicking()
        {
            self.target.get_sol_core_mut().internal_tx_rollback(savepoint);
        }
    }
}
