use crate::{
    PValue, UnitInterval, Value,
    rd::{RAttr, RAttrId},
    stats::StatCritOptions,
    svc::{
        Calc, SvcCtx,
        calc::{CtxModKey, CtxModifier, misc::ItemAttrData},
        err::UItemLoadedError,
    },
    ud::{UItem, UItemId},
};

impl Calc {
    pub(super) fn get_item_data_with_err(&self, item_uid: UItemId) -> Result<&ItemAttrData, UItemLoadedError> {
        // All loaded items have attribute map created for them
        self.attrs
            .get_item_attr_data(item_uid)
            .ok_or(UItemLoadedError { item_uid })
    }
    pub(in crate::svc::calc) fn get_all_mods_for_affectee(
        &self,
        reuse_ckeys: &mut Vec<CtxModKey>,
        ctx: &SvcCtx,
        item_uid: UItemId,
        item: &UItem,
        attr_rid: RAttrId,
    ) {
        self.std
            .get_mods_for_affectee(reuse_ckeys, item_uid, item, attr_rid, &ctx.u_data.fits);
        self.get_skill_mods_for_affectee(reuse_ckeys, ctx, item, attr_rid);
    }
    pub(super) fn calc_resist_mult(&mut self, ctx: &SvcCtx, cmod: &CtxModifier) -> Option<UnitInterval> {
        let r_resist = cmod.rmod.body.proj_spec?.resist?;
        let projectee_uid = cmod.ctx.get_item_uid()?;
        // Skills cannot be projected
        let projector_espec = cmod.rmod.get_item_espec()?;
        let resist = r_resist.get_mult_by_projection(ctx, self, projector_espec.item_uid, projectee_uid)?;
        Some(resist)
    }
    pub(super) fn calc_proj_mult(&mut self, ctx: &SvcCtx, cmod: &CtxModifier) -> Option<PValue> {
        let item_uid = cmod.ctx.get_item_uid()?;
        let proj_mult_getter = cmod.rmod.body.proj_spec?.proj_mult?;
        // Skills cannot be projected
        let projector_espec = cmod.rmod.get_item_espec()?;
        let effect = ctx.u_data.get_rd().get_effect_by_rid(projector_espec.effect_rid);
        let proj_data = ctx.eff_projs.get_proj_data(projector_espec, item_uid)?;
        Some(proj_mult_getter.get_proj_mult(
            ctx,
            self,
            projector_espec.item_uid,
            effect,
            item_uid,
            proj_data,
            StatCritOptions::default(),
        ))
    }
}

pub(super) fn get_base_attr_value(item: &UItem, attr: &RAttr) -> Value {
    // Fetch unmodified on-item attribute value, or use base attribute value if it is not available
    match item.get_r_item_flex_data().unwrap().attrs.get(&attr.rid) {
        Some(orig_val) => *orig_val,
        None => attr.def_val,
    }
}
