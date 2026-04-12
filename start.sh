#!/bin/bash
# Quick start script for portfolio development

set -e

echo "🚀 Starting Portfolio Development Environment"
echo "=============================================="

# Check dependencies
check_dependency() {
    if ! command -v $1 &> /dev/null; then
        echo "❌ $1 is not installed"
        return 1
    fi
    echo "✅ $1 found"
}

echo ""
echo "Checking dependencies..."
check_dependency docker || exit 1
check_dependency docker-compose || exit 1

# Start services
echo ""
echo "Starting services with Docker Compose..."
docker-compose up -d

echo ""
echo "⏳ Waiting for services to be ready..."
sleep 5

# Health checks
echo ""
echo "Health checks:"

check_service() {
    local name=$1
    local url=$2
    if curl -s "$url" > /dev/null; then
        echo "✅ $name is healthy"
        return 0
    else
        echo "⏳ $name is starting..."
        return 1
    fi
}

# Wait for services
for i in {1..30}; do
    all_healthy=true
    
    check_service "Backend" "http://localhost:3000/health" || all_healthy=false
    check_service "Frontend" "http://localhost:8080" || all_healthy=false
    check_service "ML Service" "http://localhost:8001/health" || all_healthy=false
    
    if [ "$all_healthy" = true ]; then
        break
    fi
    
    sleep 2
done

echo ""
echo "=============================================="
echo "🎉 Portfolio is running!"
echo ""
echo "Services:"
echo "  🌐 Frontend:     http://localhost:8080"
echo "  🔌 Backend API:  http://localhost:3000"
echo "  🤖 ML Service:   http://localhost:8001"
echo "  ⚡ Realtime:     http://localhost:4000"
echo ""
echo "Admin:"
echo "  http://localhost:8080/admin"
echo ""
echo "Commands:"
echo "  View logs:   docker-compose logs -f"
echo "  Stop:        docker-compose down"
echo "  Restart:     docker-compose restart"
echo ""
echo "=============================================="
