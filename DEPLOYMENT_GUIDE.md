# 🚀 Comprehensive Deployment Guide - All Methods Consolidated

> **Complete deployment documentation covering all methods for the Agentic Rust Financial Intelligence System across different environments and platforms.**

## 🎯 Deployment Overview

This consolidated guide covers all deployment methods for the Agentic Rust Financial Intelligence System across different environments and platforms.

The Agentic Rust system supports multiple deployment configurations, each optimized for different use cases:

1. **Single Machine** - Local development and personal use  
2. **Raspberry Pi Cluster** - Distributed ARM64 deployment with GPU host
3. **Cloud Deployment** - Scalable cloud-native deployment (AWS, Docker Swarm)
4. **Hybrid Configuration** - Mixed local and cloud resources

### 🐳 Universal Setup Script

**Main Entry Point**: `./scripts/setup.sh` - Universal environment setup script

#### Features
- **Auto-detection**: Automatically detects environment (Windows/WSL vs Raspberry Pi)
- **Smart Configuration**: Applies environment-specific optimizations
- **Unified Interface**: Same commands work across all platforms

#### Basic Usage
```bash
# Auto-detect environment and show options
./scripts/setup.sh

# Start all services (auto-detects environment)
./scripts/setup.sh up

# Build Docker images
./scripts/setup.sh build

# View live logs
./scripts/setup.sh logs

# Stop all services
./scripts/setup.sh down

# Restart services
./scripts/setup.sh restart

# Show service status
./scripts/setup.sh status
```

#### Environment Detection Logic
**Development Environment** (Windows/WSL):
- Exposes ports for debugging
- Enables debug logging
- Generous resource allocation
- Development-optimized containers

**Production Environment** (Raspberry Pi):
- ARM64 optimized containers
- Resource-constrained configurations
- Production logging levels
- Security hardening

## 📋 Prerequisites

### Common Requirements

```yaml
Required Software:
  - Docker Engine 24.0+
  - Docker Compose 2.20+
  - Git 2.30+
  - Rust 1.70+ (for building from source)

Recommended Hardware:
  - CPU: 4+ cores
  - RAM: 8GB+ (16GB recommended)
  - Storage: 50GB+ available space
  - Network: Stable internet connection

Operating Systems:
  - Linux (Ubuntu 20.04+, Debian 11+, RHEL 8+)
  - macOS 12+
  - Windows 10/11 with WSL2
```

### Environment-Specific Requirements

#### Single Machine
```yaml
Minimum Specs:
  - CPU: 4 cores / 8 threads
  - RAM: 8GB
  - Storage: 50GB SSD
  - Network: Broadband internet

Recommended Specs:
  - CPU: 8 cores / 16 threads  
  - RAM: 16GB
  - Storage: 100GB NVMe SSD
  - GPU: Optional, for LLM acceleration
```

#### Pi Cluster
```yaml
Per Raspberry Pi:
  - Model: Raspberry Pi 4 (8GB) or Pi 5
  - Storage: 64GB+ MicroSD Class 10
  - Network: Ethernet connection preferred
  - Power: Official Pi power supply

GPU Host (Optional):
  - CPU: Intel/AMD x86_64
  - RAM: 16GB+
  - GPU: NVIDIA with 8GB+ VRAM
  - Storage: 100GB+ SSD
```

## 🏠 Single Machine Deployment

### Quick Start

```bash
# Clone the repository
git clone <repository-url>
cd agentic-rust

# Run complete setup
./scripts/run-complete-setup.sh

# Verify deployment
docker-compose ps
curl http://localhost:8080/health
```

### Detailed Setup Process

#### 1. System Preparation

