# SPDX-License-Identifier: Apache-2.0
"""Compatibility CLI alias forwarding `medscale.deploy.journey`."""

from __future__ import annotations

from medscale_clinical.deploy.journey import *  # noqa: F401,F403

if __name__ == "__main__":
    from medscale_clinical.deploy.journey import main

    raise SystemExit(main())
