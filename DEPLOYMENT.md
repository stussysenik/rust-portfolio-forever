# Deployment Guide

> **Complete deployment instructions for production-ready portfolio**

## Quick Start (5 minutes)

```bash
# 1. Clone and enter directory
cd ~/Desktop/rust-portfolio-forever

# 2. Start all services with Docker Compose
docker-compose up -d

# 3. Access the application
# Frontend: http://localhost:8080
# Backend API: http://localhost:3000
# Admin: http://localhost:8080/admin
```

## Architecture Overview

```
┌─────────────────────────────────────────────────────────────┐
│                        NGINX (80/443)                       │
│                    Reverse Proxy + SSL                      │
└───────────────────────┬─────────────────────────────────────┘
                        │
        ┌───────────────┼───────────────┐
        ▼               ▼               ▼
┌──────────────┐ ┌──────────────┐ ┌──────────────┐
│  Frontend    │ │   Backend    │ │   Realtime   │
│  (Leptos)    │ │  (Loco.rs)   │ │   (Elixir)   │
│  Port 8080   │ │   Port 3000  │ │   Port 4000  │
└──────────────┘ └──────────────┘ └──────────────┘
                        │
        ┌───────────────┼───────────────┐
        ▼               ▼               ▼
┌──────────────┐ ┌──────────────┐ ┌──────────────┐
│  PostgreSQL  │ │    Redis     │ │ ML Service   │
│    Port      │ │    Port      │ │  (Python)    │
│    5432      │ │    6379      │ │   Port 8001  │
└──────────────┘ └──────────────┘ └──────────────┘
```

## Environment Setup

### 1. Required Environment Variables

Create `.env` file:

```bash
# Database
DATABASE_URL=postgres://postgres:postgres@localhost:5432/portfolio

# JWT Secret (generate with: openssl rand -base64 32)
JWT_SECRET=your-super-secret-jwt-key-here

# Figma Integration
FIGMA_TOKEN=your-figma-token

# AWS/S3 for media storage (optional)
AWS_ACCESS_KEY_ID=
AWS_SECRET_ACCESS_KEY=
AWS_BUCKET_NAME=
AWS_REGION=us-east-1

# Redis (optional, defaults to in-memory)
REDIS_URL=redis://localhost:6379

# Elixir
SECRET_KEY_BASE=$(openssl rand -base64 48)
```

### 2. Database Setup

```bash
# Run migrations
cd backend
cargo loco db migrate

# Seed initial data
cargo loco db seed
```

### 3. SSL/TLS Certificates

Using Let's Encrypt:

```bash
# Install certbot
brew install certbot  # macOS
sudo apt install certbot  # Ubuntu

# Generate certificates
sudo certbot certonly --standalone -d yourdomain.com

# Copy to nginx
sudo cp /etc/letsencrypt/live/yourdomain.com/fullchain.pem ./certs/
sudo cp /etc/letsencrypt/live/yourdomain.com/privkey.pem ./certs/
```

## Deployment Options

### Option 1: Docker Compose (Recommended)

```bash
# Production build
docker-compose -f docker-compose.yml -f docker-compose.prod.yml up -d

# Scale specific services
docker-compose up -d --scale backend=3

# View logs
docker-compose logs -f backend
```

### Option 2: Kubernetes

```bash
# Apply manifests
kubectl apply -f k8s/

# Check status
kubectl get pods
kubectl get services

# Scale
kubectl scale deployment backend --replicas=5
```

### Option 3: Vercel + Railway (Serverless)

```bash
# Frontend to Vercel
cd frontend
vercel --prod

# Backend to Railway
railway up

# Configure environment variables in dashboard
```

### Option 4: AWS ECS/Fargate

```bash
# Build and push to ECR
aws ecr get-login-password | docker login --username AWS --password-stdin $AWS_ACCOUNT_ID.dkr.ecr.$REGION.amazonaws.com

docker build -t portfolio-backend .
docker tag portfolio-backend:latest $AWS_ACCOUNT_ID.dkr.ecr.$REGION.amazonaws.com/portfolio-backend:latest
docker push $AWS_ACCOUNT_ID.dkr.ecr.$REGION.amazonaws.com/portfolio-backend:latest

# Deploy to ECS
aws ecs update-service --cluster portfolio --service backend --force-new-deployment
```

