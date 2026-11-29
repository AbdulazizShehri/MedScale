# SPDX-License-Identifier: Apache-2.0
"""Compatibility namespace `medscale` aliasing `medscale_clinical` v1.0.0."""

from __future__ import annotations

import importlib
import importlib.abc
import importlib.util
import sys
from typing import Any

import medscale_clinical as _impl

__version__ = getattr(_impl, "__version__", "1.0.0")


class _MedScaleAliasFinder(importlib.abc.MetaPathFinder):
    """Redirect `medscale.<submod>` imports to `medscale_clinical.<submod>` seamlessly."""

    def find_spec(self, fullname: str, path: Any = None, target: Any = None):
        if not fullname.startswith("medscale."):
            return None
        mapped = "medscale_clinical." + fullname.removeprefix("medscale.")
        real_spec = importlib.util.find_spec(mapped)
        if real_spec is None:
            return None
        is_pkg = real_spec.submodule_search_locations is not None
        loader = _MedScaleAliasLoader(mapped)
        spec = importlib.util.spec_from_loader(fullname, loader, is_package=is_pkg)
        if spec is not None and is_pkg and real_spec.submodule_search_locations is not None:
            spec.submodule_search_locations = list(real_spec.submodule_search_locations)
        return spec


class _MedScaleAliasLoader(importlib.abc.Loader):
    def __init__(self, target_name: str) -> None:
        self._target = target_name

    def create_module(self, spec):
        mod = importlib.import_module(self._target)
        sys.modules[spec.name] = mod
        return mod

    def exec_module(self, module) -> None:
        return None


if not any(isinstance(f, _MedScaleAliasFinder) for f in sys.meta_path):
    sys.meta_path.insert(0, _MedScaleAliasFinder())


def __getattr__(name: str) -> Any:
    return getattr(_impl, name)
