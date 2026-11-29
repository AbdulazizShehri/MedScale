# SPDX-License-Identifier: Apache-2.0
"""Quarantined placeholder for sdcMicro (GPL-2.0)."""

from __future__ import annotations

from medscale_clinical._quarantine import QuarantinedBridgeError

LICENSE_ACKNOWLEDGEMENT_ENV = "MEDSCALE_ACCEPT_SDCMICRO_LICENSE"
GPL_NOTICE = (
    "BLOCKED_EXTERNAL_RIGHTS: sdcMicro is licensed under GPL-2.0 and is permanently "
    "quarantined out of MedScale distributions."
)

__all__ = [
    "GPL_NOTICE",
    "LICENSE_ACKNOWLEDGEMENT_ENV",
    "SDCMicroBridgeError",
    "SDCMicroLicenseError",
    "SDCMicroUnavailableError",
    "run_sdcmicro",
    "sdcmicro_risk_report",
]


class SDCMicroBridgeError(QuarantinedBridgeError):
    pass


class SDCMicroLicenseError(QuarantinedBridgeError):
    pass


class SDCMicroUnavailableError(QuarantinedBridgeError):
    pass


def run_sdcmicro(*_args, **_kwargs):
    raise SDCMicroLicenseError(GPL_NOTICE)


def sdcmicro_risk_report(*_args, **_kwargs):
    raise SDCMicroLicenseError(GPL_NOTICE)
