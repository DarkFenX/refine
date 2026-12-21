import dataclasses

from fw.util import Absent, cast_to_prefixed_str


@dataclasses.dataclass(kw_only=True)
class OptDmgCandidateMutated:

    base_type_id: int
    mutator_type_id: int
    price: float
    attrs: dict[int, float | str] | type[Absent] = Absent

    def to_dict(self) -> dict:
        data = {'base_type_id': self.base_type_id, 'mutator_type_id': self.mutator_type_id, 'price': self.price}
        if self.attrs is not Absent:
            data['attrs'] = {cast_to_prefixed_str(val=k, prefix='e'): v for k, v in self.attrs.items()}
        return data


@dataclasses.dataclass
class FitOptDmgResult:

    type_ids: list[int]
    mutated_indexes: list[int]
    price: float
    dps: float

    def __init__(self, *, data: dict) -> None:
        self.type_ids = data['type_ids']
        self.mutated_indexes = data['mutated_indexes']
        self.price = data['price']
        self.dps = data['dps']
