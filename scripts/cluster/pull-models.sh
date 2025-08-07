#!/bin/bash
# Pull and configure models for GPU host

set -e

echo "🤖 Configuring GPU LLM Models"
echo "============================="

# Wait for Ollama to be ready
echo "⏳ Waiting for Ollama service..."
while ! curl -f http://localhost:11434/api/tags > /dev/null 2>&1; do
    sleep 5
done

echo "✅ Ollama service ready"

# Pull models based on GPU capability (RTX 5070 Ti - 16GB VRAM)
echo "📥 Pulling optimized models for RTX 5070 Ti..."

# Fast routing model (always keep loaded)
echo "1/4 Pulling TinyLlama (routing)..."
ollama pull tinyllama:1.1b

# Primary enhancement model
echo "2/4 Pulling Mistral 7B (enhancement)..."
ollama pull mistral:7b-instruct

# High-performance synthesis model
echo "3/4 Pulling Mixtral 8x7B (synthesis)..."
ollama pull mixtral:8x7b-instruct

# Backup model for high concurrency
echo "4/4 Pulling Llama2 13B (backup)..."
ollama pull llama2:13b-chat

echo "🔧 Configuring model preferences..."

# Create model configuration
cat > /tmp/model-config.json << EOF
{
  "routing_models": ["tinyllama:1.1b"],
  "enhancement_models": ["mistral:7b-instruct", "llama2:13b-chat"],
  "synthesis_models": ["mixtral:8x7b-instruct", "mistral:7b-instruct"],
  "always_loaded": ["tinyllama:1.1b"],
  "preload_on_demand": ["mistral:7b-instruct"],
  "max_concurrent": 6,
  "gpu_memory_limit": "14GB"
}
EOF

# Pre-load priority models
echo "🚀 Pre-loading priority models..."
curl -X POST http://localhost:11434/api/generate \
  -H "Content-Type: application/json" \
  -d '{"model": "tinyllama:1.1b", "prompt": "test", "stream": false}' > /dev/null

curl -X POST http://localhost:11434/api/generate \
  -H "Content-Type: application/json" \
  -d '{"model": "mistral:7b-instruct", "prompt": "test", "stream": false}' > /dev/null

echo "✅ Model configuration complete!"
echo ""
echo "📊 Available Models:"
ollama list

echo ""
echo "💾 GPU Memory Usage:"
nvidia-smi --query-gpu=memory.used,memory.total --format=csv,noheader,nounits
