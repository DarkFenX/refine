use std::sync::LazyLock;

use crate::{
    ad::AAttrId,
    nd::attr::{NAttr, defs},
    util::RMap,
};

pub(crate) static N_ATTR_MAP: LazyLock<RMap<AAttrId, NAttr>> = LazyLock::new(get_attr_map);

fn get_attr_map() -> RMap<AAttrId, NAttr> {
    [
        defs::c1_warp_bubble_strength::mk_n_attr(),
        defs::c2_disallow_warping::mk_n_attr(),
        defs::c3_disallow_drive_jumping_only::mk_n_attr(),
        defs::e11_power_output::mk_n_attr(),
        defs::e30_power::mk_n_attr(),
        defs::e48_cpu_output::mk_n_attr(),
        defs::e50_cpu::mk_n_attr(),
        defs::e189_tgt_filter_typelist_id::mk_n_attr(),
        defs::e2468_warfare_buff1_id::mk_n_attr(),
        defs::e2470_warfare_buff2_id::mk_n_attr(),
        defs::e2472_warfare_buff3_id::mk_n_attr(),
        defs::e2536_warfare_buff4_id::mk_n_attr(),
        defs::e5745_valid_tgt_whitelist::mk_n_attr(),
    ]
    .into_iter()
    .map(|n_attr| (n_attr.aid, n_attr))
    .collect()
}