```bash
# Update system packages
sudo apt update && sudo apt upgrade -y

# Install Docker
curl -fsSL https://get.docker.com -o get-docker.sh
sudo sh get-docker.sh
sudo usermod -aG docker $USER
newgrp docker

# Install Docker Compose
sudo curl -L "https://github.com/docker/compose/releases/latest/download/docker-compose-$(uname -s)-$(uname -m)" -o /usr/local/bin/docker-compose
sudo chmod +x /usr/local/bin/docker-compose

# Install Rust (if building from source)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env
```

#### 2. Project Setup

```bash
# Clone repository
git clone <repository-url> agentic-rust
cd agentic-rust

# Create private directory with personal configuration
./scripts/setup-private.sh

# Build Rust applications
cargo build --release

# Verify private directory setup
./scripts/test/test-private.sh
```

#### 3. Database Setup

```bash
# Build custom PostgreSQL image with pgvector
docker build -f infrastructure/docker/postgres-pgvector.Dockerfile -t agentic-postgres:latest .

# Initialize database with schema and private data
./scripts/database/install.sh
```

#### 4. Service Deployment

```bash
# Start all services
docker-compose up -d

# Verify services are running
docker-compose ps
docker-compose logs --tail=50

# Check service health
curl http://localhost:8080/health
curl http://localhost:11434/api/version
```

#### 5. Integration Setup

```bash
# Configure Claude Desktop (if using)
cp private/configurations/claude_desktop/claude_desktop_config.json ~/.config/claude-desktop/

# Test MCP integration
./scripts/test/test-mcp.sh

# Verify end-to-end functionality
./scripts/test/test-api.sh
```

### Docker Compose Configuration

```yaml
# docker-compose.yml
version: '3.8'

services:
  postgres:
    build:
      context: .
      dockerfile: infrastructure/docker/postgres-pgvector.Dockerfile
    environment:
      POSTGRES_DB: agentic_ai
      POSTGRES_USER: agentic_user
      POSTGRES_PASSWORD: secure_password
      PGDATA: /var/lib/postgresql/data/pgdata
    volumes:
      - postgres_data:/var/lib/postgresql/data
      - ./private/data/database_backups:/backups
    ports:
      - "5432:5432"
    healthcheck:
      test: ["CMD-SHELL", "pg_isready -U agentic_user -d agentic_ai"]
      interval: 30s
      timeout: 10s
      retries: 3

  ollama:
    image: ollama/ollama:latest
    volumes:
      - ollama_data:/root/.ollama
    ports:
      - "11434:11434"
    environment:
      - OLLAMA_KEEP_ALIVE=24h
      - OLLAMA_MAX_LOADED_MODELS=3
    deploy:
      resources:
        reservations:
          devices:
            - driver: nvidia
              count: 1
              capabilities: [gpu]
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:11434/api/version"]
      interval: 30s
      timeout: 10s
      retries: 3

  api-server:
    build:
      context: .
      dockerfile: Dockerfile
      target: api-server
    environment:
      - RUST_LOG=agentic_api_server=info
      - DATABASE_URL=postgresql://agentic_user:secure_password@postgres:5432/agentic_ai
      - OLLAMA_BASE_URL=http://ollama:11434
      - PRIVATE_CONFIG_PATH=/app/private
    volumes:
      - ./private:/app/private:ro
    ports:
      - "8080:8080"
    depends_on:
      postgres:
        condition: service_healthy
      ollama:
        condition: service_healthy
    healthcheck:
      test: ["CMD", "curl", "-f", "http://localhost:8080/health"]
      interval: 30s
      timeout: 10s
      retries: 3

  mcp-server:
    build:
      context: .
      dockerfile: Dockerfile
      target: mcp-server
    environment:
      - RUST_LOG=agentic_mcp_server=info
      - DATABASE_URL=postgresql://agentic_user:secure_password@postgres:5432/agentic_ai
      - OLLAMA_BASE_URL=http://ollama:11434
      - PRIVATE_CONFIG_PATH=/app/private
    volumes:
      - ./private:/app/private:ro
    depends_on:
      postgres:
        condition: service_healthy
      ollama:
        condition: service_healthy

volumes:
  postgres_data:
  ollama_data:

networks:
  default:
    driver: bridge
```

