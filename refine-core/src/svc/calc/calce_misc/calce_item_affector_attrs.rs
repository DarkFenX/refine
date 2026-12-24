use crate::{
    Value,
    rd::RAttrId,
    svc::{
        SvcCtx,
        calc::{Calc, modifier::RawModBody},
    },
    ud::UItemId,
};

/// Attribute which is used by modifiers of item's effects.
#[derive(Clone)]
pub(crate) struct CalcAffectorAttr {
    pub(crate) attr_rid: RAttrId,
    /// Value which makes the modifiers do nothing, if there is any.
    pub(crate) neutral: Option<Value>,
    /// Whether all the modifiers just add the value to something.
    pub(crate) is_added: bool,
    mods: Vec<RawModBody>,
}
impl CalcAffectorAttr {
    /// Checks if modifiers do something when the attribute has a value.
    pub(crate) fn is_active(&self, value: f64) -> bool {
        self.neutral.is_none_or(|neutral| neutral.into_f64() != value)
    }
}
impl PartialEq for CalcAffectorAttr {
    fn eq(&self, other: &Self) -> bool {
        // Attributes are the same if modifiers do the same with them. It does not matter which
        // effects the modifiers belong to, and in which order they go
        self.attr_rid == other.attr_rid
            && self.mods.len() == other.mods.len()
            && self.mods.iter().all(|body| other.mods.contains(body))
    }
}

impl Calc {
    /// Get attributes which are used by modifiers of item's running effects.
    pub(in crate::svc) fn get_item_affector_attrs(&self, ctx: &SvcCtx, item_uid: UItemId) -> Vec<CalcAffectorAttr> {
        let item = ctx.u_data.items.get(item_uid);
        let Some(reffs) = item.get_reffs() else {
            return Vec::new();
        };
        let mut attrs: Vec<CalcAffectorAttr> = Vec::new();
        let mut reuse_rmods = Vec::new();
        for effect_rid in reffs.iter() {
            let effect = ctx.u_data.get_rd().get_effect_by_rid(effect_rid);
            reuse_rmods.clear();
            reuse_rmods.extend(ctx.rmt().iter_normal_effect(effect, item_uid).map(|(_, rmod)| rmod));
            if effect.needs_rmod_gen {
                self.generate_mods_for_effect(&mut reuse_rmods, ctx.u_data, item_uid, item, effect);
            }
            for rmod in reuse_rmods.iter() {
                let Some(attr_rid) = rmod.get_affector_attr_rid() else {
                    continue;
                };
                let neutral = rmod.body.op.get_neutral_value();
                let is_added = rmod.body.op.is_additive();
                match attrs.iter_mut().find(|attr| attr.attr_rid == attr_rid) {
                    // The same modifications are applied once
                    Some(attr) if attr.mods.contains(&rmod.body) => (),
                    Some(attr) => {
                        attr.mods.push(rmod.body);
                        attr.is_added &= is_added;
                        if attr.neutral != neutral {
                            attr.neutral = None;
                        }
                    }
                    None => attrs.push(CalcAffectorAttr {
                        attr_rid,
                        neutral,
                        is_added,
                        mods: vec![rmod.body],
                    }),
                }
            }
        }
        attrs
    }
}
