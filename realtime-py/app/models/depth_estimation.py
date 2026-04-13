"""
Depth Estimation model stub.

Real implementation notes
--------------------------
TODO: Load MiDaS or Depth-Anything ONNX weights:

    import onnxruntime as ort
    import numpy as np
    session = ort.InferenceSession("weights/midas_v21_small.onnx")
    # input: float32 [1, 3, 256, 256] normalised with ImageNet mean/std
    depth_map = session.run(None, {"input": tensor})[0]
    # depth_map: float32 [1, 256, 256] — higher values = closer to camera

MiDaS produces relative depth (not metric).  For metric depth, DPT-Hybrid
or ZoeDepth can be used but require more GPU memory.
"""

from __future__ import annotations

import time
from typing import Any, Dict


class DepthEstimationModel:
    """
    MiDaS-style monocular depth estimation stub.

    Depth estimation infers a per-pixel depth map from a single RGB image.
    Applications in a portfolio:
      - 3-D parallax effects in the browser
      - Layered animation where foreground elements move faster
      - Point-cloud visualisation via Three.js

    The depth map is represented here as a flat list of normalised floats
    (0 = far, 1 = near).  Real output would be W×H.

    The stub returns an empty map so the HTTP contract can be validated.
    """

    name = "depth-estimation"

    def run(self, image_bytes: bytes, params: Dict[str, Any]) -> Dict[str, Any]:
        """
        Run depth estimation inference.

        Args:
            image_bytes: Raw image bytes.
            params:      Optional keys:
                           - output_size: [width, height] for the depth map
                           - model_variant: str  e.g. "midas_small", "dpt_hybrid"

        Returns:
            Dict with:
              - depth_map: list[float]  — flattened W×H normalised depth values
              - width, height: dimensions of the map
              - output_url: None (TODO: encode as greyscale PNG and upload)

        TODO: Replace with real MiDaS/ONNX inference.
        """
        start = time.perf_counter()
        width = int(params.get("width", 256))
        height = int(params.get("height", 256))
        # Stub: return a flat zero depth map
        depth_map = [0.0] * (width * height)
        elapsed = (time.perf_counter() - start) * 1000

        return {
            "depth_map": depth_map,
            "width": width,
            "height": height,
            "output_url": None,  # TODO: encode as greyscale PNG, upload to storage
            "elapsed_ms": round(elapsed, 2),
            "stub": True,
        }
