import dataclasses

from fw.api.commands import BaseCommand


@dataclasses.dataclass(kw_only=True)
class TxSavepointCmd(BaseCommand):

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'savepoint'
        return body


@dataclasses.dataclass(kw_only=True)
class TxRollbackCmd(BaseCommand):

    def serialize(self) -> dict:
        body = super().serialize()
        body['type'] = 'rollback'
        return body
