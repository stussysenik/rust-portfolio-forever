"""
Inference route — POST /infer

FastAPI concepts demonstrated here:
  - UploadFile: streams multipart binary data without loading it all into RAM.
  - Form(): reads a field from multipart/form-data (same request as the file).
  - Literal type: narrows the `model` field to exactly four accepted strings
    and surfaces as an enum in the OpenAPI schema.
  - Depends(): could be used here for auth or rate-limiting middleware.

Multipart note: because the image is sent as multipart/form-data, you cannot
also send a JSON body.  The `params` field is a JSON string in a form field.
"""

from __future__ import annotations

import json
import time

from fastapi import APIRouter, Form, HTTPException, UploadFile
from typing import Literal

from app.models import (
    DepthEstimationModel,
    ObjectDetectionModel,
    PoseEstimationModel,
    StyleTransferModel,
)
from app.schemas import InferenceResult, ModelName

router = APIRouter(tags=["inference"])

# ---------------------------------------------------------------------------
# Instantiate model stubs at module load time.
# In a real service these would be warm-started in the FastAPI lifespan hook
# so the first request doesn't pay the model load cost.
# TODO: replace these stubs with real model loaders backed by ONNX/PyTorch.
# ---------------------------------------------------------------------------
_MODELS: dict = {
    "style-transfer": StyleTransferModel(),
    "object-detection": ObjectDetectionModel(),
    "pose-estimation": PoseEstimationModel(),
    "depth-estimation": DepthEstimationModel(),
}


@router.post("/infer", response_model=InferenceResult, summary="Run CV inference")
async def infer(
    image: UploadFile,
    model: Literal[
        "style-transfer",
        "object-detection",
        "pose-estimation",
        "depth-estimation",
    ] = Form(..., description="Which model to run."),
    params: str = Form(default="{}", description="JSON-encoded model parameters."),
) -> InferenceResult:
    """
    Run computer vision inference on an uploaded image.

    **Request** — multipart/form-data:
    | Field   | Type       | Description                              |
    |---------|------------|------------------------------------------|
    | image   | file       | JPEG or PNG image                        |
    | model   | string     | One of the four supported model names    |
    | params  | string     | JSON object with model-specific options  |

    **Response** — InferenceResult JSON:
    - `model`: echoed model name
    - `inference_time_ms`: wall-clock time inside model.run()
    - `result`: model-specific output dict (stub returns minimal data)
    - `metadata`: image size, service version, etc.

    Model stubs return deterministic fake data.  Wire in real models by
    replacing the stub classes in `app/models/`.
    """
    # Parse params JSON string
    try:
        params_dict: dict = json.loads(params)
    except json.JSONDecodeError as exc:
        raise HTTPException(
            status_code=422,
            detail=f"Invalid JSON in `params` field: {exc}",
        )

    # Read image bytes
    image_bytes = await image.read()
    if not image_bytes:
        raise HTTPException(status_code=422, detail="Uploaded image file is empty.")

    # Dispatch to the appropriate model stub
    model_instance = _MODELS[model]

    t0 = time.perf_counter()
    result = model_instance.run(image_bytes, params_dict)
    inference_time_ms = (time.perf_counter() - t0) * 1000

    return InferenceResult(
        model=model,  # type: ignore[arg-type]
        inference_time_ms=round(inference_time_ms, 3),
        result=result,
        metadata={
            "input_bytes": len(image_bytes),
            "content_type": image.content_type,
            "filename": image.filename,
            "service_version": "0.1.0",
        },
    )
