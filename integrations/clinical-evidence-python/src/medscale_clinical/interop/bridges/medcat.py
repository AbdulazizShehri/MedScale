# SPDX-License-Identifier: Apache-2.0
"""Quarantined placeholder for MedCAT (Elastic License 2.0)."""

from __future__ import annotations

from medscale_clinical._quarantine import QuarantinedBridgeError

LICENSE_ENV_VAR = "MEDSCALE_ACCEPT_MEDCAT_LICENSE"
LICENSE_NOTICE = (
    "BLOCKED_EXTERNAL_RIGHTS: MedCAT/CogStack is licensed under Elastic License 2.0 "
    "(non-OSI) and is permanently quarantined out of MedScale distributions."
)


class MedCATLicenseNotAcknowledgedError(QuarantinedBridgeError):
    pass


class MedCATBridgeError(QuarantinedBridgeError):
    pass


def license_acknowledged(*_args, **_kwargs) -> bool:
    return False


def ensure_license_acknowledged(*_args, **_kwargs) -> None:
    raise MedCATLicenseNotAcknowledgedError(LICENSE_NOTICE)


def extract_medcat_concepts(*_args, **_kwargs):
    raise MedCATBridgeError(LICENSE_NOTICE)


def attach_medcat_codes(*_args, **_kwargs):
    raise MedCATBridgeError(LICENSE_NOTICE)
