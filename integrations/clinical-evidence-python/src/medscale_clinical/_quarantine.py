# SPDX-License-Identifier: Apache-2.0
"""Quarantine error and fail-closed boundary for copyleft/non-OSI upstream bridges."""

from __future__ import annotations

QUARANTINE_CODE = "BLOCKED_EXTERNAL_RIGHTS"


class QuarantinedBridgeError(RuntimeError):
    """Raised when a license-quarantined external bridge is invoked."""

    code = QUARANTINE_CODE
