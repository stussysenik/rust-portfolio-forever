# Model stubs — real PyTorch/ONNX models go here.
# TODO: replace each stub class with a real model loader once weights are available.
from .style_transfer import StyleTransferModel
from .object_detection import ObjectDetectionModel
from .pose_estimation import PoseEstimationModel
from .depth_estimation import DepthEstimationModel

__all__ = [
    "StyleTransferModel",
    "ObjectDetectionModel",
    "PoseEstimationModel",
    "DepthEstimationModel",
]
