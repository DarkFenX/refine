use crate::{Count, PValue};

#[derive(Copy, Clone, Eq, PartialEq)]
pub(crate) struct OutputSimple<I> {
    pub(crate) instance: I,
    pub(crate) delay: PValue,
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// General operations
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<I> OutputSimple<I> {
    pub(super) fn get_instance(&self) -> I
    where
        I: Copy,
    {
        self.instance
    }
    pub(super) fn get_instance_count(&self) -> Count {
        Count::ONE
    }
    pub(super) fn get_delay(&self) -> PValue {
        self.delay
    }
    pub(super) fn get_immediate_instance(&self) -> Option<I>
    where
        I: Copy,
    {
        match self.delay {
            PValue::ZERO => Some(self.instance),
            _ => None,
        }
    }
}

////////////////////////////////////////////////////////////////////////////////////////////////////
// Math
////////////////////////////////////////////////////////////////////////////////////////////////////
impl<I> OutputSimple<I>
where
    I: std::ops::MulAssign<PValue>,
{
    pub(super) fn instance_mul_assign(&mut self, rhs: PValue) {
        self.instance.mul_assign(rhs);
    }
}
