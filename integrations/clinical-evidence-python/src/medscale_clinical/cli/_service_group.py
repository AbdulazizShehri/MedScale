# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/cli/_service_group.py): renamed package/symbols to medscale_clinical / MedScale.
"""Shared ``medscale service`` command group.

Several modules contribute subcommands (``preflight``, ``diagnose``,
``verify-bundle``) to one ``medscale service`` group. Argparse refuses a second
parser with the same name, so every contributor registers through
:func:`service_commands`, which creates the group once.
"""

from __future__ import annotations

import argparse

SERVICE_COMMAND = "service"
_COMMANDS_ATTRIBUTE = "_medscale_service_commands"


def service_commands(
    subparsers: argparse._SubParsersAction,
) -> argparse._SubParsersAction:
    """Return the ``medscale service`` subcommand collection, creating it once.

    Args:
        subparsers: The root subparser collection.

    Returns:
        The subparser collection that ``medscale service`` subcommands join.
    """
    parser = subparsers.choices.get(SERVICE_COMMAND)
    if parser is None:
        parser = subparsers.add_parser(
            SERVICE_COMMAND,
            help="Check service security and collect diagnostics without PHI.",
        )
        commands = parser.add_subparsers(dest="service_command", required=True)
        setattr(parser, _COMMANDS_ATTRIBUTE, commands)
    return getattr(parser, _COMMANDS_ATTRIBUTE)


__all__ = ["SERVICE_COMMAND", "service_commands"]
