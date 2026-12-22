use super::*;

#[test]
fn type_checking_view() {
	let source = r###"
"""Docs."""
import typing as _typing
_T = _typing.TypeVar("_T")
LIMIT = 5
if _typing.TYPE_CHECKING:
    def marked(n: int) -> int:
        """Docs."""
        ...
if not _typing.TYPE_CHECKING:
    def marked(n):
        return n
class Point:
    """Docs."""
    x: int
    def __eq__(self, other: object) -> bool:
        return True
    def _hidden(self) -> None: ...
    async def later(self, n: int = 0) -> int:
        return n
class Event:
    if _typing.TYPE_CHECKING:
        Moved: _typing.TypeAlias = "_Event_Moved"
class _Event_Moved(Event):
    _0: Point
class _Hidden:
    x: int
if _n.contract() != 1:
    raise ImportError("mismatch")
"###;
	assert_eq!(
		stub(source).unwrap(),
		r###"LIMIT = 5
def marked(n: int) -> int: ...
class Point:
    x: int
    def __eq__(self, other: object) -> bool: ...
    async def later(self, n: int=0) -> int: ...
class Event:
    Moved: _typing.TypeAlias = '_Event_Moved'
class _Event_Moved(Event):
    _0: Point
"###
	);
}

#[test]
fn tuple_subscripts_and_unions() {
	let source = "def f(arg: tuple[int, tuple[str, int]]) -> str | None: ...\nlabel = '[(a, b)]'\n";
	assert_eq!(stub(source).unwrap(), source);
}