### Environment Configuration

```bash
# .env file for Docker Compose
POSTGRES_DB=agentic_ai
POSTGRES_USER=agentic_user
POSTGRES_PASSWORD=secure_password_change_me

# LLM Configuration
OLLAMA_BASE_URL=http://ollama:11434
DEFAULT_MODEL=llama2:13b

# Application Configuration
RUST_LOG=info
PRIVATE_CONFIG_PATH=/app/private
API_RATE_LIMIT=100

# Security
JWT_SECRET=generate_secure_jwt_secret
ENCRYPTION_KEY=generate_secure_encryption_key
```

## 🏗️ Raspberry Pi Cluster Deployment

```mermaid
graph TB
    subgraph "Pi Cluster Network"
        PI1[Pi1: Control Plane<br/>API Server, Database]
        PI2[Pi2: Compute Node<br/>Orchestrator, Departments]
        PI3[Pi3: Support Services<br/>Backup, Monitoring]
    end

    subgraph "GPU Host (Optional)"
        GPU[x86_64 Server<br/>Ollama GPU Service]
    end

    subgraph "External Access"
        USER[User Devices<br/>Claude Desktop, Web]
        INTERNET[Internet<br/>External APIs]
    end

    TAILSCALE[Tailscale VPN<br/>Secure Networking]

    PI1 <--> TAILSCALE
    PI2 <--> TAILSCALE
    PI3 <--> TAILSCALE
    GPU <--> TAILSCALE
    USER <--> TAILSCALE
    TAILSCALE <--> INTERNET

    %% Styling
    classDef pi fill:#4caf50
    classDef gpu fill:#ffeb3b
    classDef external fill:#2196f3
    classDef network fill:#9c27b0

    class PI1,PI2,PI3 pi
    class GPU gpu
    class USER,INTERNET external
    class TAILSCALE network
```

### Pi Cluster Setup

#### 1. Prepare Raspberry Pis

```bash
# On each Pi, update system
sudo apt update && sudo apt upgrade -y

# Install Docker
curl -fsSL https://get.docker.com -o get-docker.sh
sudo sh get-docker.sh
sudo usermod -aG docker pi

# Install Docker Compose
sudo pip3 install docker-compose

# Install additional tools
sudo apt install -y git curl wget htop
```

#### 2. Configure Tailscale Networking

```bash
# Install Tailscale on all nodes
curl -fsSL https://tailscale.com/install.sh | sh

# Authenticate each node
sudo tailscale up

# Configure hostname resolution
echo "$(tailscale ip -4) pi1.tailnet" | sudo tee -a /etc/hosts
echo "$(tailscale ip -4) pi2.tailnet" | sudo tee -a /etc/hosts
echo "$(tailscale ip -4) pi3.tailnet" | sudo tee -a /etc/hosts
```

#### 3. Deploy with Kubernetes (Optional)

```yaml
# infrastructure/helm/agentic-org/values-pi-cluster.yaml
replicaCount: 3

image:
  repository: your-registry/agentic-rust
  tag: "arm64-latest"
  pullPolicy: IfNotPresent

service:
  type: LoadBalancer
  port: 8080

ingress:
  enabled: true
  annotations:
    kubernetes.io/ingress.class: nginx
  hosts:
    - host: agentic-ai.local
      paths: ["/"]

persistence:
  enabled: true
  storageClass: "local-path"
  size: 20Gi

nodeSelector:
  kubernetes.io/arch: arm64

tolerations:
  - key: node.kubernetes.io/arch
    operator: Equal
    value: arm64
    effect: NoSchedule

resources:
  limits:
    memory: 2Gi
    cpu: 1000m
  requests:
    memory: 1Gi
    cpu: 500m

postgresql:
  enabled: true
  architecture: standalone
  auth:
    postgresPassword: "secure_password"
    database: "agentic_ai"
  primary:
    nodeSelector:
      kubernetes.io/hostname: pi1
    persistence:
      size: 20Gi
```

