# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/service/privacy_proxy/__init__.py): renamed package/symbols to medscale_clinical / MedScale.
"""OpenAI-compatible local privacy-proxy service."""

from .app import PrivacyProxy, PrivacyProxyLimits, create_app

__all__ = ["PrivacyProxy", "PrivacyProxyLimits", "create_app"]
