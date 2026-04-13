"""
Health route — GET /healthz

FastAPI concepts demonstrated here:
  - APIRouter: lets you group related endpoints and mount them in main.py
    with a prefix and shared tags.  This keeps each concern in its own file.
  - Response models: returning a plain dict is fine for a health endpoint,
    but a typed Pydantic model would add OpenAPI docs automatically.
"""

from __future__ import annotations

from fastapi import APIRouter

router = APIRouter(tags=["health"])


@router.get("/healthz", summary="Liveness probe")
async def healthz() -> dict:
    """
    Kubernetes / Docker liveness probe endpoint.

    Returns HTTP 200 with `{"status": "ok"}` when the service is running.
    No dependencies are checked here — for a readiness probe that checks
    model warm-up, add a separate `/readyz` route.
    """
    return {"status": "ok"}
