use crate::{FitId, ItemId, OptionExt, svc::vast::val::ValKind};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Options - construction
////////////////////////////////////////////////////////////////////////////////////////////////////
/// Solar system validation options.
#[cfg_attr(feature = "serde", derive(serde::Deserialize))]
#[derive(Clone, Default)]
pub struct ValOptionsSol {
    /// Fit IDs to validate, None means all fits of the solar system.
    #[cfg_attr(feature = "serde", serde(default))]
    pub fit_ids: Option<Vec<FitId>>,
    /// Validation options.
    #[cfg_attr(feature = "serde", serde(default))]
    pub options: ValOptions,
}

/// Validation options.
///
/// By default, all validations are disabled.
#[derive(Clone)]
pub struct ValOptions<I = ItemId> {
    pub(super) default: bool = false,
    pub(super) overrides: Vec<(ValKind, OptionExt<ValEnabled<I>>)> = Vec::new(),
}
const impl<I> Default for ValOptions<I> {
    fn default() -> Self {
        Self { .. }
    }
}
impl<I> ValOptions<I> {
    /// True to have all validations enabled by default, false to have them disabled.
    pub const fn new(default: bool) -> Self {
        Self { default, .. }
    }
    /// Enables several validations. Replaces overrides they had.
    pub fn with_enabled(self, kinds: impl IntoIterator<Item = ValKind>) -> Self {
        (kinds.into_iter()).fold(self, |options, kind| options.with_override(kind, OptionExt::Enabled))
    }
    /// Disables several validations. Replaces overrides they had.
    pub fn with_disabled(self, kinds: impl IntoIterator<Item = ValKind>) -> Self {
        (kinds.into_iter()).fold(self, |options, kind| options.with_override(kind, OptionExt::Disabled))
    }
    /// True to have all validations enabled by default, false to have them disabled.
    pub fn with_override_capacity(default: bool, capacity: usize) -> Self {
        Self {
            default,
            overrides: Vec::with_capacity(capacity),
        }
    }
    /// Replaces the override the validation had.
    pub fn with_override(mut self, kind: ValKind, option: OptionExt<ValEnabled<I>>) -> Self {
        match self.get_override_mut(kind) {
            Some(old_option) => *old_option = option,
            None => self.overrides.push((kind, option)),
        }
        self
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Options - general methods
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<I> ValOptions<I> {
    pub const fn get_default(&self) -> bool {
        self.default
    }
    /// None when the validation follows the default.
    pub fn get_override(&self, kind: ValKind) -> Option<&OptionExt<ValEnabled<I>>> {
        self.overrides
            .iter()
            .find(|(opt_kind, _)| *opt_kind == kind)
            .map(|(_, option)| option)
    }
    /// None when the validation follows the default.
    pub fn get_override_mut(&mut self, kind: ValKind) -> Option<&mut OptionExt<ValEnabled<I>>> {
        self.overrides
            .iter_mut()
            .find(|(opt_kind, _)| *opt_kind == kind)
            .map(|(_, option)| option)
    }
    /// One entry per validation which has an override.
    pub fn iter_overrides(&self) -> impl ExactSizeIterator<Item = (ValKind, &OptionExt<ValEnabled<I>>)> {
        self.overrides.iter().map(|(kind, option)| (*kind, option))
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Options - conversions
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<I1> ValOptions<I1> {
    // Behavior is the same as for ID-to-UID conversion: silently skip on mapping failure
    pub fn filter_map_item_ids<I2, M>(self, mut item_mapper: M) -> ValOptions<I2>
    where
        M: FnMut(I1) -> Option<I2>,
    {
        let mut new_overrides = Vec::with_capacity(self.overrides.len());
        for (kind, option) in self.overrides {
            let new_option = match option {
                OptionExt::Disabled => OptionExt::Disabled,
                OptionExt::Enabled => OptionExt::Enabled,
                OptionExt::EnabledExtended(enabled) => OptionExt::EnabledExtended(ValEnabled {
                    kfs: enabled.kfs.into_iter().filter_map(&mut item_mapper).collect(),
                }),
            };
            new_overrides.push((kind, new_option));
        }
        ValOptions {
            default: self.default,
            overrides: new_overrides,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// KFs
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg_attr(feature = "serde", derive(serde::Deserialize), serde(transparent))]
#[derive(Clone)]
pub struct ValEnabled<I = ItemId> {
    pub(super) kfs: Vec<I> = Vec::new(),
}
const impl<I> Default for ValEnabled<I> {
    fn default() -> Self {
        Self { .. }
    }
}
impl<I> ValEnabled<I> {
    pub const fn new() -> Self {
        Self::default()
    }
    /// Known failures of a validation.
    ///
    /// Every validation failure is attached to an item. Items listed here will not be returned as
    /// validation failures. If all validation's failures are known, it is passed.
    pub fn with_kfs(mut self, kfs: impl IntoIterator<Item = I>) -> Self {
        self.kfs = kfs.into_iter().collect();
        self
    }
    pub const fn get_kfs(&self) -> &[I] {
        self.kfs.as_slice()
    }
    pub fn extend_kfs(&mut self, kfs: impl IntoIterator<Item = I>) {
        self.kfs.extend(kfs);
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Custom de/serialization
////////////////////////////////////////////////////////////////////////////////////////////////////
#[cfg(feature = "serde")]
mod custom_serde {
    use serde::de::{Deserialize, Deserializer, Error, IgnoredAny, IntoDeserializer, MapAccess, Visitor};

    use super::*;
    use crate::svc::vast::shared::DefOptionExt;

    impl<'de, I> Deserialize<'de> for ValOptions<I>
    where
        I: Deserialize<'de>,
    {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            struct VisitorImpl<I>(std::marker::PhantomData<I>);

            impl<'de, I> Visitor<'de> for VisitorImpl<I>
            where
                I: Deserialize<'de>,
            {
                type Value = ValOptions<I>;

                fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                    formatter.write_str("struct ValOptions")
                }

                fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
                where
                    A: MapAccess<'de>,
                {
                    let mut options = ValOptions::default();
                    while let Some(key) = map.next_key()? {
                        match key {
                            FieldKind::Default => {
                                options.default = map.next_value()?;
                            }
                            FieldKind::Option(kind) => {
                                // Deserialize as default-capable option, but discard default
                                // variant right away - we do not need to store it
                                if let Some(option) = map.next_value::<DefOptionExt<_>>()?.into_option_ext() {
                                    options = options.with_override(kind, option);
                                }
                            }
                            // Skip entries with unrecognizable field names
                            FieldKind::Unknown => {
                                map.next_value::<IgnoredAny>()?;
                            }
                        }
                    }
                    Ok(options)
                }
            }

            deserializer.deserialize_map(VisitorImpl(std::marker::PhantomData))
        }
    }

    enum FieldKind {
        Default,
        Option(ValKind),
        Unknown,
    }
    impl<'de> Deserialize<'de> for FieldKind {
        fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
        where
            D: Deserializer<'de>,
        {
            struct VisitorImpl;

            impl<'de> Visitor<'de> for VisitorImpl {
                type Value = FieldKind;

                fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                    formatter.write_str("validation option name")
                }

                fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
                where
                    E: Error,
                {
                    if v == "default" {
                        return Ok(FieldKind::Default);
                    }
                    let kind_deserializer = IntoDeserializer::<E>::into_deserializer(v);
                    Ok(match ValKind::deserialize(kind_deserializer) {
                        Ok(kind) => FieldKind::Option(kind),
                        Err(..) => FieldKind::Unknown,
                    })
                }
            }

            deserializer.deserialize_identifier(VisitorImpl)
        }
    }
}
