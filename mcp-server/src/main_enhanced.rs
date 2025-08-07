use anyhow::{Context, Result};
use futures::{SinkExt, StreamExt};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use tokio_util::codec::{FramedRead, FramedWrite, LinesCodec};
use tracing::{error, info};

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
}

#[derive(Debug, Clone)]
struct BookLibrary {
    strategic_books: HashMap<String, BookProfile>,
    decision_frameworks: HashMap<String, Vec<String>>,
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
}

impl BookLibrary {
    fn new() -> Self {
        let mut library = Self {
            strategic_books: HashMap::new(),
            decision_frameworks: HashMap::new(),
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
        self.strategic_books.insert(key, book);
    }
}

impl AgenticMCPServer {
    fn new() -> Result<Self> {
        Ok(Self {
            book_library: BookLibrary::new(),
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
                    "description": "Get book recommendations and add books to Kaya's knowledge base",
                    "inputSchema": {
                        "type": "object",
                        "properties": {
                            "topic": {"type": "string", "description": "What topic you're interested in"},
                            "add_book": {
                                "type": "object",
                                "description": "Add a new book to knowledge base",
                                "properties": {
                                    "title": {"type": "string"},
                                    "author": {"type": "string"},
                                    "key_concepts": {"type": "array", "items": {"type": "string"}},
                                    "decision_frameworks": {"type": "array", "items": {"type": "string"}},
                                    "applicable_domains": {"type": "array", "items": {"type": "string"}},
                                    "strategic_insights": {"type": "array", "items": {"type": "string"}},
                                    "quotes": {"type": "array", "items": {"type": "string"}}
                                }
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
        
        // Determine domain and get relevant books
        let domain = if question_lower.contains("business") || question_lower.contains("strategy") {
            "business"
        } else if question_lower.contains("innovation") || question_lower.contains("startup") {
            "innovation"
        } else if question_lower.contains("decision") || question_lower.contains("choose") {
            "decision-making"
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
            
            format!("Hi there! 👋 So you're facing a decision - I love helping with these.\n\n**Your Question:** \"{}\"\n\n{}\n\n**Here's how I'd approach this:**\n\n**🔍 First, let's get clear on what we're really deciding.** Sometimes what feels like one big decision is actually several smaller ones. {}{}\n\n**💭 Questions worth asking yourself:**\n• What would you choose if you knew it would work out?\n• What's the worst realistic outcome, and could you handle it?\n• Will this matter in 5 years?\n• Who else is affected, and how do they feel about it?\n\n**🎯 My recommendation:**\nStart by writing down what success looks like for each option. Then sleep on it!\n\n**Next steps:**\n1. Define what \"winning\" looks like for each choice\n2. Talk to someone who's been where you want to go\n3. Set a decision date so you don't overthink it\n\nWhat feels like the biggest uncertainty for you right now?", 
                question,
                urgency_note,
                context.map(|c| format!("Given what you've told me: \"{}\"", c)).unwrap_or_else(|| "Though I'd love to know more about your specific situation!".to_string()),
                book_insights)
        } else {
            format!("🎯 **STRATEGIC ADVISORY CONSULTATION**\n\nConsultation Request: \"{}\"\n\n**Initial Assessment:**\n• **Context:** {}\n• **Timeline:** {}{}\n\n**Analytical Framework:**\n• Situation Analysis\n• Strategic Options\n• Decision Support\n• Implementation Guidance\n\n**Advisory Departments Available:**\n• Strategy: Long-term planning and vision\n• Operations: Process optimization and execution\n• Innovation: Creative solutions and emerging opportunities\n• Risk Management: Threat assessment and mitigation\n• Stakeholder Relations: Communication and engagement\n\nHow would you like to proceed with this consultation?",
                question,
                context.unwrap_or("No specific context provided"),
                timeline.unwrap_or("No timeline specified"),
                book_insights)
        }
    }

    async fn handle_books(&mut self, id: Option<Value>, arguments: Value) -> JsonRpcResponse {
        let topic = arguments.get("topic").and_then(|t| t.as_str()).unwrap_or("general");
        
        // Handle adding a new book
        if let Some(add_book_data) = arguments.get("add_book") {
            if let Ok(new_book) = self.parse_book_data(add_book_data) {
                let book_key = new_book.title.to_lowercase().replace(" ", "_");
                self.book_library.add_book(book_key.clone(), new_book.clone());
                
                return Self::success_response(id, json!({
                    "content": [{
                        "type": "text",
                        "text": format!("📚 **Book Added Successfully!**\n\n**\"{}\" by {}** has been added to my knowledge base.\n\nI can now reference this book's insights:\n• Key Concepts: {}\n• Decision Frameworks: {}\n• Strategic Insights: {}\n\nI'll incorporate these perspectives into future consultations!", 
                            new_book.title,
                            new_book.author,
                            new_book.key_concepts.join(", "),
                            new_book.decision_frameworks.join(", "),
                            new_book.strategic_insights.join("; "))
                    }]
                }));
            }
        }
        
        // Get book recommendations for topic
        let relevant_books = self.book_library.get_relevant_books(topic, "");
        let response = self.generate_book_recommendations(topic, &relevant_books);
        
        Self::success_response(id, json!({
            "content": [{"type": "text", "text": response}]
        }))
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
