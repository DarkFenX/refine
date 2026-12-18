use itertools::Either;

use crate::{
    AttrId, EffectId, EffectMode, ItemAttrValues, ItemEffectInfo, ItemId, ItemTypeId, Modification,
    api::ItemSealed,
    err::{
        ItemAllModifiersIterError, ItemAttrGetError, ItemAttrModifiersIterError, ItemAttrsIterError,
        ItemEffectsIterError, basic::AttrFoundError,
    },
    sol::{SolCore, Tx, TxTarget},
    stats::ItemStats,
    ud::UUnifiedItemKey,
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Public
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Methods shared by every item kind.
#[expect(private_bounds)]
pub trait ItemCommon: ItemSealed {
    fn get_item_id(&self) -> ItemId {
        self.get_sol().u_data.get_item_id_by_ukey(self.get_ukey())
    }
    fn get_type_id(&self) -> ItemTypeId {
        let type_aid = match self.get_ukey() {
            UUnifiedItemKey::Item(item_uid) => self.get_sol().u_data.items.get(item_uid).get_rendered_type_aid(),
            UUnifiedItemKey::Skill(skill_key) => skill_key.type_aid,
        };
        ItemTypeId::from_aid(type_aid)
    }
    fn iter_effects(&self) -> Result<impl ExactSizeIterator<Item = (EffectId, ItemEffectInfo)>, ItemEffectsIterError> {
        let sol = self.get_sol();
        match self.get_ukey() {
            UUnifiedItemKey::Item(item_uid) => Ok(Either::Left(sol.internal_get_item_effects(item_uid)?)),
            UUnifiedItemKey::Skill(skill_key) => {
                Ok(Either::Right(sol.internal_get_skill_effects(skill_key)?.into_iter()))
            }
        }
    }
    fn iter_effect_mode_overrides(&self) -> impl ExactSizeIterator<Item = (EffectId, EffectMode)> {
        let sol = self.get_sol();
        match self.get_ukey() {
            UUnifiedItemKey::Item(item_uid) => Either::Left(sol.internal_get_item_effect_mode_overrides(item_uid)),
            UUnifiedItemKey::Skill(skill_key) => {
                Either::Right(sol.internal_get_skill_effect_mode_overrides(skill_key).into_iter())
            }
        }
    }
    fn get_attr(&mut self, attr_id: &AttrId) -> Result<ItemAttrValues, ItemAttrGetError> {
        let item_ukey = self.get_ukey();
        let sol = self.get_sol_mut();
        let attr_aid = attr_id.into_aid();
        let Some(attr_rid) = sol.u_data.r_data.get_attr_rid_by_aid(&attr_aid) else {
            return Err(AttrFoundError { attr_id: *attr_id }.into());
        };
        match item_ukey {
            UUnifiedItemKey::Item(item_uid) => Ok(sol.internal_get_item_attr(item_uid, attr_rid)?),
            UUnifiedItemKey::Skill(skill_key) => Ok(sol.internal_get_skill_attr(skill_key, attr_rid)?),
        }
    }
    fn iter_attrs(&mut self) -> Result<impl ExactSizeIterator<Item = (AttrId, ItemAttrValues)>, ItemAttrsIterError> {
        let item_ukey = self.get_ukey();
        let sol = self.get_sol_mut();
        match item_ukey {
            UUnifiedItemKey::Item(item_uid) => Ok(Either::Left(sol.internal_get_item_attrs(item_uid)?)),
            UUnifiedItemKey::Skill(skill_key) => {
                Ok(Either::Right(sol.internal_get_skill_attrs(skill_key)?.into_iter()))
            }
        }
    }
    fn iter_attr_modifiers(
        &mut self,
        attr_id: &AttrId,
    ) -> Result<impl ExactSizeIterator<Item = Modification>, ItemAttrModifiersIterError> {
        let item_ukey = self.get_ukey();
        let sol = self.get_sol_mut();
        let attr_aid = attr_id.into_aid();
        let Some(attr_rid) = sol.u_data.r_data.get_attr_rid_by_aid(&attr_aid) else {
            return Err(AttrFoundError { attr_id: *attr_id }.into());
        };
        match item_ukey {
            UUnifiedItemKey::Item(item_uid) => {
                Ok(Either::Left(sol.internal_get_item_attr_modifiers(item_uid, attr_rid)?))
            }
            UUnifiedItemKey::Skill(skill_key) => Ok(Either::Right(
                sol.internal_get_skill_attr_modifiers(skill_key, attr_rid)?.into_iter(),
            )),
        }
    }
    fn iter_all_modifiers(
        &mut self,
    ) -> Result<
        impl ExactSizeIterator<Item = (AttrId, impl ExactSizeIterator<Item = Modification>)>,
        ItemAllModifiersIterError,
    > {
        let item_ukey = self.get_ukey();
        let sol = self.get_sol_mut();
        let all_mods = match item_ukey {
            UUnifiedItemKey::Item(item_uid) => Either::Left(sol.internal_get_item_all_modifiers(item_uid)?),
            UUnifiedItemKey::Skill(skill_key) => {
                Either::Right(sol.internal_get_skill_all_modifiers(skill_key)?.into_iter())
            }
        };
        Ok(all_mods.map(|(attr_id, modifications)| (attr_id, modifications.into_iter())))
    }
    fn set_effect_mode(&mut self, effect_id: &EffectId, effect_mode: EffectMode) {
        let item_ukey = self.get_ukey();
        let sol = self.get_sol_mut();
        match item_ukey {
            UUnifiedItemKey::Item(item_uid) => {
                sol.internal_set_effect_id_mode(item_uid, effect_id.into_aid(), effect_mode)
            }
            UUnifiedItemKey::Skill(skill_key) => {
                sol.internal_set_skill_effect_id_mode(skill_key, effect_id.into_aid(), effect_mode)
            }
        }
    }
    fn set_effect_modes(&mut self, effect_modes: impl IntoIterator<Item = (EffectId, EffectMode)>) {
        let item_ukey = self.get_ukey();
        let sol = self.get_sol_mut();
        let effect_modes = effect_modes
            .into_iter()
            .map(|(effect_id, effect_mode)| (effect_id.into_aid(), effect_mode));
        match item_ukey {
            UUnifiedItemKey::Item(item_uid) => sol.internal_set_effect_id_modes(item_uid, effect_modes),
            UUnifiedItemKey::Skill(skill_key) => sol.internal_set_skill_effect_id_modes(skill_key, effect_modes),
        }
    }
    fn stats(&mut self) -> ItemStats<'_> {
        let item_ukey = self.get_ukey();
        let sol = self.get_sol_mut();
        sol.reuse.cseq_cache.clear();
        ItemStats::new(sol, item_ukey)
    }
    fn begin_tx(&mut self) -> Tx<'_, Self> {
        Tx::new(self)
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Private
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<T> TxTarget for T
where
    T: ItemSealed,
{
    fn get_sol_core_mut(&mut self) -> &mut SolCore {
        self.get_sol_mut()
    }
}
