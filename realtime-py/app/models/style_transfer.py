"""
Style Transfer model stub.

Real implementation notes
--------------------------
TODO: Load a pre-trained VGG-19 / AdaIN / fast-neural-style ONNX checkpoint:

    import onnxruntime as ort  # pip install onnxruntime
    session = ort.InferenceSession("weights/style_transfer.onnx")
    outputs = session.run(None, {"input": image_array})

Or with PyTorch:

    import torch
    model = torch.jit.load("weights/style_transfer.pt")
    model.eval()

Until weights are available this class returns a deterministic fake result so
the HTTP layer and integration tests can be verified end-to-end.
"""

from __future__ import annotations

import time
from typing import Any, Dict


class StyleTransferModel:
    """
    Neural style transfer stub.

    Artistic style transfer rewrites an image's texture while preserving
    its content structure (edges, shapes).  Common approaches:
      - Gatys et al. (2015): optimisation-based, slow but high quality
      - Johnson et al. (2016): feed-forward net, real-time capable
      - AdaIN (Huang & Belongie, 2017): arbitrary styles at inference time

    This stub skips the heavy model load and returns a fake response.
    """

    name = "style-transfer"

    def run(self, image_bytes: bytes, params: Dict[str, Any]) -> Dict[str, Any]:
        """
        Run style transfer inference.

        Args:
            image_bytes: Raw bytes of the uploaded image (JPEG/PNG).
            params:      Dict parsed from the `params` form field.
                         Expected keys (all optional):
                           - style: str  — named style preset, e.g. "starry-night"
                           - strength: float — blending factor 0–1

        Returns:
            Dict with stub output.  Real impl would return a base64-encoded
            PNG or a cloud-storage URL.

        TODO: Replace body with real ONNX/PyTorch inference.
        """
        start = time.perf_counter()
        # --- stub work ---
        style = params.get("style", "starry-night")
        strength = float(params.get("strength", 0.75))
        # -----------------
        elapsed = (time.perf_counter() - start) * 1000

        return {
            "style_applied": style,
            "strength": strength,
            "output_url": None,  # TODO: upload result to object storage
            "elapsed_ms": round(elapsed, 2),
            "stub": True,
        }
