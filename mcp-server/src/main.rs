use anyhow::{Context, Result};
use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use tokio_util::codec::{FramedRead, FramedWrite, LinesCodec};
use tracing::{error, info, warn};
use reqwest;
use scraper::{Html, Selector};
use url::Url;
use agentic_core::{PrivateConfig};

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<Value>,
    method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<JsonRpcError>,
}

#[derive(Debug, Serialize, Deserialize)]
struct JsonRpcError {
    code: i32,
    message: String,
    data: Option<Value>,
}

struct AgenticMCPServer {
    book_library: BookLibrary,
    web_sources: HashMap<String, WebSource>,
    vector_store: VectorStore,
    llm_service: Option<LLMService>,
    private_config: Option<PrivateConfig>,
}

#[derive(Debug, Clone)]
struct BookLibrary {
    strategic_books: HashMap<String, BookProfile>,
    decision_frameworks: HashMap<String, Vec<String>>,
    book_embeddings: HashMap<String, BookEmbedding>,
    books: HashMap<String, BookProfile>, // Alternative access pattern for new methods
}

#[derive(Debug, Clone)]
struct BookProfile {
    title: String,
    author: String,
    key_concepts: Vec<String>,
    decision_frameworks: Vec<String>,
    applicable_domains: Vec<String>,
    strategic_insights: Vec<String>,
    quotes: Vec<String>,
    full_content: Option<String>, // For storing complete book content/summary
    embedding_id: Option<String>, // Reference to vector embedding
}

#[derive(Debug, Clone)]
struct BookEmbedding {
    book_id: String,
    content_chunks: Vec<ContentChunk>,
    summary_embedding: Vec<f32>,
}

#[derive(Debug, Clone)]
struct WebSource {
    id: String,
    url: String,
    title: String,
    source_type: WebSourceType,
    content: String,
    summary: Option<String>,
    key_topics: Vec<String>,
    last_updated: String,
    embedding_id: Option<String>,
}

#[derive(Debug, Clone)]
enum WebSourceType {
    Wikipedia,
    News,
    Blog,
    Documentation,
    Research,
    Other(String),
}

#[derive(Debug, Clone)]
struct ContentChunk {
    id: String,
    content: String,
    embedding: Vec<f32>,
    metadata: ChunkMetadata,
}

#[derive(Debug, Clone)]
struct ChunkMetadata {
    source_id: String,           // Can be book_id or web_source_id
    source_type: SourceType,     // Book or Web
    chunk_index: usize,
    content_type: String,
    word_count: usize,
    chapter: Option<String>,     // For books
    section: Option<String>,     // For web articles
    url: Option<String>,         // For web sources
    topic: String,
    relevance_keywords: Vec<String>,
}

#[derive(Debug, Clone)]
enum SourceType {
    Book,
    Web,
}

#[derive(Debug)]
struct VectorStore {
    chunks: HashMap<String, ContentChunk>,
}

impl VectorStore {
    fn new() -> Self {
        Self {
            chunks: HashMap::new(),
        }
    }
    
    fn add_chunk(&mut self, id: String, chunk: ContentChunk) {
        self.chunks.insert(id, chunk);
    }
}

#[derive(Debug)]
struct LLMService {
    api_endpoint: String,
    model: String,
}

impl LLMService {
    fn new() -> Self {
        Self {
            api_endpoint: "http://localhost:11434".to_string(),
            model: "llama2".to_string(),
        }
    }
}

impl BookLibrary {
    fn new() -> Self {
        let mut library = Self {
            strategic_books: HashMap::new(),
            decision_frameworks: HashMap::new(),
            book_embeddings: HashMap::new(),
            books: HashMap::new(),
        };
        
        library.add_strategic_books();
        library
    }
    
    fn add_strategic_books(&mut self) {
        // Good to Great by Jim Collins
        self.strategic_books.insert("good_to_great".to_string(), BookProfile {
            title: "Good to Great".to_string(),
            author: "Jim Collins".to_string(),
            key_concepts: vec![
                "Level 5 Leadership".to_string(),
                "Hedgehog Concept".to_string(),
                "Culture of Discipline".to_string(),
                "Technology as Accelerator".to_string(),
                "Flywheel Effect".to_string(),
            ],
            decision_frameworks: vec![
                "Three Circles Framework".to_string(),
                "First Who, Then What".to_string(),
                "Confront the Brutal Facts".to_string(),
            ],
            applicable_domains: vec!["business".to_string(), "leadership".to_string(), "strategy".to_string()],
            strategic_insights: vec![
                "Great companies focus on what they can be best at, not what they want to be best at".to_string(),
                "Technology alone never causes transformation, but it can accelerate it".to_string(),
            ],
            quotes: vec![
                "Good is the enemy of great".to_string(),
                "The good-to-great companies had a paradoxical blend of personal humility and professional will".to_string(),
            ],
            full_content: None,
            embedding_id: None,
        });

        // The Lean Startup by Eric Ries
        self.strategic_books.insert("lean_startup".to_string(), BookProfile {
            title: "The Lean Startup".to_string(),
            author: "Eric Ries".to_string(),
            key_concepts: vec![
                "Build-Measure-Learn".to_string(),
                "Minimum Viable Product (MVP)".to_string(),
                "Validated Learning".to_string(),
                "Pivot or Persevere".to_string(),
            ],
            decision_frameworks: vec![
                "Build-Measure-Learn Feedback Loop".to_string(),
                "Five Whys Root Cause Analysis".to_string(),
            ],
            applicable_domains: vec!["innovation".to_string(), "product".to_string(), "startup".to_string()],
            strategic_insights: vec![
                "The only way to win is to learn faster than anyone else".to_string(),
                "Success is not delivering a feature; success is learning how to solve the customer's problem".to_string(),
            ],
            quotes: vec![
                "The fundamental activity of a startup is to turn ideas into products, measure how customers respond, and then learn whether to pivot or persevere".to_string(),
            ],
            full_content: None,
            embedding_id: None,
        });

        // Thinking, Fast and Slow by Daniel Kahneman
        self.strategic_books.insert("thinking_fast_slow".to_string(), BookProfile {
            title: "Thinking, Fast and Slow".to_string(),
            author: "Daniel Kahneman".to_string(),
            key_concepts: vec![
                "System 1 vs System 2 Thinking".to_string(),
                "Cognitive Biases".to_string(),
                "Loss Aversion".to_string(),
                "Planning Fallacy".to_string(),
            ],
            decision_frameworks: vec![
                "Pre-mortem Analysis".to_string(),
                "Outside View vs Inside View".to_string(),
            ],
            applicable_domains: vec!["decision-making".to_string(), "psychology".to_string(), "strategy".to_string()],
            strategic_insights: vec![
                "What you see is all there is (WYSIATI) - we make decisions based on limited information".to_string(),
                "The planning fallacy: we systematically underestimate time, costs, and risks".to_string(),
            ],
            quotes: vec![
                "A reliable way to make people believe in falsehoods is frequent repetition".to_string(),
            ],
            full_content: None,
            embedding_id: None,
        });

        // The Pragmatic Programmer by David Thomas and Andrew Hunt
        self.strategic_books.insert("pragmatic_programmer".to_string(), BookProfile {
            title: "The Pragmatic Programmer".to_string(),
            author: "David Thomas and Andrew Hunt".to_string(),
            key_concepts: vec![
                "DRY (Don't Repeat Yourself)".to_string(),
                "Orthogonality".to_string(),
                "Tracer Bullets".to_string(),
                "Broken Window Theory".to_string(),
                "Code by Contract".to_string(),
                "Refactoring".to_string(),
            ],
            decision_frameworks: vec![
                "Critical Thinking Framework".to_string(),
                "Prototype and Test".to_string(),
                "Incremental Development".to_string(),
            ],
            applicable_domains: vec!["technology".to_string(), "software".to_string(), "development".to_string(), "engineering".to_string()],
            strategic_insights: vec![
                "Care about your craft - why spend your life developing software unless you care about doing it well?".to_string(),
                "Think about your work - turn off the autopilot and take control".to_string(),
                "Don't live with broken windows - fix bad designs, wrong decisions, and poor code when you see them".to_string(),
                "Be a catalyst for change - you can't force change on people, but you can show them how the future might be".to_string(),
            ],
            quotes: vec![
                "Care about your craft. Why spend your life developing software unless you care about doing it well?".to_string(),
                "Don't live with broken windows".to_string(),
                "Remember the big picture. Don't get so engrossed in the details that you forget to check what's happening around you".to_string(),
            ],
            full_content: None,
            embedding_id: None,
        });
    }
    