#### 4. Deploy Services

```bash
# Deploy to Pi cluster
./scripts/cluster/deploy-cluster.sh

# Verify deployment
kubectl get pods -n agentic-system
kubectl get services -n agentic-system

# Test cluster functionality
./scripts/cluster/test-cluster.sh
```

### Load Balancing Configuration

```yaml
# nginx.conf for load balancing
upstream agentic_backend {
    least_conn;
    server pi1.tailnet:8080 weight=3;
    server pi2.tailnet:8080 weight=2;
    server pi3.tailnet:8080 weight=1;
    server gpu-host.tailnet:8080 weight=5 backup;
}

server {
    listen 80;
    server_name agentic-ai.local;

    location / {
        proxy_pass http://agentic_backend;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        
        # Health checks
        proxy_next_upstream error timeout invalid_header http_500 http_502 http_503;
        proxy_connect_timeout 30s;
        proxy_send_timeout 30s;
        proxy_read_timeout 30s;
    }

    location /health {
        access_log off;
        proxy_pass http://agentic_backend/health;
    }
}
```

## ☁️ Cloud Deployment

### AWS Deployment

```yaml
# infrastructure/aws/cloudformation-template.yml
AWSTemplateFormatVersion: '2010-09-09'
Description: 'Agentic Rust Financial AI - AWS Deployment'

Parameters:
  InstanceType:
    Type: String
    Default: t3.large
    AllowedValues: [t3.medium, t3.large, t3.xlarge, c5.large, c5.xlarge]
  
  KeyPairName:
    Type: String
    Description: EC2 Key Pair for SSH access

Resources:
  VPC:
    Type: AWS::EC2::VPC
    Properties:
      CidrBlock: 10.0.0.0/16
      EnableDnsHostnames: true
      EnableDnsSupport: true
      Tags:
        - Key: Name
          Value: AgenticAI-VPC

  PublicSubnet:
    Type: AWS::EC2::Subnet
    Properties:
      VpcId: !Ref VPC
      CidrBlock: 10.0.1.0/24
      AvailabilityZone: !Select [0, !GetAZs '']
      MapPublicIpOnLaunch: true

  PrivateSubnet:
    Type: AWS::EC2::Subnet
    Properties:
      VpcId: !Ref VPC
      CidrBlock: 10.0.2.0/24
      AvailabilityZone: !Select [1, !GetAZs '']

  SecurityGroup:
    Type: AWS::EC2::SecurityGroup
    Properties:
      GroupDescription: Security group for Agentic AI
      VpcId: !Ref VPC
      SecurityGroupIngress:
        - IpProtocol: tcp
          FromPort: 22
          ToPort: 22
          CidrIp: 0.0.0.0/0
        - IpProtocol: tcp
          FromPort: 8080
          ToPort: 8080
          CidrIp: 0.0.0.0/0
        - IpProtocol: tcp
          FromPort: 443
          ToPort: 443
          CidrIp: 0.0.0.0/0

  EC2Instance:
    Type: AWS::EC2::Instance
    Properties:
      ImageId: ami-0c55b159cbfafe1d0  # Amazon Linux 2
      InstanceType: !Ref InstanceType
      KeyName: !Ref KeyPairName
      SecurityGroupIds:
        - !Ref SecurityGroup
      SubnetId: !Ref PublicSubnet
      UserData:
        Fn::Base64: !Sub |
          #!/bin/bash
          yum update -y
          yum install -y docker
          service docker start
          usermod -a -G docker ec2-user
          
          # Install Docker Compose
          curl -L "https://github.com/docker/compose/releases/latest/download/docker-compose-$(uname -s)-$(uname -m)" -o /usr/local/bin/docker-compose
          chmod +x /usr/local/bin/docker-compose
          
          # Clone and setup application
          cd /home/ec2-user
          git clone <repository-url> agentic-rust
          cd agentic-rust
          ./scripts/setup-aws.sh

  RDSInstance:
    Type: AWS::RDS::DBInstance
    Properties:
      DBInstanceIdentifier: agentic-ai-db
      DBInstanceClass: db.t3.micro
      Engine: postgres
      EngineVersion: '15.4'
      AllocatedStorage: '20'
      DBName: agentic_ai
      MasterUsername: agentic_user
      MasterUserPassword: !Ref DBPassword
      VPCSecurityGroups:
        - !Ref DatabaseSecurityGroup
      DBSubnetGroupName: !Ref DBSubnetGroup

Outputs:
  InstanceIP:
    Description: Public IP of the EC2 instance
    Value: !GetAtt EC2Instance.PublicIp
  
  DatabaseEndpoint:
    Description: RDS instance endpoint
    Value: !GetAtt RDSInstance.Endpoint.Address
```

