"""
Pydantic schemas for the ML inference service.

FastAPI uses Pydantic models for:
  - Request validation (body, form fields, query params)
  - Response serialisation (JSON output)
  - OpenAPI schema generation (auto docs at /docs)

Pydantic v2 is required; the `model_config` approach replaces the inner `Config` class.
"""

from __future__ import annotations

from typing import Any, Dict, Literal

from pydantic import BaseModel, Field

# The four CV models this service currently stubs.
ModelName = Literal[
    "style-transfer",
    "object-detection",
    "pose-estimation",
    "depth-estimation",
]


class InferenceRequest(BaseModel):
    """
    Parameters submitted alongside the image upload.

    FastAPI reads these from multipart/form-data fields, so the schema is
    referenced in the route rather than used as a body JSON object.
    """

    model: ModelName = Field(
        ...,
        description="Which CV model to run.",
        examples=["object-detection"],
    )
    params: str = Field(
        default="{}",
        description="JSON-encoded model-specific parameters (e.g. style name, confidence threshold).",
    )


class InferenceResult(BaseModel):
    """
    Structured result returned after running a model.

    `result` and `metadata` are open dicts so each model can return whatever
    shape makes sense — typed sub-schemas can be added later per model.
    """

    model: ModelName = Field(..., description="Model that produced this result.")
    inference_time_ms: float = Field(
        ...,
        description="Wall-clock time spent inside the model's run() call, in milliseconds.",
    )
    result: Dict[str, Any] = Field(
        default_factory=dict,
        description="Model output — structure varies by model type.",
    )
    metadata: Dict[str, Any] = Field(
        default_factory=dict,
        description="Extra context: input size, device used, model version, etc.",
    )

    model_config = {
        "json_schema_extra": {
            "example": {
                "model": "object-detection",
                "inference_time_ms": 12.4,
                "result": {"detections": [], "elapsed_ms": 12},
                "metadata": {"input_bytes": 48231, "device": "cpu"},
            }
        }
    }
