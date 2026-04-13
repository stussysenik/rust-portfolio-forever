"""
Object Detection model stub.

Real implementation notes
--------------------------
TODO: Load YOLOv8 / RT-DETR / ONNX-exported detector:

    import onnxruntime as ort
    session = ort.InferenceSession("weights/yolov8n.onnx")
    # preprocess: resize to 640×640, normalise 0-1, add batch dim
    outputs = session.run(None, {"images": tensor})
    # postprocess: NMS, threshold, decode boxes

COCO class list has 80 categories; the stub returns empty detections so the
route layer can be tested without a GPU or model weights.
"""

from __future__ import annotations

import time
from typing import Any, Dict, List


class ObjectDetectionModel:
    """
    YOLO-style object detection stub.

    Object detection finds bounding boxes + class labels in an image.
    YOLOv8 from Ultralytics is a popular choice for portfolio demos because:
      - Small models (n/s variants) run on CPU at acceptable speed
      - ONNX export is one command: `yolo export model=yolov8n.pt format=onnx`
      - 80 COCO classes cover common real-world objects

    Box format: [x_center, y_center, width, height] normalised 0-1.
    """

    name = "object-detection"

    def run(self, image_bytes: bytes, params: Dict[str, Any]) -> Dict[str, Any]:
        """
        Run object detection inference.

        Args:
            image_bytes:  Raw image bytes.
            params:       Optional keys:
                            - confidence: float  — minimum confidence threshold (default 0.5)
                            - iou: float         — NMS IoU threshold (default 0.45)

        Returns:
            Dict with a `detections` list.  Each detection has:
              class_name, confidence, bbox [x1, y1, x2, y2] in pixels.

        TODO: Replace with real model inference.
        """
        start = time.perf_counter()
        confidence_threshold = float(params.get("confidence", 0.5))
        # Stub: return empty detection list
        detections: List[Dict[str, Any]] = []
        elapsed = (time.perf_counter() - start) * 1000

        return {
            "detections": detections,
            "confidence_threshold": confidence_threshold,
            "elapsed_ms": round(elapsed, 2),
            "stub": True,
        }
