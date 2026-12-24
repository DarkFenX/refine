use crate::{
    OptionExt,
    val::{FitValResultDetails, ValEnabled, ValOptions},
};

pub(super) fn add_failed_items_to_kfs(val_options: &mut ValOptions, val_result: &FitValResultDetails) {
    for (kind, item_ids) in val_result.iter_failed_item_ids() {
        match val_options.get_override_mut(kind) {
            Some(OptionExt::EnabledExtended(enabled)) => enabled.extend_kfs(item_ids),
            // Validation without override follows the default, which is enabled if it failed
            Some(OptionExt::Enabled) | None => {
                let option = OptionExt::EnabledExtended(ValEnabled::new().with_kfs(item_ids));
                *val_options = std::mem::take(val_options).with_override(kind, option);
            }
            // Disabled validation is not run, so nothing fails it
            Some(OptionExt::Disabled) => (),
        }
    }
}
