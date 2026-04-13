# realtime-py — Portfolio ML Inference Service

FastAPI sidecar that exposes computer vision model stubs over HTTP.
Runs on **port 8001**.

## Endpoints

| Method | Path       | Description                          |
|--------|------------|--------------------------------------|
| GET    | `/healthz` | Liveness probe → `{"status": "ok"}` |
| POST   | `/infer`   | Run CV inference on an uploaded image |
| GET    | `/docs`    | Swagger UI (auto-generated)          |
| GET    | `/redoc`   | ReDoc API reference                  |

### POST /infer — multipart/form-data

| Field    | Type   | Required | Description                                      |
|----------|--------|----------|--------------------------------------------------|
| `image`  | file   | yes      | JPEG or PNG image                                |
| `model`  | string | yes      | `style-transfer` \| `object-detection` \| `pose-estimation` \| `depth-estimation` |
| `params` | string | no       | JSON string of model-specific options (default `{}`) |

Example with curl:

```bash
curl -X POST http://localhost:8001/infer \
  -F "image=@photo.jpg" \
  -F "model=object-detection" \
  -F 'params={"confidence": 0.6}'
```

## Running locally

```bash
# Install deps (no heavy ML libs required for stubs)
pip install -r requirements.txt

# Start server with hot-reload
uvicorn app.main:app --reload --port 8001
```

## Running tests

```bash
pytest tests/
# or just the health tests
pytest tests/test_health.py -v
```

## Project structure

```
realtime-py/
├── app/
│   ├── main.py             ← FastAPI app + router mounting
│   ├── schemas.py          ← Pydantic request/response models
│   ├── models/             ← CV model stub classes
│   │   ├── style_transfer.py
│   │   ├── object_detection.py
│   │   ├── pose_estimation.py
│   │   └── depth_estimation.py
│   └── routes/
│       ├── health.py       ← GET /healthz
│       └── infer.py        ← POST /infer
└── tests/
    └── test_health.py
```

## Model stubs

All model classes have a `run(image_bytes, params) -> dict` method that
returns deterministic fake data.  Each file contains `TODO` comments with
the real ONNX/PyTorch integration code that replaces the stub.

**Heavy deps that are NOT installed** (see requirements.txt TODOs):
- `torch` / `torchvision` — PyTorch weights
- `onnxruntime` — ONNX runtime for production inference
- `Pillow` / `numpy` — image preprocessing

## Docker (future)

```dockerfile
FROM python:3.11-slim
WORKDIR /app
COPY requirements.txt .
RUN pip install --no-cache-dir -r requirements.txt
COPY . .
CMD ["uvicorn", "app.main:app", "--host", "0.0.0.0", "--port", "8001"]
```