### Docker Swarm Deployment

```yaml
# docker-stack.yml
version: '3.8'

services:
  postgres:
    image: your-registry/agentic-postgres:latest
    deploy:
      replicas: 1
      placement:
        constraints:
          - node.labels.storage == primary
    environment:
      POSTGRES_DB: agentic_ai
      POSTGRES_USER: agentic_user
      POSTGRES_PASSWORD_FILE: /run/secrets/db_password
    secrets:
      - db_password
    volumes:
      - postgres_data:/var/lib/postgresql/data
    networks:
      - agentic_network

  ollama:
    image: ollama/ollama:latest
    deploy:
      replicas: 1
      placement:
        constraints:
          - node.labels.gpu == true
      resources:
        reservations:
          generic_resources:
            - discrete_resource_spec:
                kind: 'gpu'
                value: 1
    volumes:
      - ollama_data:/root/.ollama
    networks:
      - agentic_network

  api-server:
    image: your-registry/agentic-api-server:latest
    deploy:
      replicas: 3
      update_config:
        parallelism: 1
        delay: 10s
      restart_policy:
        condition: on-failure
        delay: 5s
        max_attempts: 3
    environment:
      DATABASE_URL: postgresql://agentic_user:password@postgres:5432/agentic_ai
      OLLAMA_BASE_URL: http://ollama:11434
    secrets:
      - source: private_config
        target: /app/private
    networks:
      - agentic_network
    ports:
      - "8080:8080"

secrets:
  db_password:
    external: true
  private_config:
    external: true

volumes:
  postgres_data:
  ollama_data:

networks:
  agentic_network:
    driver: overlay
    attachable: true
```

## 🔧 Configuration Management

### Environment-Specific Configurations

#### Development Environment

```toml
# config/development.toml
[server]
host = "127.0.0.1"
port = 8080
workers = 2

[database]
url = "postgresql://agentic_user:password@localhost:5432/agentic_ai_dev"
max_connections = 10
timeout_seconds = 30

[llm_service]
base_url = "http://localhost:11434"
default_model = "llama2:7b"
timeout_seconds = 120
max_concurrent_requests = 2

[logging]
level = "debug"
format = "pretty"
```

#### Production Environment

```toml
# config/production.toml
[server]
host = "0.0.0.0"
port = 8080
workers = 8

[database]
url = "postgresql://agentic_user:secure_password@postgres:5432/agentic_ai"
max_connections = 50
timeout_seconds = 60
ssl_mode = "require"

[llm_service]
base_url = "http://ollama:11434"
default_model = "llama2:13b"
timeout_seconds = 300
max_concurrent_requests = 10

[logging]
level = "info"
format = "json"

[security]
rate_limit_per_minute = 100
api_key_required = true
cors_enabled = false
```

### Secrets Management

