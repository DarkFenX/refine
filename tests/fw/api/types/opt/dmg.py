import dataclasses


@dataclasses.dataclass
class FitOptDmgResult:

    type_ids: list[int]
    price: float
    dps: float

    def __init__(self, *, data: dict) -> None:
        self.type_ids = data['type_ids']
        self.price = data['price']
        self.dps = data['dps']
