use crate::{SkillLevel, Value, svc::calc::SkillStrId, util::DenseId};

////////////////////////////////////////////////////////////////////////////////////////////////////
// Shared
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) type SkillStrTable = [Value; SkillLevel::COUNT];

pub(super) struct SkillStrTablesGen<S> {
    data: S,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Composing
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) type SkillStrTablesMut = SkillStrTablesGen<Vec<SkillStrTable>>;
impl SkillStrTablesMut {
    pub(super) fn new() -> Self {
        Self { data: Vec::new() }
    }
    // Query methods
    pub(super) fn len(&self) -> usize {
        self.data.len()
    }
    // Modification methods
    pub(super) fn add(&mut self, table: SkillStrTable) -> SkillStrId {
        let str_id = SkillStrId::new(self.data.len());
        self.data.push(table);
        str_id
    }
    // Consumption methods
    pub(super) fn into_stored(self) -> SkillStrTables {
        SkillStrTables {
            data: self.data.into_boxed_slice(),
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Storing
////////////////////////////////////////////////////////////////////////////////////////////////////
pub(super) type SkillStrTables = SkillStrTablesGen<Box<[SkillStrTable]>>;
impl SkillStrTables {
    #[inline]
    pub(super) fn get(&self, str_id: SkillStrId, level: SkillLevel) -> Value {
        self.data[str_id.index()][level.into_u8() as usize]
    }
}
