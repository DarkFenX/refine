use crate::{
    ad::AItemId,
    rd::{RAffecteeMask, RAttrId, RItemBase, RSkill},
    svc::calc::{ActiveLocations, AffecteeFilter, Location, LocationKind, RawSkillModTemplate, SkillModTemplateId},
    ud::{UFit, UItem},
    util::{DenseId, RMapVec, SDenseDefault},
};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Table
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Tells which skill modifiers affect an attribute of an item.
///
/// It is a part of the data source and is shared by all the fits, so skills do not have to register
/// their modifiers. The exception is effects which do not run by default: they are not here, and
/// are registered if something makes them run.
pub(in crate::svc::calc) struct SkillModTable {
    // The vast majority of attributes has just 1 entry, just a few have more than 10
    by_attr: SDenseDefault<RAttrId, Vec<SkillModEntry>>,
    // Modifiers which affect items located on something, but not the location itself
    by_loc: RMapVec<LocationKind, SkillModTemplateId>,
}
impl SkillModTable {
    pub(in crate::svc::calc) fn new(skills: &[(AItemId, RSkill)], templates: &[RawSkillModTemplate]) -> Self {
        let mut by_attr = SDenseDefault::new(Vec::new());
        let mut by_loc = RMapVec::new();
        let effects = skills.iter().flat_map(|(_, skill)| skill.effects.iter());
        for effect in effects.filter(|effect| effect.runs_by_default) {
            let range = effect.rmod_templates.start as usize..effect.rmod_templates.end as usize;
            for (index, template) in range.clone().zip(&templates[range]) {
                let affectee_filter = template.body.affectee_filter;
                let template_id = SkillModTemplateId::new(index);
                by_attr
                    .get_mut(template.body.affectee_attr_rid)
                    .push(SkillModEntry::new(affectee_filter, template_id));
                if let AffecteeFilter::Loc(loc) | AffecteeFilter::LocGrp(loc, _) | AffecteeFilter::LocSrq(loc, _) =
                    affectee_filter
                    && let Ok(loc_kind) = loc.try_into()
                {
                    by_loc.add_entry(loc_kind, template_id);
                }
            }
        }
        Self { by_attr, by_loc }
    }
    pub(in crate::svc::calc) fn iter_for_affectee(
        &self,
        item: &UItem,
        fit: &UFit,
        attr_rid: RAttrId,
    ) -> impl Iterator<Item = SkillModTemplateId> {
        let item_rib = item.get_r_item_base().unwrap();
        self.by_attr
            .get(attr_rid)
            .iter()
            .filter(move |entry| {
                entry.affectee_mask.intersects(item_rib.affectee_mask) && entry.is_affectee(item, item_rib, fit)
            })
            .map(|entry| entry.template_id)
    }
    pub(in crate::svc::calc) fn iter_for_loc(
        &self,
        loc_kind: &LocationKind,
    ) -> impl ExactSizeIterator<Item = SkillModTemplateId> {
        self.by_loc.get(loc_kind).copied()
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Entry
////////////////////////////////////////////////////////////////////////////////////////////////////
#[derive(Clone)]
struct SkillModEntry {
    affectee_filter: AffecteeFilter,
    affectee_mask: RAffecteeMask,
    template_id: SkillModTemplateId,
}
impl SkillModEntry {
    fn new(affectee_filter: AffecteeFilter, template_id: SkillModTemplateId) -> Self {
        Self {
            affectee_filter,
            affectee_mask: match affectee_filter {
                AffecteeFilter::Direct(..) | AffecteeFilter::Loc(..) => RAffecteeMask::ANY,
                AffecteeFilter::LocGrp(_, item_grp_id) => RAffecteeMask::from_grp(item_grp_id),
                AffecteeFilter::LocSrq(_, srq_type_aid) | AffecteeFilter::OwnSrq(srq_type_aid) => {
                    RAffecteeMask::from_srq(srq_type_aid)
                }
            },
            template_id,
        }
    }
    // Has to follow the same rules as the standard register
    fn is_affectee(&self, item: &UItem, item_rib: &RItemBase, fit: &UFit) -> bool {
        let is_on_loc = |loc: Location| ActiveLocations::new(item, fit).any(|loc_kind| loc.try_into() == Ok(loc_kind));
        match self.affectee_filter {
            AffecteeFilter::Direct(loc) => item
                .get_root_loc_kind()
                .is_some_and(|loc_kind| loc.try_into() == Ok(loc_kind)),
            AffecteeFilter::Loc(loc) => is_on_loc(loc),
            AffecteeFilter::LocGrp(loc, item_grp_id) => item_rib.grp_id == item_grp_id && is_on_loc(loc),
            AffecteeFilter::LocSrq(loc, srq_type_aid) => item_rib.srqs.contains_key(&srq_type_aid) && is_on_loc(loc),
            AffecteeFilter::OwnSrq(srq_type_aid) => {
                item_rib.srqs.contains_key(&srq_type_aid) && item.is_owner_modifiable()
            }
        }
    }
}