```bash
# Using Docker secrets
echo "secure_db_password" | docker secret create db_password -
echo "jwt_secret_key_here" | docker secret create jwt_secret -

# Using Kubernetes secrets
kubectl create secret generic agentic-secrets \
  --from-literal=db_password=secure_password \
  --from-literal=jwt_secret=jwt_secret_key \
  --from-file=private_config=./private/
```

## 📊 Monitoring & Observability

### Health Checks

```yaml
# health-check-config.yml
health_checks:
  database:
    query: "SELECT 1"
    timeout: 5s
    interval: 30s
  
  llm_service:
    endpoint: "http://ollama:11434/api/version"
    timeout: 10s
    interval: 60s
  
  departments:
    endpoints:
      - "http://localhost:8080/departments/statistics/health"
      - "http://localhost:8080/departments/research/health"
      - "http://localhost:8080/departments/operations/health"
    timeout: 15s
    interval: 120s

alerting:
  email:
    smtp_server: "smtp.gmail.com:587"
    from: "alerts@yourdomain.com"
    to: ["admin@yourdomain.com"]
  
  slack:
    webhook_url: "https://hooks.slack.com/services/..."
    channel: "#agentic-alerts"
```

### Metrics Collection

```rust
// Example metrics in Rust code
use prometheus::{Counter, Histogram, register_counter, register_histogram};

lazy_static! {
    static ref REQUEST_COUNTER: Counter = register_counter!(
        "agentic_requests_total",
        "Total number of requests processed"
    ).unwrap();
    
    static ref REQUEST_DURATION: Histogram = register_histogram!(
        "agentic_request_duration_seconds",
        "Request duration in seconds"
    ).unwrap();
    
    static ref FIRE_CALCULATIONS: Counter = register_counter!(
        "agentic_fire_calculations_total",
        "Total number of FIRE calculations performed"
    ).unwrap();
}
```

### Log Management

```yaml
# logging-config.yml
logging:
  level: info
  format: json
  
  outputs:
    - type: file
      path: /var/log/agentic/app.log
      rotation:
        max_size: 100MB
        max_files: 10
    
    - type: elasticsearch
      hosts: ["elasticsearch:9200"]
      index: agentic-logs
    
    - type: stdout
      format: pretty  # for development

  fields:
    service: agentic-ai
    version: "1.0.0"
    environment: production
```

## 🔄 Backup & Recovery

### Automated Backup Strategy

```bash
#!/bin/bash
# backup-strategy.sh

# Daily database backup
./scripts/database/backup.sh --type daily --retention 7

# Weekly full backup including private data
./scripts/database/backup.sh --type weekly --retention 4 --include-private

# Monthly archive backup
./scripts/database/backup.sh --type monthly --retention 12 --compress

# Backup to remote storage
./scripts/backup/sync-to-s3.sh --bucket agentic-backups
```

### Disaster Recovery Plan

```mermaid
flowchart TD
    INCIDENT[Incident Detected] --> ASSESS{Assess Severity}
    
    ASSESS -->|Minor| MINOR_RECOVERY[Local Recovery]
    ASSESS -->|Major| MAJOR_RECOVERY[Full Recovery]
    ASSESS -->|Critical| DISASTER_RECOVERY[Disaster Recovery]
    
    MINOR_RECOVERY --> RESTART_SERVICES[Restart Services]
    RESTART_SERVICES --> VERIFY_HEALTH[Verify Health]
    
    MAJOR_RECOVERY --> RESTORE_FROM_BACKUP[Restore from Backup]
    RESTORE_FROM_BACKUP --> REBUILD_SERVICES[Rebuild Services]
    REBUILD_SERVICES --> VERIFY_HEALTH
    
    DISASTER_RECOVERY --> ACTIVATE_SECONDARY[Activate Secondary Site]
    ACTIVATE_SECONDARY --> RESTORE_DATA[Restore Data]
    RESTORE_DATA --> RECONFIGURE[Reconfigure Services]
    RECONFIGURE --> VERIFY_HEALTH
    
    VERIFY_HEALTH -->|Pass| RECOVERY_COMPLETE[Recovery Complete]
    VERIFY_HEALTH -->|Fail| ESCALATE[Escalate Issue]
    
    ESCALATE --> MANUAL_INTERVENTION[Manual Intervention]
    MANUAL_INTERVENTION --> VERIFY_HEALTH
```

