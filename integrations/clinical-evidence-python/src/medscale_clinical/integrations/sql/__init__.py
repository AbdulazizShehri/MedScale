# SPDX-License-Identifier: Apache-2.0
# Modified from maziyarpanahi/openmed@5b79cae5 (openmed/integrations/sql/__init__.py): renamed package/symbols to medscale_clinical / MedScale.
"""Read-only SQL projections for versioned MedScale resources."""

from .journey_views import (
    JOURNEY_SQL_SCHEMA_VERSION,
    JOURNEY_SQL_VIEWS,
    JourneySQLCredential,
    JourneySQLQueryResult,
    JourneySQLView,
    query_journey_view,
    render_journey_view_schema,
    validate_journey_analytics_sql,
)

__all__ = [
    "JOURNEY_SQL_SCHEMA_VERSION",
    "JOURNEY_SQL_VIEWS",
    "JourneySQLCredential",
    "JourneySQLQueryResult",
    "JourneySQLView",
    "query_journey_view",
    "render_journey_view_schema",
    "validate_journey_analytics_sql",
]
