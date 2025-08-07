#!/bin/bash
# Deploy Agentic Organization across Pi cluster

set -e

# Configuration
PI1_HOST="pi1.tailnet"
PI2_HOST="pi2.tailnet"
PI3_HOST="pi3.tailnet"
PI4_HOST="pi4.tailnet"
GPU_HOST="gpu-host.tailnet"

POSTGRES_PASSWORD=${POSTGRES_PASSWORD:-$(openssl rand -base64 32)}
GRAFANA_PASSWORD=${GRAFANA_PASSWORD:-$(openssl rand -base64 16)}

echo "🚀 Deploying Agentic Organization Cluster"
echo "=========================================="

# Test connectivity
echo "🔍 Testing cluster connectivity..."
for host in $PI1_HOST $PI2_HOST $PI3_HOST $PI4_HOST $GPU_HOST; do
    if ping -c 1 $host > /dev/null 2>&1; then
        echo "✅ $host reachable"
    else
        echo "❌ $host unreachable"
        exit 1
    fi
done

# Create shared storage
echo "📁 Setting up shared storage..."
ssh $PI1_HOST "sudo mkdir -p /mnt/shared-storage/{backups,logs,ssl,models}"
ssh $PI1_HOST "sudo chown -R \$USER:docker /mnt/shared-storage"

# Deploy services in order
echo "🗄️ Deploying database services (Pi1)..."
scp infrastructure/cluster/pi1-services.yml $PI1_HOST:/tmp/
ssh $PI1_HOST "cd /tmp && POSTGRES_PASSWORD='$POSTGRES_PASSWORD' docker-compose -f pi1-services.yml up -d"

echo "⏳ Waiting for database to be ready..."
sleep 30

echo "🤖 Deploying GPU services..."
scp infrastructure/cluster/gpu-host.yml $GPU_HOST:/tmp/
scp scripts/pull-models.sh $GPU_HOST:/tmp/scripts/
ssh $GPU_HOST "cd /tmp && docker-compose -f gpu-host.yml up -d"

echo "⏳ Waiting for GPU services and model loading..."
sleep 60

echo "🖥️ Deploying application services (Pi2)..."
scp infrastructure/cluster/pi2-app.yml $PI2_HOST:/tmp/
ssh $PI2_HOST "cd /tmp && POSTGRES_PASSWORD='$POSTGRES_PASSWORD' docker-compose -f pi2-app.yml up -d"
ssh $PI2_HOST "cd /tmp && POSTGRES_PASSWORD='$POSTGRES_PASSWORD' docker-compose -f pi2-app.yml up -d"

echo "🔍 Verifying deployment..."
sleep 30

# Health checks
echo "🏥 Running health checks..."
check_service() {
    local host=$1
    local port=$2
    local service=$3
    
    if curl -f http://$host:$port/health > /dev/null 2>&1 || curl -f http://$host:$port > /dev/null 2>&1; then
        echo "✅ $service ($host:$port) healthy"
    else
        echo "❌ $service ($host:$port) unhealthy"
        return 1
    fi
}

check_service $PI1_HOST 5432 "PostgreSQL"
check_service $PI2_HOST 8080 "Agentic App"
check_service $GPU_HOST 11434 "Ollama GPU"

echo ""
echo "🎉 Cluster Deployment Complete!"
echo "==============================="
echo ""
echo "📊 Access Points:"
echo "• Main App:     http://$PI2_HOST"
echo "• GPU LLM:      http://$GPU_HOST:11434"
echo ""
echo "🔐 Credentials:"
echo "• PostgreSQL:   agentic/$POSTGRES_PASSWORD"
echo ""
echo "🏠 Your distributed FIRE planning AI is ready!"

# Save credentials
cat > cluster-credentials.txt << EOF
Agentic Organization Cluster Credentials
Generated: $(date)

PostgreSQL: agentic/$POSTGRES_PASSWORD

Access Points:
- Main App: http://$PI2_HOST
- GPU LLM: http://$GPU_HOST:11434
EOF

echo "💾 Credentials saved to cluster-credentials.txt"
