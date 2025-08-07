use agentic_llm_service::{
    LLMService, OllamaLLMService, LLMConfig
};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🤖 Agentic Rust LLM Service Example");
    println!("=====================================");
    
    // Initialize LLM configuration
    let config = LLMConfig::from_env().unwrap_or_default();
    println!("📋 Configuration loaded: routing_model={}", config.routing_model);
    
    // Create LLM service instance
    let llm_service = OllamaLLMService::new(config).await?;
    
    // Check service health
    let health = llm_service.health_check().await?;
    println!("🏥 Service Health: {:?}", health);
    
    // Display service metrics (initial state)
    let metrics = llm_service.get_metrics();
    println!("\n📊 Initial Service Metrics:");
    println!("   Metrics object created successfully");
    println!("   Service is ready for requests");
    
    println!("\n🎉 LLM Service demonstration completed!");
    println!("\n💡 Next steps:");
    println!("   1. Ensure Ollama is running: ollama serve");
    println!("   2. Pull a model: ollama pull llama2");
    println!("   3. Configure environment variables if needed");
    println!("   4. Use the service in your application code");
    
    Ok(())
}
