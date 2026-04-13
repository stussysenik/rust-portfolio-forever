"""
Pose Estimation model stub.

Real implementation notes
--------------------------
TODO: Load MediaPipe BlazePose or OpenPose ONNX weights:

    import onnxruntime as ort
    session = ort.InferenceSession("weights/blazepose_full.onnx")
    outputs = session.run(None, {"input": image_tensor})
    # outputs[0]: landmark coords [33, 4] (x, y, z, visibility)

BlazePose detects 33 body landmarks covering the full body including face,
hands, and feet.  Coordinates are normalised 0-1 relative to the input image.
"""

from __future__ import annotations

import time
from typing import Any, Dict, List


# MediaPipe BlazePose landmark names in order (indices 0-32)
LANDMARK_NAMES = [
    "nose", "left_eye_inner", "left_eye", "left_eye_outer",
    "right_eye_inner", "right_eye", "right_eye_outer",
    "left_ear", "right_ear", "mouth_left", "mouth_right",
    "left_shoulder", "right_shoulder", "left_elbow", "right_elbow",
    "left_wrist", "right_wrist", "left_pinky", "right_pinky",
    "left_index", "right_index", "left_thumb", "right_thumb",
    "left_hip", "right_hip", "left_knee", "right_knee",
    "left_ankle", "right_ankle", "left_heel", "right_heel",
    "left_foot_index", "right_foot_index",
]


class PoseEstimationModel:
    """
    BlazePose-style pose estimation stub.

    Pose estimation predicts skeleton keypoints from a single RGB image.
    Key design choices for a portfolio demo:
      - Run on CPU with BlazePose Lite (~3 MB ONNX) for browser-friendly latency
      - Normalise coordinates so they're resolution-independent
      - Return visibility scores so the UI can hide occluded joints

    The stub returns zeroed landmarks so the HTTP contract can be validated
    without loading weights.
    """

    name = "pose-estimation"

    def run(self, image_bytes: bytes, params: Dict[str, Any]) -> Dict[str, Any]:
        """
        Run pose estimation inference.

        Args:
            image_bytes: Raw image bytes.
            params:      Optional keys:
                           - model_complexity: int 0-2 (0=lite, 1=full, 2=heavy)
                           - min_detection_confidence: float

        Returns:
            Dict with `landmarks` list — one entry per of 33 keypoints.
            Each landmark: {name, x, y, z, visibility}.

        TODO: Replace with real BlazePose/ONNX inference.
        """
        start = time.perf_counter()
        # Stub: return zero-value landmarks
        landmarks: List[Dict[str, Any]] = [
            {"name": name, "x": 0.0, "y": 0.0, "z": 0.0, "visibility": 0.0}
            for name in LANDMARK_NAMES
        ]
        elapsed = (time.perf_counter() - start) * 1000

        return {
            "landmarks": landmarks,
            "num_keypoints": len(landmarks),
            "elapsed_ms": round(elapsed, 2),
            "stub": True,
        }
