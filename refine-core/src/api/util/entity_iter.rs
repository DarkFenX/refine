//! Iterator over entities (fleets, fits, items) uses `lender` crate, which requires lends to check
//! covariance. In other lending iterators, it is checked via a macro it provides. Here, the macro
//! can't check it, since lends here go through an associated type of a generic parameter, so each
//! entity proves it for its own handle, and the lender forwards to that proof.
//!
//! See <https://github.com/WanderLanz/Lender/issues/37> for more info.

use lender::{__check_lender_covariance, CovariantProof, ExactSizeLender, Lender, Lending};

use crate::{
    Autocharge, Booster, Drone, Fighter, Fit, Fleet, FwEffect, Implant, Item, Module, ProjEffect, Rig, Service, Skill,
    Subsystem, SwEffect,
    sol::SolCore,
    stats::{FitStats, FleetStats, ItemStats},
    ud::{UFitId, UFleetId, UItemId, USkillKey, UUnifiedItemKey},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
#[expect(private_bounds)]
pub struct EntityIter<'iter, T>
where
    T: FromKey,
{
    sol: &'iter mut SolCore,
    keys: Vec<T::Key>,
    index: usize,
    phantom: std::marker::PhantomData<T>,
}
impl<'iter, 'lend, T> Lending<'lend> for EntityIter<'iter, T>
where
    T: FromKey,
{
    type Lend = <T as EntityFamily>::Handle<'lend>;
}
impl<'iter, T> Lender for EntityIter<'iter, T>
where
    T: FromKey,
{
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<<Self as Lending<'long>>::Lend>,
    ) -> CovariantProof<<Self as Lending<'short>>::Lend> {
        T::__check_covariance(proof)
    }

    fn next(&mut self) -> Option<<T as EntityFamily>::Handle<'_>> {
        let key = *self.keys.get(self.index)?;
        self.index += 1;
        Some(T::from_key(self.sol, key))
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.keys.len() - self.index;
        (remaining, Some(remaining))
    }
}
impl<'iter, T> ExactSizeLender for EntityIter<'iter, T> where T: FromKey {}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
#[expect(private_bounds)]
impl<'iter, T> EntityIter<'iter, T>
where
    T: FromKey,
{
    pub(in crate::api) fn new(sol: &'iter mut SolCore, keys: Vec<T::Key>) -> Self {
        __check_lender_covariance::<Self>();
        Self {
            sol,
            keys,
            index: 0,
            phantom: std::marker::PhantomData,
        }
    }
}

#[doc(hidden)]
pub trait EntityFamily {
    type Handle<'a>;

    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>>;
}
pub(crate) trait FromKey: EntityFamily {
    type Key: Copy;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> <Self as EntityFamily>::Handle<'_>;
}

// Implementations for non-item entities
impl EntityFamily for Fleet<'_> {
    type Handle<'sol> = Fleet<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Fleet<'_> {
    type Key = UFleetId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Fleet::new(sol, key)
    }
}
impl EntityFamily for Fit<'_> {
    type Handle<'sol> = Fit<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Fit<'_> {
    type Key = UFitId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Fit::new(sol, key)
    }
}
// Implementations for items
impl EntityFamily for Item<'_> {
    type Handle<'sol> = Item<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Item<'_> {
    type Key = UUnifiedItemKey;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Item::new(sol, key)
    }
}
impl EntityFamily for Autocharge<'_> {
    type Handle<'sol> = Autocharge<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Autocharge<'_> {
    type Key = UItemId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Autocharge::new(sol, key)
    }
}
impl EntityFamily for Booster<'_> {
    type Handle<'sol> = Booster<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Booster<'_> {
    type Key = UItemId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Booster::new(sol, key)
    }
}
impl EntityFamily for Drone<'_> {
    type Handle<'sol> = Drone<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Drone<'_> {
    type Key = UItemId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Drone::new(sol, key)
    }
}
impl EntityFamily for Fighter<'_> {
    type Handle<'sol> = Fighter<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Fighter<'_> {
    type Key = UItemId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Fighter::new(sol, key)
    }
}
impl EntityFamily for FwEffect<'_> {
    type Handle<'sol> = FwEffect<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for FwEffect<'_> {
    type Key = UItemId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        FwEffect::new(sol, key)
    }
}
impl EntityFamily for Implant<'_> {
    type Handle<'sol> = Implant<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Implant<'_> {
    type Key = UItemId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Implant::new(sol, key)
    }
}
impl EntityFamily for Module<'_> {
    type Handle<'sol> = Module<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Module<'_> {
    type Key = UItemId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Module::new(sol, key)
    }
}
impl EntityFamily for ProjEffect<'_> {
    type Handle<'sol> = ProjEffect<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for ProjEffect<'_> {
    type Key = UItemId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        ProjEffect::new(sol, key)
    }
}
impl EntityFamily for Rig<'_> {
    type Handle<'sol> = Rig<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Rig<'_> {
    type Key = UItemId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Rig::new(sol, key)
    }
}
impl EntityFamily for Service<'_> {
    type Handle<'sol> = Service<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Service<'_> {
    type Key = UItemId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Service::new(sol, key)
    }
}
impl EntityFamily for Skill<'_> {
    type Handle<'sol> = Skill<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Skill<'_> {
    type Key = USkillKey;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Skill::new(sol, key)
    }
}
impl EntityFamily for Subsystem<'_> {
    type Handle<'sol> = Subsystem<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for Subsystem<'_> {
    type Key = UItemId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        Subsystem::new(sol, key)
    }
}
impl EntityFamily for SwEffect<'_> {
    type Handle<'sol> = SwEffect<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for SwEffect<'_> {
    type Key = UItemId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        SwEffect::new(sol, key)
    }
}
// Implementations for stats
impl EntityFamily for FleetStats<'_> {
    type Handle<'sol> = FleetStats<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for FleetStats<'_> {
    type Key = UFleetId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        FleetStats::new(sol, key)
    }
}
impl EntityFamily for FitStats<'_> {
    type Handle<'sol> = FitStats<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for FitStats<'_> {
    type Key = UFitId;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        FitStats::new(sol, key)
    }
}
impl EntityFamily for ItemStats<'_> {
    type Handle<'sol> = ItemStats<'sol>;
    #[inline(always)]
    fn __check_covariance<'long: 'short, 'short>(
        proof: CovariantProof<Self::Handle<'long>>,
    ) -> CovariantProof<Self::Handle<'short>> {
        proof
    }
}
impl FromKey for ItemStats<'_> {
    type Key = UUnifiedItemKey;
    fn from_key(sol: &mut SolCore, key: Self::Key) -> Self::Handle<'_> {
        ItemStats::new(sol, key)
    }
}
