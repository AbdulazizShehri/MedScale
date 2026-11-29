# SPDX-License-Identifier: Apache-2.0
"""Lazy zero-dependency import guard for optional runtime extras."""

from __future__ import annotations

from typing import Any


class OptionalDependencyError(ImportError):
    """Raised when an optional integration extra is invoked without being installed."""

    def __init__(self, package: str, symbol: str = "", extra: str = "") -> None:
        target = f"{package}.{symbol}" if symbol else package
        hint = f'pip install "medscale-clinical-evidence[{extra}]"' if extra else f"pip install {package}"
        super().__init__(f"Optional dependency `{target}` is not installed. Install with: {hint}")
        self.package = package
        self.symbol = symbol
        self.extra = extra


class _OptionalStubBase:
    """Fallback base class for optional framework subclasses evaluated at runtime."""

    def __init__(self, *args: Any, **kwargs: Any) -> None:
        meta = getattr(type(self), "__medscale_optional_meta__", ("optional", "", ""))
        raise OptionalDependencyError(meta[0], meta[1], meta[2])

    def __class_getitem__(cls, _item: Any) -> type[_OptionalStubBase]:
        return cls


class _LazyOptionalProxy:
    """Import-time placeholder for optional frameworks, decorators, and base classes."""

    def __init__(self, package: str, symbol: str = "", extra: str = "") -> None:
        self._package = package
        self._symbol = symbol
        self._extra = extra

    def __repr__(self) -> str:
        return f"<OptionalDependencyProxy {self._package}:{self._symbol}>"

    def __getattr__(self, item: str) -> Any:
        if item.startswith("__") and item.endswith("__"):
            raise AttributeError(item)
        nxt = f"{self._symbol}.{item}" if self._symbol else item
        return _LazyOptionalProxy(self._package, nxt, self._extra)

    def __mro_entries__(self, _bases: tuple[Any, ...]) -> tuple[type[Any], ...]:
        attrs = {"__medscale_optional_meta__": (self._package, self._symbol, self._extra)}
        return (type(f"OptionalStub_{self._package}_{self._symbol.replace('.', '_')}", (_OptionalStubBase,), attrs),)

    def __getitem__(self, _item: Any) -> _LazyOptionalProxy:
        return self

    def __or__(self, other: Any) -> Any:
        return other

    def __ror__(self, other: Any) -> Any:
        return other

    def __call__(self, *args: Any, **kwargs: Any) -> Any:
        if len(args) == 1 and not kwargs and (isinstance(args[0], type) or callable(args[0])):
            return args[0]
        return _LazyOptionalProxy(self._package, self._symbol, self._extra)


def optional_symbol(package: str, symbol: str = "", extra: str = "") -> _LazyOptionalProxy:
    return _LazyOptionalProxy(package, symbol, extra)
