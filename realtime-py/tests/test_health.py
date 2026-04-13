"""
Tests for the /healthz endpoint.

pytest-asyncio concepts:
  - `@pytest.mark.asyncio` — tells pytest-asyncio to run this coroutine in
    an event loop.  Requires `asyncio_mode = "auto"` in pytest.ini / pyproject.toml
    OR the explicit mark on each test.
  - `httpx.AsyncClient` with `transport=ASGITransport(app=app)` — makes real
    HTTP requests against the FastAPI ASGI app **in-process**, so no network
    port is opened.  Much faster and simpler than spinning up uvicorn.
  - `lifespan=True` — tells the async client to invoke the FastAPI lifespan
    context manager (startup/shutdown hooks) around the test.
"""

from __future__ import annotations

import pytest
import httpx
from httpx import ASGITransport

from app.main import app


@pytest.mark.asyncio
async def test_healthz_returns_200() -> None:
    """GET /healthz must respond HTTP 200."""
    async with httpx.AsyncClient(
        transport=ASGITransport(app=app), base_url="http://test"
    ) as client:
        response = await client.get("/healthz")
    assert response.status_code == 200


@pytest.mark.asyncio
async def test_healthz_body_has_status_ok() -> None:
    """GET /healthz body must be {\"status\": \"ok\"}."""
    async with httpx.AsyncClient(
        transport=ASGITransport(app=app), base_url="http://test"
    ) as client:
        response = await client.get("/healthz")
    data = response.json()
    assert data.get("status") == "ok"


@pytest.mark.asyncio
async def test_root_returns_200() -> None:
    """GET / must respond HTTP 200 (sanity check for the bare root)."""
    async with httpx.AsyncClient(
        transport=ASGITransport(app=app), base_url="http://test"
    ) as client:
        response = await client.get("/")
    assert response.status_code == 200