## CI/CD Pipeline

### GitHub Actions Example

```yaml
# .github/workflows/deploy.yml
name: Deploy

on:
  push:
    branches: [main]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Setup Rust
        uses: dtolnay/rust-action@stable
      
      - name: Run tests
        run: cargo test --all
      
      - name: Check formatting
        run: cargo fmt -- --check

  build:
    needs: test
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      
      - name: Build Docker images
        run: docker-compose build
      
      - name: Push to registry
        run: |
          echo ${{ secrets.DOCKER_PASSWORD }} | docker login -u ${{ secrets.DOCKER_USERNAME }} --password-stdin
          docker-compose push

  deploy:
    needs: build
    runs-on: ubuntu-latest
    steps:
      - name: Deploy to production
        run: |
          ssh ${{ secrets.SSH_USER }}@${{ secrets.SSH_HOST }} '
            cd /var/www/portfolio &&
            docker-compose pull &&
            docker-compose up -d
          '
```

## Monitoring & Observability

### Health Checks

```bash
# Backend health
curl http://localhost:3000/health

# Frontend health
curl http://localhost:8080/health

# Database health
curl http://localhost:3000/health/db
```

### Prometheus Metrics

Backend exposes metrics at `/metrics`:
- `http_requests_total` - Total HTTP requests
- `http_request_duration_seconds` - Request latency
- `db_connections_active` - Active database connections
- `cache_hits_total` - Cache hit rate

### Logging

Structured JSON logging configured:
```bash
# View logs with jq
docker-compose logs backend | jq '.level, .message, .request_id'

# Filter by level
docker-compose logs backend | jq 'select(.level == "ERROR")'
```

### Alerting Rules

```yaml
# alertmanager.yml
groups:
  - name: portfolio
    rules:
      - alert: HighErrorRate
        expr: rate(http_requests_total{status=~"5.."}[5m]) > 0.1
        for: 5m
        labels:
          severity: critical
        annotations:
          summary: "High error rate detected"
```

## Security Checklist

- [ ] Change default JWT secret
- [ ] Enable HTTPS (TLS 1.3)
 [ ] Configure CORS properly
- [ ] Set up rate limiting
- [ ] Enable request logging
- [ ] Configure security headers
- [ ] Run dependency audit: `cargo audit`
- [ ] Set up fail2ban
- [ ] Enable database encryption at rest
- [ ] Configure backup encryption

## Backup & Recovery

### Database Backup

```bash
# Automated daily backup
0 2 * * * pg_dump portfolio | gzip > /backups/portfolio-$(date +%Y%m%d).sql.gz

# Restore from backup
gunzip < /backups/portfolio-20240101.sql.gz | psql portfolio
```

### Media Backup

```bash
# Sync to S3
aws s3 sync ./uploads s3://portfolio-backups/uploads/ --storage-class GLACIER

# Restore
aws s3 sync s3://portfolio-backups/uploads/ ./uploads
```

## Performance Optimization

### Frontend
- Enable Brotli compression
- Lazy load images with blur-up
- Preload critical assets
- Service Worker for caching

### Backend
- Enable connection pooling
- Add Redis caching layer
- Use CDN for static assets
- Optimize database queries

### Database
- Add indexes on frequently queried columns
- Use materialized views for reports
- Partition large tables
- Regular VACUUM and ANALYZE

## Troubleshooting

### Common Issues

1. **Port already in use**
   ```bash
   lsof -i :3000
   kill -9 <PID>
   ```

2. **Database connection failed**
   ```bash
   # Check PostgreSQL is running
   docker-compose ps db
   docker-compose logs db
   ```

3. **Frontend build fails**
   ```bash
   # Clear cache
   cd frontend && trunk clean && trunk build
   ```

4. **WASM module not loading**
   ```bash
   # Check MIME type
   curl -I http://localhost:8080/portfolio-frontend.wasm
   # Should return: content-type: application/wasm
   ```

## Support

For deployment issues:
1. Check logs: `docker-compose logs`
2. Review monitoring dashboard
3. Check GitHub Issues
4. Contact: support@stussysenik.com