## 🚀 Deployment Automation

### CI/CD Pipeline

```yaml
# .github/workflows/deploy.yml
name: Deploy Agentic AI

on:
  push:
    branches: [main]
  release:
    types: [published]

jobs:
  test:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - uses: actions-rs/toolchain@v1
        with:
          toolchain: stable
      - name: Run tests
        run: |
          cargo test --all
          ./scripts/test/test-private.sh --mock-data

  build:
    needs: test
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v3
      - name: Build Docker images
        run: |
          docker build -t agentic-ai:${{ github.sha }} .
          docker build -f infrastructure/docker/postgres-pgvector.Dockerfile -t agentic-postgres:${{ github.sha }} .
      
      - name: Push to registry
        run: |
          echo ${{ secrets.DOCKER_PASSWORD }} | docker login -u ${{ secrets.DOCKER_USERNAME }} --password-stdin
          docker push agentic-ai:${{ github.sha }}
          docker push agentic-postgres:${{ github.sha }}

  deploy:
    needs: build
    runs-on: ubuntu-latest
    if: github.ref == 'refs/heads/main'
    steps:
      - name: Deploy to staging
        run: |
          curl -X POST ${{ secrets.STAGING_WEBHOOK_URL }} \
            -H "Authorization: Bearer ${{ secrets.DEPLOY_TOKEN }}" \
            -d '{"image_tag": "${{ github.sha }}"}'
      
      - name: Run smoke tests
        run: |
          sleep 60  # Wait for deployment
          curl -f http://staging.agentic-ai.com/health
          
      - name: Deploy to production
        if: success()
        run: |
          curl -X POST ${{ secrets.PRODUCTION_WEBHOOK_URL }} \
            -H "Authorization: Bearer ${{ secrets.DEPLOY_TOKEN }}" \
            -d '{"image_tag": "${{ github.sha }}"}'
```

### Infrastructure as Code

```terraform
# infrastructure/terraform/main.tf
provider "aws" {
  region = var.aws_region
}

module "vpc" {
  source = "terraform-aws-modules/vpc/aws"
  
  name = "agentic-ai-vpc"
  cidr = "10.0.0.0/16"
  
  azs             = ["${var.aws_region}a", "${var.aws_region}b"]
  public_subnets  = ["10.0.1.0/24", "10.0.2.0/24"]
  private_subnets = ["10.0.11.0/24", "10.0.12.0/24"]
  
  enable_nat_gateway = true
  enable_vpn_gateway = true
}

module "rds" {
  source = "terraform-aws-modules/rds/aws"
  
  identifier = "agentic-ai-db"
  
  engine            = "postgres"
  engine_version    = "15.4"
  instance_class    = var.db_instance_class
  allocated_storage = 20
  
  db_name  = "agentic_ai"
  username = "agentic_user"
  password = var.db_password
  
  vpc_security_group_ids = [module.security_group.security_group_id]
  subnet_ids            = module.vpc.private_subnets
  
  backup_retention_period = 7
  backup_window          = "03:00-04:00"
  maintenance_window     = "sun:04:00-sun:05:00"
}

module "ecs" {
  source = "terraform-aws-modules/ecs/aws"
  
  cluster_name = "agentic-ai-cluster"
  
  cluster_configuration = {
    execute_command_configuration = {
      logging = "OVERRIDE"
      log_configuration = {
        cloud_watch_log_group_name = "/aws/ecs/agentic-ai"
      }
    }
  }
}
```

This comprehensive deployment guide provides detailed instructions for all supported deployment scenarios, ensuring successful deployment and operation of the Agentic Financial AI system across different environments.