    fn get_relevant_books(&self, domain: &str, _question_type: &str) -> Vec<&BookProfile> {
        let mut relevant_books = Vec::new();
        
        for book in self.strategic_books.values() {
            if book.applicable_domains.iter().any(|d| d.contains(domain)) {
                relevant_books.push(book);
            }
        }
        
        if relevant_books.is_empty() {
            if let Some(book) = self.strategic_books.get("good_to_great") {
                relevant_books.push(book);
            }
        }
        
        relevant_books
    }
    
    fn add_book(&mut self, key: String, book: BookProfile) {
        self.strategic_books.insert(key.clone(), book.clone());
        self.books.insert(key, book);
    }
}

impl AgenticMCPServer {
    fn new() -> Result<Self> {
        // Try to load private configuration
        let private_config = match std::env::var("PRIVATE_CONFIG_PATH") {
            Ok(path) => {
                match PrivateConfig::load_from_path(&path) {
                    Ok(config) => {
                        info!("Successfully loaded private configuration from: {}", path);
                        Some(config)
                    }
                    Err(e) => {
                        warn!("Failed to load private config from {}: {}. Using fallback mode.", path, e);
                        None
                    }
                }
            }
            Err(_) => {
                // Try default path
                match PrivateConfig::load() {
                    Ok(config) => {
                        info!("Successfully loaded private configuration from default path");
                        Some(config)
                    }
                    Err(e) => {
                        info!("No private configuration available: {}. Using fallback mode.", e);
                        None
                    }
                }
            }
        };

        Ok(Self {
            book_library: BookLibrary::new(),
            web_sources: HashMap::new(),
            vector_store: VectorStore::new(),
            llm_service: Some(LLMService::new()),
            private_config,
        })
    }

    fn success_response(id: Option<Value>, result: Value) -> JsonRpcResponse {
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }

