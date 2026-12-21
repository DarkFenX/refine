use crate::{
    ad::ABuffId,
    rd::{RAttrId, RBuff, REffect, REffectBuffScope, REffectId},
    svc::{
        SvcCtx,
        calc::{Calc, RawItemModTemplate, RawItemModifier, RawModBinding},
    },
    ud::{UData, UItem, UItemId},
};

impl Calc {
    pub(super) fn generate_mods_for_effect(
        &self,
        reuse_rmods: &mut Vec<RawItemModifier>,
        u_data: &UData,
        item_uid: UItemId,
        item: &UItem,
        effect: &REffect,
    ) {
        // With an item nothing is item-dependent, so construction gives a modifier or nothing
        let binding = RawModBinding::new(u_data, item_uid, item);
        // Regular modifiers
        for effect_mod in effect.modifiers.iter() {
            if let Ok(Some(template)) = RawItemModTemplate::try_from_effect_mod(binding, effect, effect_mod) {
                reuse_rmods.push(template.complete_with_affector_uid(item_uid));
            }
        }
        if let Some(custom_mod) = effect.calc_custom_mod
            && let Ok(Some(template)) = custom_mod.make_rmod(u_data.get_rd().get_attr_consts(), effect)
        {
            reuse_rmods.push(template.complete_with_affector_uid(item_uid));
        }
        // Buffs - only fully defined ones are processed here
        if let Some(effect_buff) = &effect.buff {
            for buff_full in effect_buff.full.iter() {
                let buff = u_data.get_rd().get_buff_by_rid(buff_full.buff_rid);
                for buff_mod in buff.mods.iter() {
                    if let Ok(Some(template)) =
                        RawItemModTemplate::try_from_buff_full_mod(binding, effect, buff, buff_full, buff_mod)
                    {
                        reuse_rmods.push(template.complete_with_affector_uid(item_uid));
                    }
                }
            }
        }
    }
    pub(super) fn generate_dependent_buff_mods_for_effect(
        &mut self,
        reuse_rmods: &mut Vec<RawItemModifier>,
        ctx: &SvcCtx,
        item_uid: UItemId,
        item: &UItem,
        effect: &REffect,
    ) {
        reuse_rmods.clear();
        // Buffs which are partially defined and rely on on-item attributes to complete definition
        if let Some(effect_buff) = &effect.buff
            && let Some(buff_attr_merge) = &effect_buff.attr_merge
        {
            for (buff_type_attr_rid, buff_str_attr_rid) in ctx.ac().buff_merge_ids_strs.iter() {
                if let Ok(buff_id_cval) = self.get_item_attr_rfull(ctx, item_uid, *buff_type_attr_rid) {
                    let Some(buff_aid) = ABuffId::try_eve_from_f64_rounded(buff_id_cval.extra.into_f64()) else {
                        continue;
                    };
                    let Some(buff) = ctx.u_data.get_rd().get_buff_by_aid(&buff_aid) else {
                        continue;
                    };
                    add_buff_mods_with_attr(
                        reuse_rmods,
                        ctx.u_data,
                        item_uid,
                        item,
                        effect,
                        buff,
                        buff_attr_merge.scope,
                        Some(*buff_type_attr_rid),
                        *buff_str_attr_rid,
                    );
                }
            }
        }
    }
    pub(super) fn generate_dependent_buff_mods_for_attr(
        &mut self,
        ctx: &SvcCtx,
        item_uid: UItemId,
        item: &UItem,
        effect_rids: impl Iterator<Item = REffectId>,
        buff_type_attr_rid: RAttrId,
    ) -> Vec<RawItemModifier> {
        let mut rmods = Vec::new();
        let Some(buff_str_attr_rid) = ctx
            .u_data
            .get_rd()
            .get_attr_by_rid(buff_type_attr_rid)
            .buff_str_attr_rid
        else {
            return rmods;
        };
        for effect_rid in effect_rids {
            let effect = ctx.u_data.get_rd().get_effect_by_rid(effect_rid);
            if let Some(effect_buff) = &effect.buff
                && let Some(buff_attr_merge) = &effect_buff.attr_merge
                && let Ok(buff_id_cval) = self.get_item_attr_rfull(ctx, item_uid, buff_type_attr_rid)
            {
                let Some(buff_aid) = ABuffId::try_eve_from_f64_rounded(buff_id_cval.extra.into_f64()) else {
                    continue;
                };
                let Some(buff) = ctx.u_data.get_rd().get_buff_by_aid(&buff_aid) else {
                    continue;
                };
                add_buff_mods_with_attr(
                    &mut rmods,
                    ctx.u_data,
                    item_uid,
                    item,
                    effect,
                    buff,
                    buff_attr_merge.scope,
                    Some(buff_type_attr_rid),
                    buff_str_attr_rid,
                );
            }
        }
        rmods
    }
}

fn add_buff_mods_with_attr(
    rmods: &mut Vec<RawItemModifier>,
    u_data: &UData,
    item_uid: UItemId,
    item: &UItem,
    effect: &REffect,
    buff: &RBuff,
    buff_scope: REffectBuffScope,
    buff_type_attr_rid: Option<RAttrId>,
    buff_str_attr_rid: RAttrId,
) {
    let binding = RawModBinding::new(u_data, item_uid, item);
    for buff_mod in buff.mods.iter() {
        if let Ok(Some(template)) = RawItemModTemplate::try_from_buff_with_attr(
            binding,
            effect,
            buff,
            buff_scope,
            buff_mod,
            buff_type_attr_rid,
            buff_str_attr_rid,
        ) {
            rmods.push(template.complete_with_affector_uid(item_uid));
        }
    }
}
