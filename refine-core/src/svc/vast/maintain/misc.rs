use crate::{
    svc::{Vast, vast::val::ValFighterSquadSizeFighterStored},
    ud::{UFighter, UItemId},
};

impl Vast {
    pub(in crate::svc) fn fighter_count_changed(&mut self, fighter_uid: UItemId, fighter: &UFighter) {
        let fit_data = self.get_fit_data_mut(fighter.get_fit_uid());
        let fighter_rib = fighter.get_r_item_base().unwrap();
        let count = fighter.get_count_info_effective().unwrap();
        fit_data
            .fighters_volume
            .insert(fighter_uid, fighter_rib.volume * count.current.into_pvalue());
        match count.current > count.max {
            true => fit_data.fighter_squad_size.insert(
                fighter_uid,
                ValFighterSquadSizeFighterStored {
                    size: count.current,
                    max_size: count.max,
                },
            ),
            false => fit_data.fighter_squad_size.remove(&fighter_uid),
        };
    }
}