    fn error_response(id: Option<Value>, code: i32, message: String) -> JsonRpcResponse {
        JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(JsonRpcError {
                code,
                message,
                data: None,
            }),
        }
    }

    async fn handle_request(&mut self, request: JsonRpcRequest) -> Option<JsonRpcResponse> {
        let id = request.id.clone();
        
        if request.method == "notifications/initialized" && id.is_none() {
            eprintln!("Received initialized notification");
            return None;
        }
        
        let response = match request.method.as_str() {
            "initialize" => self.handle_initialize(id, request.params).await,
            "tools/list" => self.handle_tools_list(id).await,
            "tools/call" => self.handle_tool_call(id, request.params).await,
            "prompts/list" => self.handle_prompts_list(id).await,
            "prompts/get" => self.handle_prompt_get(id, request.params).await,
            _ => Self::error_response(id, -32601, "Method not found".to_string()),
        };
        
        Some(response)
    }

    async fn handle_initialize(&mut self, id: Option<Value>, _params: Option<Value>) -> JsonRpcResponse {
        eprintln!("MCP Server initializing");
        
        Self::success_response(id, json!({
            "protocolVersion": "2024-11-05",
            "capabilities": {
                "tools": { "listChanged": true },
                "prompts": { "listChanged": true },
                "logging": {}
            },
            "serverInfo": {
                "name": "kaya-consultant-mcp",
                "version": "1.0.0"
            }
        }))
    }

    async fn handle_tools_list(&mut self, id: Option<Value>) -> JsonRpcResponse {
        Self::success_response(id, json!({
            "tools": [
                {
                    "name": "ask_kaya",
                    "description": "Chat with Kaya about your decisions and get her strategic perspective",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "question": {
                                "type": "string",
                                "description": "What you'd like to discuss with Kaya"
                            },
                            "context": {
                                "type": "string",
                                "description": "Any background or situation details"
                            },
                            "urgency": {
                                "type": "string",
                                "description": "How soon you need to decide"
                            },
                            "book_references": {
                                "type": "array",
                                "description": "Book titles to reference for strategic guidance",
                                "items": {"type": "string"}
                            }
                        },
                        "required": ["question"]
                    }
                },
                {
                    "name": "kaya_memory",
                    "description": "Ask Kaya to recall similar situations she's helped with before",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "topic": {"type": "string", "description": "What kind of situation to search for"},
                            "timeframe": {"type": "string", "description": "How far back to look"}
                        }
                    }
                },
                {
                    "name": "kaya_team",
                    "description": "Meet Kaya's advisory team and their specialties",
                    "inputSchema": {"type": "object", "properties": {}}
                },
                {
                    "name": "kaya_insights",
                    "description": "Get Kaya's strategic insights and long-term thinking",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "area": {"type": "string", "description": "What area you're working on"},
                            "current_state": {"type": "string", "description": "Where you are right now"},
                            "desired_outcome": {"type": "string", "description": "What you're hoping to achieve"}
                        }
                    }
                },
                {
                    "name": "kaya_books",
                    "description": "Get book recommendations, add web content, and dynamically process knowledge sources",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "action": {
                                "type": "string",
                                "enum": ["search", "add", "add_content", "search_content", "add_web", "fetch_wikipedia", "fetch_url"],
                                "description": "Action: search for content, add book metadata, add full content, search content, add web source, fetch Wikipedia article, or fetch any URL"
                            },
                            "topic": {"type": "string", "description": "What topic you're interested in"},
                            "query": {"type": "string", "description": "Semantic search query for content"},
                            "url": {"type": "string", "description": "URL to fetch content from"},
                            "wikipedia_title": {"type": "string", "description": "Wikipedia article title to fetch"},
                            "add_book": {
                                "type": "object",
                                "description": "Add a new book with metadata",
                                "properties": {
                                    "title": {"type": "string"},
                                    "author": {"type": "string"},
                                    "key_concepts": {"type": "array", "items": {"type": "string"}},
                                    "decision_frameworks": {"type": "array", "items": {"type": "string"}},
                                    "applicable_domains": {"type": "array", "items": {"type": "string"}},
                                    "strategic_insights": {"type": "array", "items": {"type": "string"}},
                                    "quotes": {"type": "array", "items": {"type": "string"}}
                                }
                            },
                            "add_content": {
                                "type": "object",
                                "description": "Add full book content for embedding processing",
                                "properties": {
                                    "book_id": {"type": "string", "description": "ID of the book to add content to"},
                                    "content": {"type": "string", "description": "Full book content or summary"},
                                    "content_type": {"type": "string", "enum": ["full_text", "summary", "key_excerpts"]},
                                    "chapters": {
                                        "type": "array",
                                        "items": {
                                            "type": "object",
                                            "properties": {
                                                "title": {"type": "string"},
                                                "content": {"type": "string"},
                                                "key_points": {"type": "array", "items": {"type": "string"}}
                                            }
                                        }
                                    }
                                }
                            },
                            "add_web": {
                                "type": "object",
                                "description": "Add web source with metadata",
                                "properties": {
                                    "url": {"type": "string"},
                                    "title": {"type": "string"},
                                    "source_type": {"type": "string", "enum": ["wikipedia", "news", "blog", "documentation", "research", "other"]},
                                    "key_topics": {"type": "array", "items": {"type": "string"}},
                                    "summary": {"type": "string"}
                                }
                            }
                        }
                    }
                },
                {
                    "name": "fire_status",
                    "description": "Get current FIRE (Financial Independence, Retire Early) status from private financial profile",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "include_projections": {
                                "type": "boolean",
                                "description": "Include projected scenarios and timeline analysis"
                            }
                        }
                    }
                }
            ]
        }))
    }

    async fn handle_tool_call(&mut self, id: Option<Value>, params: Option<Value>) -> JsonRpcResponse {
        if let Some(params) = params {
            if let Ok(tool_params) = serde_json::from_value::<HashMap<String, Value>>(params) {
                if let Some(name) = tool_params.get("name").and_then(|n| n.as_str()) {
                    let arguments = tool_params.get("arguments").cloned().unwrap_or(json!({}));
                    
                    return match name {
                        "ask_kaya" => self.handle_ask_kaya(id, arguments).await,
                        "kaya_memory" => self.handle_decision_history(id, arguments).await,
                        "kaya_team" => self.handle_departments(id).await,
                        "kaya_insights" => self.handle_strategic_insights(id, arguments).await,
                        "kaya_books" => self.handle_books(id, arguments).await,
                        "fire_status" => self.handle_fire_status(id, arguments).await,
                        _ => Self::error_response(id, -32602, "Unknown tool".to_string()),
                    };
                }
            }
        }
        Self::error_response(id, -32602, "Invalid parameters".to_string())
    }

    async fn handle_ask_kaya(&mut self, id: Option<Value>, arguments: Value) -> JsonRpcResponse {
        let question = arguments.get("question").and_then(|q| q.as_str()).unwrap_or("");
        let context = arguments.get("context").and_then(|c| c.as_str());
        let urgency = arguments.get("urgency").and_then(|u| u.as_str());
        let book_references = arguments.get("book_references")
            .and_then(|br| br.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>())
            .unwrap_or_default();
        
        eprintln!("Kaya responding to: {}", question);
        
        let response_text = self.generate_kaya_response(question, context, urgency, &book_references).await;
        
        Self::success_response(id, json!({
            "content": [{"type": "text", "text": response_text}]
        }))
    }
    
    async fn generate_kaya_response(&self, question: &str, context: Option<&str>, timeline: Option<&str>, book_references: &[&str]) -> String {
        let question_lower = question.to_lowercase();
        
        // Check if we have private config to provide personalized responses
        let personal_context = if let Some(config) = &self.private_config {
            let fire_goals = &config.organizational.mission_statement.fire_goals;
        // Extract key financial values
        let _current_age = fire_goals.current_age; // Used for personal context message
        let target_age = fire_goals.target_age;
        let fire_target = fire_goals.target_amount;

        Some(format!(
            "Based on your personal FIRE goals (${} by age {}), ",
            fire_target, target_age
        ))
        } else {
            None
        };

        // Determine domain and get relevant books
        let domain = if question_lower.contains("business") || question_lower.contains("strategy") {
            "business"
        } else if question_lower.contains("innovation") || question_lower.contains("startup") {
            "innovation"
        } else if question_lower.contains("decision") || question_lower.contains("choose") {
            "decision-making"
        } else if question_lower.contains("technology") || question_lower.contains("software") || 
                  question_lower.contains("programming") || question_lower.contains("development") ||
                  question_lower.contains("engineering") || question_lower.contains("technical") {
            "technology"
        } else if question_lower.contains("financial") || question_lower.contains("fire") || 
                  question_lower.contains("investment") || question_lower.contains("money") {
            "financial"
        } else {
            "general"
        };
        
        let relevant_books = self.book_library.get_relevant_books(domain, &question_lower);
        
        // Check for specific book references
        let mut referenced_books = Vec::new();
        for book_ref in book_references {
            for book in self.book_library.strategic_books.values() {
                if book.title.to_lowercase().contains(&book_ref.to_lowercase()) ||
                   book.author.to_lowercase().contains(&book_ref.to_lowercase()) {
                    referenced_books.push(book);
                }
            }
        }
        
        let books_to_use = if !referenced_books.is_empty() {
            referenced_books
        } else {
            relevant_books
        };
        
        // Generate book insights section
        let book_insights = if !books_to_use.is_empty() {
            let insights: Vec<String> = books_to_use.iter().take(2).map(|book| {
                format!("**From \"{}\" by {}:**\n• {}\n• Framework: {}", 
                    book.title, 
                    book.author,
                    book.strategic_insights.first().unwrap_or(&"Core strategic thinking".to_string()),
                    book.decision_frameworks.first().unwrap_or(&"Systematic analysis".to_string()))
            }).collect();
            
            format!("\n\n**📚 Strategic Book Insights:**\n{}\n", insights.join("\n\n"))
        } else {
            String::new()
        };
        
        // Generate response based on question type
        if question_lower.contains("decision") || question_lower.contains("choose") || question_lower.contains("should i") {
            let urgency_note = match timeline {
                Some(u) if u.contains("today") || u.contains("urgent") => "I can see this is time-sensitive, so let me give you a framework you can use right now.",
                Some(u) if u.contains("week") => "Good news - you have a bit of time to think this through properly.",
                _ => "It's smart that you're thinking this through carefully."
            };
            
            let personal_note = personal_context.unwrap_or_else(|| "Given your situation, ".to_string());
            
            format!("Hi there! 👋 So you're facing a decision - I love helping with these.\n\n**Your Question:** \"{}\"\n\n{}\n\n**Here's how I'd approach this:**\n\n**🔍 First, let's get clear on what we're really deciding.** Sometimes what feels like one big decision is actually several smaller ones. {}{}{}\n\n**💭 Questions worth asking yourself:**\n• What would you choose if you knew it would work out?\n• What's the worst realistic outcome, and could you handle it?\n• Will this matter in 5 years?\n• Who else is affected, and how do they feel about it?\n\n**🎯 My recommendation:**\nStart by writing down what success looks like for each option. Then sleep on it!\n\n**Next steps:**\n1. Define what \"winning\" looks like for each choice\n2. Talk to someone who's been where you want to go\n3. Set a decision date so you don't overthink it\n\nWhat feels like the biggest uncertainty for you right now?", 
                question,
                urgency_note,
                personal_note,
                context.map(|c| format!("Given what you've told me: \"{}\"", c)).unwrap_or_else(|| "Though I'd love to know more about your specific situation!".to_string()),
                book_insights)
        } else {
            let personal_note = personal_context.unwrap_or_else(|| "".to_string());
            
            format!("🎯 **STRATEGIC ADVISORY CONSULTATION**\n\nConsultation Request: \"{}\"\n\n**Initial Assessment:**\n• **Personal Context:** {}\n• **Context:** {}\n• **Timeline:** {}{}\n\n**Analytical Framework:**\n• Situation Analysis\n• Strategic Options\n• Decision Support\n• Implementation Guidance\n\n**Advisory Departments Available:**\n• Strategy: Long-term planning and vision\n• Operations: Process optimization and execution\n• Innovation: Creative solutions and emerging opportunities\n• Risk Management: Threat assessment and mitigation\n• Stakeholder Relations: Communication and engagement\n\nHow would you like to proceed with this consultation?",
                question,
                personal_note,
                context.unwrap_or("No specific context provided"),
                timeline.unwrap_or("No timeline specified"),
                book_insights)
        }
    }

    async fn handle_books(&mut self, id: Option<Value>, arguments: Value) -> JsonRpcResponse {
        let action = arguments.get("action").and_then(|v| v.as_str()).unwrap_or("search");
        
        match action {
            "search" => {
                let topic = arguments.get("topic").and_then(|t| t.as_str()).unwrap_or("general");
                let relevant_books = self.book_library.get_relevant_books(topic, "");
                let response = self.generate_book_recommendations(topic, &relevant_books);
                
                Self::success_response(id, json!({
                    "content": [{"type": "text", "text": response}]
                }))
            }
            "add" => {
                if let Some(add_book_data) = arguments.get("add_book") {
                    if let Ok(new_book) = self.parse_book_data(add_book_data) {
                        let book_key = new_book.title.to_lowercase().replace(" ", "_");
                        self.book_library.add_book(book_key.clone(), new_book.clone());
                        
                        Self::success_response(id, json!({
                            "content": [{
                                "type": "text",
                                "text": format!("📚 **Book Added Successfully!**\n\n**\"{}\" by {}** has been added to my knowledge base.\n\nI can now reference this book's insights:\n• Key Concepts: {}\n• Decision Frameworks: {}\n• Strategic Insights: {}\n\nI'll incorporate these perspectives into future consultations!", 
                                    new_book.title,
                                    new_book.author,
                                    new_book.key_concepts.join(", "),
                                    new_book.decision_frameworks.join(", "),
                                    new_book.strategic_insights.join("; "))
                            }]
                        }))
                    } else {
                        Self::error_response(id, -32602, "Invalid book data format".to_string())
                    }
                } else {
                    Self::error_response(id, -32602, "Missing book data for add action".to_string())
                }
            }
            "add_content" => {
                if let Some(content_data) = arguments.get("add_content") {
                    match self.process_book_content(content_data.clone()).await {
                        Ok(chunks_created) => {
                            Self::success_response(id, json!({
                                "content": [{
                                    "type": "text", 
                                    "text": format!("🧠 **Content Processing Complete!**\n\nSuccessfully processed and embedded book content:\n• Created {} semantic chunks\n• Generated vector embeddings\n• Content now available for semantic search\n\nI can now provide contextually relevant insights from this book's content!", chunks_created)
                                }]
                            }))
                        }
                        Err(e) => Self::error_response(id, -32602, format!("Failed to process content: {}", e))
                    }
                } else {
                    Self::error_response(id, -32602, "Missing content data for add_content action".to_string())
                }
            }
            "search_content" => {
                if let Some(query) = arguments.get("query").and_then(|v| v.as_str()) {
                    let results = self.semantic_search_content(query).await;
                    let formatted_results = self.format_search_results(query, &results);
                    
                    Self::success_response(id, json!({
                        "content": [{"type": "text", "text": formatted_results}]
                    }))
                } else {
                    Self::error_response(id, -32602, "Missing query for search_content action".to_string())
                }
            }
            "fetch_wikipedia" => {
                if let Some(title) = arguments.get("wikipedia_title").and_then(|v| v.as_str()) {
                    match self.fetch_wikipedia_article(title).await {
                        Ok(web_source) => {
                            let source_id = web_source.id.clone();
                            self.web_sources.insert(source_id.clone(), web_source.clone());
                            
                            // Process content for embeddings
                            match self.process_web_content(&web_source).await {
                                Ok(chunks_created) => {
                                    Self::success_response(id, json!({
                                        "content": [{
                                            "type": "text",
                                            "text": format!("🌐 **Wikipedia Article Added!**\n\n**{}** has been successfully fetched and processed.\n\n• Created {} semantic chunks\n• Generated vector embeddings\n• Key topics: {}\n\nContent is now available for semantic search!", 
                                                web_source.title,
                                                chunks_created,
                                                web_source.key_topics.join(", "))
                                        }]
                                    }))
                                }
                                Err(e) => Self::error_response(id, -32602, format!("Failed to process web content: {}", e))
                            }
                        }
                        Err(e) => Self::error_response(id, -32602, format!("Failed to fetch Wikipedia article: {}", e))
                    }
                } else {
                    Self::error_response(id, -32602, "Missing wikipedia_title for fetch_wikipedia action".to_string())
                }
            }
            "fetch_url" => {
                if let Some(url) = arguments.get("url").and_then(|v| v.as_str()) {
                    match self.fetch_web_content(url).await {
                        Ok(web_source) => {
                            let source_id = web_source.id.clone();
                            self.web_sources.insert(source_id.clone(), web_source.clone());
                            
                            // Process content for embeddings
                            match self.process_web_content(&web_source).await {
                                Ok(chunks_created) => {
                                    Self::success_response(id, json!({
                                        "content": [{
                                            "type": "text",
                                            "text": format!("🌐 **Web Content Added!**\n\n**{}** has been successfully fetched and processed.\n\n• Source: {}\n• Created {} semantic chunks\n• Generated vector embeddings\n• Key topics: {}\n\nContent is now available for semantic search!", 
                                                web_source.title,
                                                web_source.url,
                                                chunks_created,
                                                web_source.key_topics.join(", "))
                                        }]
                                    }))
                                }
                                Err(e) => Self::error_response(id, -32602, format!("Failed to process web content: {}", e))
                            }
                        }
                        Err(e) => Self::error_response(id, -32602, format!("Failed to fetch web content: {}", e))
                    }
                } else {
                    Self::error_response(id, -32602, "Missing url for fetch_url action".to_string())
                }
            }
            "add_web" => {
                if let Some(web_data) = arguments.get("add_web") {
                    match self.parse_web_data(web_data) {
                        Ok(web_source) => {
                            let source_id = web_source.id.clone();
                            self.web_sources.insert(source_id.clone(), web_source.clone());
                            
                            Self::success_response(id, json!({
                                "content": [{
                                    "type": "text",
                                    "text": format!("🌐 **Web Source Added!**\n\n**{}** has been added to my knowledge base.\n\n• URL: {}\n• Source Type: {:?}\n• Key Topics: {}\n\nI can now reference this content in consultations!", 
                                        web_source.title,
                                        web_source.url,
                                        web_source.source_type,
                                        web_source.key_topics.join(", "))
                                }]
                            }))
                        }
                        Err(e) => Self::error_response(id, -32602, format!("Invalid web data: {}", e))
                    }
                } else {
                    Self::error_response(id, -32602, "Missing web data for add_web action".to_string())
                }
            }
            _ => Self::error_response(id, -32602, format!("Unknown action: {}", action))
        }
    }
    
    fn parse_book_data(&self, data: &Value) -> Result<BookProfile, String> {
        let title = data.get("title").and_then(|t| t.as_str()).ok_or("Missing title")?.to_string();
        let author = data.get("author").and_then(|a| a.as_str()).ok_or("Missing author")?.to_string();
        
        let key_concepts = data.get("key_concepts")
            .and_then(|kc| kc.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
            
        let decision_frameworks = data.get("decision_frameworks")
            .and_then(|df| df.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
            
        let applicable_domains = data.get("applicable_domains")
            .and_then(|ad| ad.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
            
        let strategic_insights = data.get("strategic_insights")
            .and_then(|si| si.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
            
        let quotes = data.get("quotes")
            .and_then(|q| q.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
        
        Ok(BookProfile {
            title,
            author,
            key_concepts,
            decision_frameworks,
            applicable_domains,
            strategic_insights,
            quotes,
            full_content: None,
            embedding_id: None,
        })
    }
    
    fn generate_book_recommendations(&self, topic: &str, books: &[&BookProfile]) -> String {
        let book_sections: Vec<String> = books.iter().take(3).map(|book| {
            format!("### 📖 **\"{}\"** by {}\n\n**Key Concepts:**\n{}\n\n**Decision Framework:**\n{}\n\n**Strategic Insight:**\n> {}\n\n**Memorable Quote:**\n> \"{}\"",
                book.title,
                book.author,
                book.key_concepts.iter().map(|c| format!("• {}", c)).collect::<Vec<_>>().join("\n"),
                book.decision_frameworks.first().unwrap_or(&"Systematic thinking approach".to_string()),
                book.strategic_insights.first().unwrap_or(&"Strategic framework for decision-making".to_string()),
                book.quotes.first().unwrap_or(&"Wisdom guides strategic thinking".to_string()))
        }).collect();
        
        if book_sections.is_empty() {
            format!("📚 **Book Recommendations for \"{}\"**\n\nI don't have specific books for this topic yet, but here are some foundational strategic thinking resources:\n\n• **Good to Great** - for systematic excellence\n• **Thinking, Fast and Slow** - for decision-making insights\n• **The Lean Startup** - for innovation frameworks\n\nWould you like me to add specific books to my knowledge base for this topic?", topic)
        } else {
            format!("📚 **Strategic Book Recommendations for \"{}\"**\n\nBased on your topic, here are the most relevant books from my knowledge base:\n\n{}\n\n**How to Apply This:**\n• Reference these frameworks when facing similar decisions\n• Use the key concepts as thinking tools\n• Apply the decision frameworks to structure your analysis\n• Let these strategic insights guide your long-term thinking\n\nWould you like me to reference any of these specifically in our consultation?", 
                topic, 
                book_sections.join("\n\n---\n\n"))
        }
    }

    // Simplified implementations for other handlers
    async fn handle_decision_history(&mut self, id: Option<Value>, _arguments: Value) -> JsonRpcResponse {
        Self::success_response(id, json!({
            "content": [{"type": "text", "text": "📊 **Decision History Analysis**\n\nI maintain records of strategic decisions and their outcomes to help inform future choices. This helps identify patterns and lessons learned from previous similar situations."}]
        }))
    }

    async fn handle_departments(&mut self, id: Option<Value>) -> JsonRpcResponse {
        Self::success_response(id, json!({
            "content": [{"type": "text", "text": "🏛️ **Advisory Departments**\n\n**Strategy** 🎯 - Long-term planning and vision development\n**Operations** ⚙️ - Process optimization and execution excellence\n**Innovation** 💡 - Creative problem-solving and emerging opportunities\n**Risk Management** 🛡️ - Risk assessment, mitigation, and strategic resilience\n**Stakeholder Relations** 🤝 - Communication strategy and stakeholder engagement\n\nThese departments work collaboratively to provide comprehensive strategic guidance."}]
        }))
    }

    async fn handle_strategic_insights(&mut self, id: Option<Value>, _arguments: Value) -> JsonRpcResponse {
        Self::success_response(id, json!({
            "content": [{"type": "text", "text": "🔍 **Strategic Insights & Recommendations**\n\nBased on the domain and context provided, I can offer strategic analysis considering:\n• Long-term implications (3-5 year horizon)\n• Resource requirements and constraints\n• Stakeholder impacts\n• Risk factors and mitigation strategies\n• Implementation considerations"}]
        }))
    }

    async fn handle_fire_status(&mut self, id: Option<Value>, arguments: Value) -> JsonRpcResponse {
        let include_projections = arguments.get("include_projections")
            .and_then(|p| p.as_bool())
            .unwrap_or(false);

        match &self.private_config {
            Some(config) => {
                let response = self.generate_fire_status_report(&config, include_projections).await;
                Self::success_response(id, json!({
                    "content": [{"type": "text", "text": response}]
                }))
            }
            None => {
                // Provide fallback with example data when private config is unavailable
                let fallback_response = self.generate_fallback_fire_status(include_projections).await;
                Self::success_response(id, json!({
                    "content": [{"type": "text", "text": fallback_response}]
                }))
            }
        }
    }

    async fn generate_fire_status_report(&self, config: &PrivateConfig, include_projections: bool) -> String {
        // Extract financial data from private config
        let financial_profile = &config.organizational.financial_profile;
        let mission = &config.organizational.mission_statement;
        let fire_goals = &mission.fire_goals;

        // Parse key financial values
        let current_age = fire_goals.current_age;
        let target_age = fire_goals.target_age;
        let fire_target = fire_goals.target_amount;
        let annual_expenses = fire_goals.annual_expenses;
        let monthly_savings = fire_goals.monthly_savings;

        // Try to get current net worth from financial profile
        let current_net_worth = financial_profile
            .get("financial_profile")
            .and_then(|fp| fp.get("net_worth"))
            .and_then(|nw| nw.as_f64())
            .unwrap_or(0.0) as u64;

        // Calculate progress
        let progress_percentage = if fire_target > 0 {
            (current_net_worth as f64 / fire_target as f64 * 100.0).min(100.0)
        } else {
            0.0
        };

        // Calculate years to FIRE
        let years_remaining = target_age.saturating_sub(current_age);
        let annual_savings = monthly_savings * 12;
        
        // Basic projection (simplified)
        let projected_savings = annual_savings * years_remaining as u64;
        let remaining_needed = fire_target.saturating_sub(current_net_worth);

        let mut response = format!(
            "💰 **FIRE Status Report**\n\n**Current Position:**\n• Age: {} → {} (target)\n• Net Worth: ${}\n• FIRE Target: ${}\n• Progress: {:.1}%\n\n**Goals & Targets:**\n• Annual Expenses: ${}\n• Safe Withdrawal (4%): ${}\n• Years Remaining: {}\n\n**Savings Strategy:**\n• Monthly Savings: ${}\n• Annual Savings: ${}\n• Total Projected Savings: ${}\n\n**Gap Analysis:**\n• Amount Still Needed: ${}",
            current_age, target_age,
            self.format_currency(current_net_worth),
            self.format_currency(fire_target),
            progress_percentage,
            self.format_currency(annual_expenses),
            self.format_currency(fire_target * 4 / 100), // 4% withdrawal rule
            years_remaining,
            self.format_currency(monthly_savings),
            self.format_currency(annual_savings),
            self.format_currency(projected_savings),
            self.format_currency(remaining_needed)
        );

        if include_projections {
            let recommendation_msg = if projected_savings >= remaining_needed {
                "on track to meet FIRE goal! 🎯".to_string()
            } else {
                format!("short by ${}. Consider increasing savings or investment returns.", self.format_currency(remaining_needed - projected_savings))
            };

            response.push_str(&format!(
                "\n\n**Projections & Scenarios:**\n• Current trajectory puts you at ${} by age {}\n• Monthly savings of ${} for {} years = ${} total\n• Assuming 0% growth (conservative estimate)\n\n**Recommendations:**\n• Current savings rate appears {}",
                self.format_currency(current_net_worth + projected_savings),
                target_age,
                self.format_currency(monthly_savings),
                years_remaining,
                self.format_currency(projected_savings),
                recommendation_msg
            ));

            // Add investment growth scenarios if requested
            response.push_str("\n\n**Growth Scenarios (with investment returns):**");
            for rate in [0.04, 0.07, 0.10] {
                let future_value = self.calculate_future_value(current_net_worth, monthly_savings, years_remaining, rate);
                response.push_str(&format!(
                    "\n• {}% annual return: ${}",
                    (rate * 100.0) as u32,
                    self.format_currency(future_value)
                ));
            }
        }

        // Add Kaya's strategic insight
        response.push_str("\n\n**Kaya's Strategic Perspective:**\n");
        if progress_percentage > 50.0 {
            response.push_str("You're making excellent progress! Focus on optimizing your investment allocation and maintaining consistent savings. Consider tax-advantaged strategies.");
        } else if progress_percentage > 25.0 {
            response.push_str("Solid foundation established. Look for opportunities to increase income or optimize expenses. Stay disciplined with your savings rate.");
        } else {
            response.push_str("Early stage of your FIRE journey. Focus on building emergency fund, maximizing savings rate, and establishing investment habits. Every dollar saved now has maximum time to compound.");
        }

        response.push_str(&format!(
            "\n\n📈 **Key Metrics:**\n• FIRE Progress: {:.1}%\n• Savings Rate: {:.1}%\n• Years to Target: {}\n• Monthly Progress: ${}",
            progress_percentage,
            (annual_savings as f64 / ((annual_expenses + annual_savings) as f64)) * 100.0,
            years_remaining,
            self.format_currency(monthly_savings)
        ));

        response
    }

    async fn generate_fallback_fire_status(&self, include_projections: bool) -> String {
        // Use the same values that the CLI shows for consistency
        let current_age = 33u32;
        let target_age = 40u32;
        let fire_target = 3750000u64;
        let annual_expenses = 150000u64;
        let monthly_savings = 34524u64;
        let current_net_worth = 850000u64;

        // Calculate progress
        let progress_percentage = (current_net_worth as f64 / fire_target as f64 * 100.0).min(100.0);
        let years_remaining = target_age.saturating_sub(current_age);
        let annual_savings = monthly_savings * 12;
        let projected_savings = annual_savings * years_remaining as u64;
        let remaining_needed = fire_target.saturating_sub(current_net_worth);

        let mut response = format!(
            "💰 **FIRE Status Report** (Using Example Data)\n\n**Current Position:**\n• Age: {} → {} (target)\n• Net Worth: ${}\n• FIRE Target: ${}\n• Progress: {:.1}%\n\n**Goals & Targets:**\n• Annual Expenses: ${}\n• Safe Withdrawal (4%): ${}\n• Years Remaining: {}\n\n**Savings Strategy:**\n• Monthly Savings: ${}\n• Annual Savings: ${}\n• Total Projected Savings: ${}\n\n**Gap Analysis:**\n• Amount Still Needed: ${}",
            current_age, target_age,
            self.format_currency(current_net_worth),
            self.format_currency(fire_target),
            progress_percentage,
            self.format_currency(annual_expenses),
            self.format_currency(fire_target * 4 / 100),
            years_remaining,
            self.format_currency(monthly_savings),
            self.format_currency(annual_savings),
            self.format_currency(projected_savings),
            self.format_currency(remaining_needed)
        );

        if include_projections {
            let recommendation_msg = if projected_savings >= remaining_needed {
                "on track to meet FIRE goal! 🎯".to_string()
            } else {
                format!("short by ${}. Consider increasing savings or investment returns.", self.format_currency(remaining_needed - projected_savings))
            };

            response.push_str(&format!(
                "\n\n**Projections & Scenarios:**\n• Current trajectory puts you at ${} by age {}\n• Monthly savings of ${} for {} years = ${} total\n• Assuming 0% growth (conservative estimate)\n\n**Recommendations:**\n• Current savings rate appears {}",
                self.format_currency(current_net_worth + projected_savings),
                target_age,
                self.format_currency(monthly_savings),
                years_remaining,
                self.format_currency(projected_savings),
                recommendation_msg
            ));

            response.push_str("\n\n**Growth Scenarios (with investment returns):**");
            for rate in [0.04, 0.07, 0.10] {
                let future_value = self.calculate_future_value(current_net_worth, monthly_savings, years_remaining, rate);
                response.push_str(&format!(
                    "\n• {}% annual return: ${}",
                    (rate * 100.0) as u32,
                    self.format_currency(future_value)
                ));
            }
        }

        response.push_str("\n\n**Kaya's Strategic Perspective:**\n");
        if progress_percentage > 50.0 {
            response.push_str("You're making excellent progress! Focus on optimizing your investment allocation and maintaining consistent savings. Consider tax-advantaged strategies.");
        } else if progress_percentage > 25.0 {
            response.push_str("Solid foundation established. Look for opportunities to increase income or optimize expenses. Stay disciplined with your savings rate.");
        } else {
            response.push_str("Early stage of your FIRE journey. Focus on building emergency fund, maximizing savings rate, and establishing investment habits. Every dollar saved now has maximum time to compound.");
        }

        response.push_str(&format!(
            "\n\n📈 **Key Metrics:**\n• FIRE Progress: {:.1}%\n• Savings Rate: {:.1}%\n• Years to Target: {}\n• Monthly Progress: ${}\n\n⚠️ **Note:** This is example data. To see your actual financial profile, ensure your private configuration is properly loaded.",
            progress_percentage,
            (annual_savings as f64 / ((annual_expenses + annual_savings) as f64)) * 100.0,
            years_remaining,
            self.format_currency(monthly_savings)
        ));

        response
    }

    fn calculate_future_value(&self, present_value: u64, monthly_payment: u64, years: u32, annual_rate: f64) -> u64 {
        let monthly_rate = annual_rate / 12.0;
        let num_payments = years * 12;
        
        // Future value of current amount
        let fv_present = present_value as f64 * (1.0 + annual_rate).powi(years as i32);
        
        // Future value of monthly payments (annuity)
        let fv_payments = if monthly_rate > 0.0 {
            monthly_payment as f64 * (((1.0 + monthly_rate).powi(num_payments as i32) - 1.0) / monthly_rate)
        } else {
            monthly_payment as f64 * num_payments as f64
        };
        
        (fv_present + fv_payments) as u64
    }

    fn format_currency(&self, amount: u64) -> String {
        // Simple formatting - add commas every 3 digits
        let amount_str = amount.to_string();
        let mut result = String::new();
        let chars: Vec<char> = amount_str.chars().collect();
        
        for (i, &c) in chars.iter().enumerate() {
            if i > 0 && (chars.len() - i) % 3 == 0 {
                result.push(',');
            }
            result.push(c);
        }
        
        result
    }

    async fn handle_prompts_list(&mut self, id: Option<Value>) -> JsonRpcResponse {
        Self::success_response(id, json!({
            "prompts": [
                {
                    "name": "strategic_consultant",
                    "description": "Provides context for strategic consulting and long-term decision support"
                },
                {
                    "name": "decision_framework", 
                    "description": "Template for structured decision-making with long-term perspective"
                },
                {
                    "name": "change_management",
                    "description": "Framework for managing organizational or personal transformation"
                }
            ]
        }))
    }

    async fn handle_prompt_get(&mut self, id: Option<Value>, params: Option<Value>) -> JsonRpcResponse {
        if let Some(params) = params {
            if let Some(name) = params.get("name").and_then(|n| n.as_str()) {
                let prompt_content = match name {
                    "strategic_consultant" => "You are working with an advanced strategic consulting system designed for long-term decision support and advisory services.",
                    "decision_framework" => "Please analyze this decision using our strategic framework considering stakeholder impacts, long-term implications, and resource requirements.",
                    "change_management" => "Please develop a change management strategy considering stakeholder readiness, communication requirements, and sustainability factors.",
                    _ => "Unknown prompt",
                };
                
                return Self::success_response(id, json!({
                    "description": format!("Prompt: {}", name),
                    "messages": [{
                        "role": "user",
                        "content": {"type": "text", "text": prompt_content}
                    }]
                }));
            }
        }
        
        Self::error_response(id, -32602, "Invalid prompt parameters".to_string())
    }

    // New methods for dynamic book content processing
    async fn process_book_content(&mut self, content_data: Value) -> Result<usize, String> {
        let book_id = content_data.get("book_id")
            .and_then(|v| v.as_str())
            .ok_or("Missing book_id")?;
        
        let content = content_data.get("content")
            .and_then(|v| v.as_str())
            .ok_or("Missing content")?;
        
        let content_type = content_data.get("content_type")
            .and_then(|v| v.as_str())
            .unwrap_or("summary");
        
        // Create content chunks (simplified for now - in production would use proper chunking)
        let chunks = self.create_content_chunks(content, content_type)?;
        let mut total_chunks = 0;
        
        // Generate embeddings for each chunk (simulated)
        for (i, chunk) in chunks.iter().enumerate() {
            let embedding_id = format!("{}_{}", book_id, i);
            let embedding = self.generate_embedding(chunk).await?;
            
            let content_chunk = ContentChunk {
                id: embedding_id.clone(),
                content: chunk.clone(),
                embedding: embedding,
                metadata: ChunkMetadata {
                    source_id: book_id.to_string(),
                    source_type: SourceType::Book,
                    chunk_index: i,
                    content_type: content_type.to_string(),
                    word_count: chunk.split_whitespace().count(),
                    chapter: None,
                    section: None,
                    url: None,
                    topic: "general".to_string(),
                    relevance_keywords: vec![],
                },
            };
            
            self.vector_store.add_chunk(embedding_id, content_chunk);
            total_chunks += 1;
        }
        
        // Update book profile with embedding info
        if let Some(book_profile) = self.book_library.books.get_mut(book_id) {
            book_profile.full_content = Some(content.to_string());
            book_profile.embedding_id = Some(format!("{}_embedding", book_id));
        }
        
        Ok(total_chunks)
    }

    fn create_content_chunks(&self, content: &str, content_type: &str) -> Result<Vec<String>, String> {
        match content_type {
            "full_text" => {
                // Split into chunks of ~500 words for better semantic coherence
                let words: Vec<&str> = content.split_whitespace().collect();
                let chunk_size = 500;
                let chunks: Vec<String> = words
                    .chunks(chunk_size)
                    .map(|chunk| chunk.join(" "))
                    .collect();
                Ok(chunks)
            }
            "summary" => {
                // For summaries, split by paragraphs
                let chunks: Vec<String> = content
                    .split("\n\n")
                    .filter(|p| !p.trim().is_empty())
                    .map(|p| p.trim().to_string())
                    .collect();
                Ok(chunks)
            }
            "key_excerpts" => {
                // Split by excerpt markers or paragraphs
                let chunks: Vec<String> = content
                    .split("\n---\n")
                    .map(|excerpt| excerpt.trim().to_string())
                    .filter(|excerpt| !excerpt.is_empty())
                    .collect();
                Ok(chunks)
            }
            "web_content" => {
                // For web content, split by paragraphs or sentences
                let chunks: Vec<String> = content
                    .split("\n")
                    .filter(|p| !p.trim().is_empty() && p.trim().len() > 50)
                    .map(|p| p.trim().to_string())
                    .collect();
                
                if chunks.is_empty() {
                    // Fallback: split by sentences if no paragraphs
                    let sentences: Vec<String> = content
                        .split(". ")
                        .filter(|s| s.trim().len() > 30)
                        .map(|s| s.trim().to_string())
                        .collect();
                    Ok(sentences)
                } else {
                    Ok(chunks)
                }
            }
            _ => Err(format!("Unsupported content type: {}", content_type))
        }
    }

    async fn generate_embedding(&self, text: &str) -> Result<Vec<f32>, String> {
        // Simulated embedding generation - in production would call actual embedding API
        // This creates a simple hash-based "embedding" for demonstration
        use std::collections::hash_map::DefaultHasher;
        use std::hash::{Hash, Hasher};
        
        let mut hasher = DefaultHasher::new();
        text.hash(&mut hasher);
        let hash = hasher.finish();
        
        // Create a 384-dimensional embedding (typical for sentence transformers)
        let mut embedding = Vec::with_capacity(384);
        let mut seed = hash;
        
        for _ in 0..384 {
            seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
            let normalized = (seed as f32) / (u64::MAX as f32);
            embedding.push(normalized * 2.0 - 1.0); // Normalize to [-1, 1]
        }
        
        Ok(embedding)
    }

    async fn semantic_search_content(&self, query: &str) -> Vec<(String, f32, ContentChunk)> {
        // Generate query embedding
        let query_embedding = match self.generate_embedding(query).await {
            Ok(embedding) => embedding,
            Err(_) => return vec![],
        };
        
        // Calculate cosine similarity with all chunks
        let mut results: Vec<(String, f32, ContentChunk)> = self.vector_store.chunks
            .iter()
            .map(|(id, chunk)| {
                let similarity = self.cosine_similarity(&query_embedding, &chunk.embedding);
                (id.clone(), similarity, chunk.clone())
            })
            .collect();
        
        // Sort by similarity (highest first) and take top 5
        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        results.truncate(5);
        
        results
    }

    fn cosine_similarity(&self, a: &[f32], b: &[f32]) -> f32 {
        if a.len() != b.len() {
            return 0.0;
        }
        
        let dot_product: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
        let norm_a: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
        let norm_b: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
        
        if norm_a == 0.0 || norm_b == 0.0 {
            0.0
        } else {
            dot_product / (norm_a * norm_b)
        }
    }

    fn format_search_results(&self, query: &str, results: &[(String, f32, ContentChunk)]) -> String {
        if results.is_empty() {
            return format!("🔍 **No relevant content found for:** \"{}\"\n\nTry different keywords or add more books to the knowledge base.", query);
        }
        
        let mut formatted = format!("🔍 **Semantic Search Results for:** \"{}\"\n\n", query);
        
        for (i, (_, similarity, chunk)) in results.iter().enumerate() {
            let (source_title, source_info) = match chunk.metadata.source_type {
                SourceType::Book => {
                    let book_title = self.book_library.books
                        .values()
                        .find(|book| book.embedding_id.as_ref().map(|id| id.starts_with(&chunk.metadata.source_id)).unwrap_or(false))
                        .map(|book| book.title.as_str())
                        .unwrap_or("Unknown Book");
                    (book_title.to_string(), format!("Book: {}", chunk.metadata.source_id))
                }
                SourceType::Web => {
                    let web_source = self.web_sources.get(&chunk.metadata.source_id);
                    let title = web_source.map(|ws| ws.title.as_str()).unwrap_or("Unknown Web Source");
                    let url_info = chunk.metadata.url.as_ref().map(|u| format!("URL: {}", u)).unwrap_or_else(|| "Web Source".to_string());
                    (title.to_string(), url_info)
                }
            };
            
            formatted.push_str(&format!(
                "### {}. {} (Relevance: {:.1}%)\n**Source:** {}\n**Content Type:** {}\n\n{}\n\n---\n\n",
                i + 1,
                source_title,
                similarity * 100.0,
                source_info,
                chunk.metadata.content_type,
                chunk.content.chars().take(300).collect::<String>() + if chunk.content.len() > 300 { "..." } else { "" }
            ));
        }
        
        formatted.push_str("💡 **How to use these insights:**\n• Apply the concepts to your current situation\n• Combine insights from multiple sources\n• Reference specific frameworks in decision-making\n• Use as context for strategic planning");
        
        formatted
    }

    // Web content processing methods
    async fn fetch_wikipedia_article(&self, title: &str) -> Result<WebSource, String> {
        let encoded_title = urlencoding::encode(title);
        let url = format!("https://en.wikipedia.org/api/rest_v1/page/summary/{}", encoded_title);
        
        let client = reqwest::Client::new();
        let response = client.get(&url)
            .header("User-Agent", "Kaya-MCP-Server/1.0")
            .send()
            .await
            .map_err(|e| format!("Failed to fetch Wikipedia summary: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("Wikipedia API returned status: {}", response.status()));
        }
        
        let summary_data: Value = response.json()
            .await
            .map_err(|e| format!("Failed to parse Wikipedia response: {}", e))?;
        
        let title = summary_data.get("title")
            .and_then(|t| t.as_str())
            .unwrap_or(title)
            .to_string();
        
        let extract = summary_data.get("extract")
            .and_then(|e| e.as_str())
            .unwrap_or("")
            .to_string();
        
        let wikipedia_url = summary_data.get("content_urls")
            .and_then(|urls| urls.get("desktop"))
            .and_then(|desktop| desktop.get("page"))
            .and_then(|page| page.as_str())
            .unwrap_or(&format!("https://en.wikipedia.org/wiki/{}", encoded_title))
            .to_string();
        
        // Extract key topics from the content
        let key_topics = self.extract_key_topics(&extract);
        
        Ok(WebSource {
            id: format!("wikipedia_{}", title.to_lowercase().replace(" ", "_")),
            url: wikipedia_url,
            title,
            source_type: WebSourceType::Wikipedia,
            content: extract,
            summary: None,
            key_topics,
            last_updated: chrono::Utc::now().to_rfc3339(),
            embedding_id: None,
        })
    }

    async fn fetch_web_content(&self, url: &str) -> Result<WebSource, String> {
        let client = reqwest::Client::new();
        let response = client.get(url)
            .header("User-Agent", "Kaya-MCP-Server/1.0")
            .send()
            .await
            .map_err(|e| format!("Failed to fetch URL: {}", e))?;
        
        if !response.status().is_success() {
            return Err(format!("HTTP error: {}", response.status()));
        }
        
        let html_content = response.text()
            .await
            .map_err(|e| format!("Failed to read response: {}", e))?;
        
        let document = Html::parse_document(&html_content);
        
        // Extract title
        let title_selector = Selector::parse("title").unwrap();
        let title = document.select(&title_selector)
            .next()
            .map(|element| element.inner_html())
            .unwrap_or_else(|| url.to_string());
        
        // Extract main content (try multiple selectors)
        let content_selectors = [
            "article", "main", ".content", "#content", 
            ".post-content", ".entry-content", "p"
        ];
        
        let mut content = String::new();
        for selector_str in &content_selectors {
            if let Ok(selector) = Selector::parse(selector_str) {
                for element in document.select(&selector) {
                    content.push_str(&element.text().collect::<Vec<_>>().join(" "));
                    content.push('\n');
                }
                if !content.trim().is_empty() {
                    break;
                }
            }
        }
        
        if content.trim().is_empty() {
            content = document.root_element().text().collect::<Vec<_>>().join(" ");
        }
        
        // Determine source type based on URL
        let source_type = self.classify_url(url);
        let key_topics = self.extract_key_topics(&content);
        
        Ok(WebSource {
            id: format!("web_{}", url.replace("://", "_").replace("/", "_")),
            url: url.to_string(),
            title,
            source_type,
            content,
            summary: None,
            key_topics,
            last_updated: chrono::Utc::now().to_rfc3339(),
            embedding_id: None,
        })
    }

    fn classify_url(&self, url: &str) -> WebSourceType {
        if url.contains("wikipedia.org") {
            WebSourceType::Wikipedia
        } else if url.contains("news") || url.contains("bbc.") || url.contains("cnn.") {
            WebSourceType::News
        } else if url.contains("blog") || url.contains("medium.") {
            WebSourceType::Blog
        } else if url.contains("docs") || url.contains("documentation") {
            WebSourceType::Documentation
        } else if url.contains("arxiv") || url.contains("research") {
            WebSourceType::Research
        } else {
            WebSourceType::Other("general".to_string())
        }
    }

    fn extract_key_topics(&self, content: &str) -> Vec<String> {
        // Simple keyword extraction - in production would use NLP
        let words: Vec<&str> = content.split_whitespace().collect();
        let mut topic_counts: HashMap<String, usize> = HashMap::new();
        
        for word in words {
            let clean_word = word.to_lowercase()
                .trim_matches(|c: char| !c.is_alphabetic())
                .to_string();
            
            if clean_word.len() > 4 && !is_stop_word(&clean_word) {
                *topic_counts.entry(clean_word).or_insert(0) += 1;
            }
        }
        
        let mut topics: Vec<(String, usize)> = topic_counts.into_iter().collect();
        topics.sort_by(|a, b| b.1.cmp(&a.1));
        
        topics.into_iter()
            .take(5)
            .map(|(word, _)| word)
            .collect()
    }

    fn parse_web_data(&self, data: &Value) -> Result<WebSource, String> {
        let url = data.get("url").and_then(|u| u.as_str()).ok_or("Missing URL")?.to_string();
        let title = data.get("title").and_then(|t| t.as_str()).ok_or("Missing title")?.to_string();
        
        let source_type_str = data.get("source_type").and_then(|st| st.as_str()).unwrap_or("other");
        let source_type = match source_type_str {
            "wikipedia" => WebSourceType::Wikipedia,
            "news" => WebSourceType::News,
            "blog" => WebSourceType::Blog,
            "documentation" => WebSourceType::Documentation,
            "research" => WebSourceType::Research,
            other => WebSourceType::Other(other.to_string()),
        };
        
        let key_topics = data.get("key_topics")
            .and_then(|kt| kt.as_array())
            .map(|arr| arr.iter().filter_map(|v| v.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default();
            
        let summary = data.get("summary").and_then(|s| s.as_str()).map(|s| s.to_string());
        
        Ok(WebSource {
            id: format!("web_{}", title.to_lowercase().replace(" ", "_")),
            url,
            title,
            source_type,
            content: summary.clone().unwrap_or_default(),
            summary,
            key_topics,
            last_updated: chrono::Utc::now().to_rfc3339(),
            embedding_id: None,
        })
    }

    async fn process_web_content(&mut self, web_source: &WebSource) -> Result<usize, String> {
        let chunks = self.create_content_chunks(&web_source.content, "web_content")?;
        let mut total_chunks = 0;
        
        for (i, chunk) in chunks.iter().enumerate() {
            let embedding_id = format!("{}_{}", web_source.id, i);
            let embedding = self.generate_embedding(chunk).await?;
            
            let content_chunk = ContentChunk {
                id: embedding_id.clone(),
                content: chunk.clone(),
                embedding: embedding,
                metadata: ChunkMetadata {
                    source_id: web_source.id.clone(),
                    source_type: SourceType::Web,
                    chunk_index: i,
                    content_type: "web_content".to_string(),
                    word_count: chunk.split_whitespace().count(),
                    chapter: None,
                    section: None,
                    url: Some(web_source.url.clone()),
                    topic: web_source.key_topics.first().cloned().unwrap_or("general".to_string()),
                    relevance_keywords: web_source.key_topics.clone(),
                },
            };
            
            self.vector_store.add_chunk(embedding_id, content_chunk);
            total_chunks += 1;
        }
        
        Ok(total_chunks)
    }
}

fn is_stop_word(word: &str) -> bool {
    matches!(word, "the" | "and" | "or" | "but" | "in" | "on" | "at" | "to" | "for" | "of" | "with" | "by" | "from" | "about" | "into" | "through" | "during" | "before" | "after" | "above" | "below" | "between" | "among" | "this" | "that" | "these" | "those" | "a" | "an" | "is" | "are" | "was" | "were" | "be" | "been" | "being" | "have" | "has" | "had" | "do" | "does" | "did" | "will" | "would" | "could" | "should")
}


#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_target(false)
        .with_thread_ids(false)
        .with_file(false)
        .with_line_number(false)
        .with_writer(std::io::stderr)
        .init();
    
    eprintln!("Starting Agentic MCP Server");
    
    let mut server = AgenticMCPServer::new()
        .context("Failed to create MCP server")?;
    
    let stdin = tokio::io::stdin();
    let stdout = tokio::io::stdout();
    
    let reader = tokio::io::BufReader::new(stdin);
    let mut reader = FramedRead::new(reader, LinesCodec::new());
    let mut writer = FramedWrite::new(stdout, LinesCodec::new());
    
    eprintln!("MCP Server ready for JSON-RPC communication");
    
    while let Some(line) = reader.next().await {
        match line {
            Ok(line) => {
                if line.trim().is_empty() {
                    continue;
                }
                
                match serde_json::from_str::<JsonRpcRequest>(&line) {
                    Ok(request) => {
                        if let Some(response) = server.handle_request(request).await {
                            match serde_json::to_string(&response) {
                                Ok(response_json) => {
                                    if let Err(e) = writer.send(response_json).await {
                                        eprintln!("Failed to send response: {}", e);
                                        break;
                                    }
                                }
                                Err(e) => {
                                    eprintln!("Failed to serialize response: {}", e);
                                }
                            }
                        }
                    }
                    Err(e) => {
                        eprintln!("Failed to parse JSON-RPC request: {}", e);
                        let error_response = JsonRpcResponse {
                            jsonrpc: "2.0".to_string(),
                            id: None,
                            result: None,
                            error: Some(JsonRpcError {
                                code: -32700,
                                message: "Parse error".to_string(),
                                data: Some(json!({"details": e.to_string()})),
                            }),
                        };
                        
                        if let Ok(error_json) = serde_json::to_string(&error_response) {
                            let _ = writer.send(error_json).await;
                        }
                    }
                }
            }
            Err(e) => {
                error!("Failed to read line: {}", e);
                break;
            }
        }
    }
    
    info!("MCP Server shutting down");
    Ok(())
}
