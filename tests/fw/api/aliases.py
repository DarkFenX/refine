
type DpsProfileAlias = tuple[float, float, float, float] | tuple[float, float, float, float, tuple[float, float] | None]
type MutaAdd = int | tuple[int, dict[int | str, float | str]]
type MutaChange = dict[int | str, float | str | None]
type InfoMode[T] = T | tuple[T, list[tuple[T, list[str]]]]
type StatsOptions[T] = T | tuple[T, list[tuple[T, list[str]]]]
type StateChanges[T] = list[tuple[T, list[str]]]
