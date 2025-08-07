use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing::error;
use std::io::{self, Write};

use agentic_orchestrator::{BootstrapManager, AgenticOrchestrator};

#[derive(Parser)]
#[command(name = "agentic")]
#[command(about = "Agentic Organization CLI - Your AI-powered COO assistant")]
#[command(version = "0.1.0")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Initialize the agentic organization
    Init {
        /// Skip interactive setup
        #[arg(short, long)]
        quiet: bool,
    },
    /// Start the agentic organization
    Start {
        /// Enable interactive mode
        #[arg(short, long)]
        interactive: bool,
    },
    /// Get status of the organization
    Status,
    /// Generate reports
    Report {
        /// Type of report to generate
        #[arg(short, long, default_value = "overview")]
        report_type: String,
    },
    /// Interactive session with the organization
    Interactive,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Init { quiet } => {
            init_organization(quiet).await?;
        }
        Commands::Start { interactive } => {
            start_organization(interactive).await?;
        }
        Commands::Status => {
            show_status().await?;
        }
        Commands::Report { report_type } => {
            generate_report(&report_type).await?;
        }
        Commands::Interactive => {
            interactive_session().await?;
        }
    }

    Ok(())
}

async fn init_organization(quiet: bool) -> Result<()> {
    println!("🚀 Initializing Agentic Organization...\n");

    if !quiet {
        println!("Welcome to your personal Agentic Organization!");
        println!("This system will help you achieve your FIRE goals while building");
        println!("sustainable solutions for your community.\n");
        
        println!("Your current profile:");
        println!("• Age: 33, Target retirement: 40");
        println!("• Assets: $1,000,000");
        println!("• Liabilities: $150,000");
        println!("• Target income replacement: $150,000/year");
        println!("• Net worth: $850,000");
        println!("• FIRE number: $3,750,000 (25x rule)");
        println!("• Progress: 22.7%\n");
    }

    // Initialize the bootstrap manager
    let bootstrap = BootstrapManager::new().await?;
    
    // Validate the initialization
    let validation = bootstrap.validate_bootstrap().await?;
    
    if validation.overall_ready {
        println!("✅ Organization initialized successfully!");
        
        if !quiet {
            let fire_summary = bootstrap.get_fire_progress_summary().await?;
            println!("\n{}", fire_summary);
            
            println!("\nDepartments created:");
            println!("📊 Statistics - Metrics, analytics & decision support");
            println!("📚 Archive - Knowledge management & documentation");
            println!("🔬 Research - R&D and technical research");
            println!("⚙️ Operations - Day-to-day execution & process management");
            println!("🛠️ Product - Solution development & delivery");
            println!("🤝 Community - External engagement & family time optimization");
            
            println!("\nNext steps:");
            println!("1. Run 'agentic start --interactive' to begin");
            println!("2. All departments will start in learning mode");
            println!("3. They'll transition to action mode after collecting sufficient data");
        }
    } else {
        error!("❌ Initialization failed. Please check the logs.");
        return Err(anyhow::anyhow!("Bootstrap validation failed"));
    }

    Ok(())
}

async fn start_organization(interactive: bool) -> Result<()> {
    println!("🎯 Starting Agentic Organization...\n");

    // Initialize and start the orchestrator
    let bootstrap = BootstrapManager::new().await?;
    let mut orchestrator = AgenticOrchestrator::from_bootstrap(bootstrap).await?;
    
    orchestrator.startup().await?;
    
    println!("✅ Organization started successfully!");
    
    if interactive {
        println!("\nEntering interactive mode...");
        println!("Type 'help' for commands, 'exit' to quit\n");
        
        loop {
            print!("agentic> ");
            io::stdout().flush()?;
            
            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let input = input.trim();
            
            if input.is_empty() {
                continue;
            }
            
            if input == "exit" || input == "quit" {
                println!("Goodbye! 👋");
                break;
            }
            
            if input == "help" {
                print_help();
                continue;
            }
            
            if input == "status" {
                let status = orchestrator.get_status_report().await?;
                print_status_report(&status);
                continue;
            }
            
            // Process the input through the orchestrator
            match orchestrator.process_user_input(input.to_string()).await {
                Ok(response) => println!("🤖 {}", response),
                Err(e) => println!("❌ Error: {}", e),
            }
            
            println!(); // Add spacing
        }
    } else {
        println!("Organization is running. Use 'agentic status' to check progress.");
    }

    Ok(())
}

async fn show_status() -> Result<()> {
    println!("📊 Agentic Organization Status\n");
    
    // For now, show a placeholder status since we'd need a running instance
    println!("Phase: Bootstrap");
    println!("Departments: 6 initialized");
    println!("Mode: Learning");
    println!("\nFIRE Progress:");
    println!("• Current age: 33");
    println!("• Target retirement: 40");
    println!("• Net worth: $850,000");
    println!("• Progress: 22.7%");
    println!("• Required monthly savings: $41,667");
    
    println!("\nDepartment Status:");
    println!("📊 Statistics: Learning (0/10 observations)");
    println!("📚 Archive: Learning (0/10 observations)");
    println!("🔬 Research: Learning (0/10 observations)");
    println!("⚙️ Operations: Learning (0/10 observations)");
    println!("🛠️ Product: Learning (0/10 observations)");
    println!("🤝 Community: Learning (0/10 observations)");

    Ok(())
}

async fn generate_report(report_type: &str) -> Result<()> {
    println!("📋 Generating {} report...\n", report_type);
    
    match report_type {
        "overview" => {
            println!("🎯 Agentic Organization Overview Report");
            println!("Generated: {}\n", chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"));
            
            println!("Mission Alignment:");
            println!("• Strategic Financial Focus: FIRE by age 40 ✅");
            println!("• Educational Growth: Learning Rust & AI systems ✅");
            println!("• Community Impact: Building reusable solutions ✅");
            println!("• Value Demonstration: Honesty, Integrity, Reliability ✅");
            
            println!("\nFinancial Summary:");
            println!("• Current net worth: $850,000");
            println!("• FIRE progress: 22.7%");
            println!("• Monthly savings needed: $41,667");
            println!("• Time to FI: 7 years");
            
            println!("\nOrganizational Health:");
            println!("• Departments active: 6/6");
            println!("• System phase: Bootstrap");
            println!("• Message throughput: Learning mode");
            println!("• Decision confidence: Building baseline");
        }
        "fire" => {
            println!("💰 FIRE Progress Report");
            println!("Generated: {}\n", chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"));
            
            println!("Current Position:");
            println!("• Age: 33");
            println!("• Assets: $1,000,000");
            println!("• Liabilities: $150,000");
            println!("• Net Worth: $850,000");
            
            println!("\nFIRE Calculations:");
            println!("• Target annual income: $150,000");
            println!("• FIRE number (25x): $3,750,000");
            println!("• Current progress: 22.7%");
            println!("• Remaining needed: $2,900,000");
            
            println!("\nProjections:");
            println!("• Target retirement age: 40");
            println!("• Years remaining: 7");
            println!("• Required monthly savings: $41,667");
            println!("• Annual savings rate needed: $500,000");
        }
        "departments" => {
            println!("🏢 Department Status Report");
            println!("Generated: {}\n", chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"));
            
            let departments = [
                ("📊 Statistics", "Metrics & Decision Support", "Learning", "0/10 observations"),
                ("📚 Archive", "Knowledge Management", "Learning", "0/10 observations"),
                ("🔬 Research", "R&D & Technical Research", "Learning", "0/10 observations"), 
                ("⚙️ Operations", "Process Management", "Learning", "0/10 observations"),
                ("🛠️ Product", "Solution Development", "Learning", "0/10 observations"),
                ("🤝 Community", "Engagement & Family", "Learning", "0/10 observations"),
            ];
            
            for (name, description, mode, progress) in departments {
                println!("{}", name);
                println!("  Description: {}", description);
                println!("  Mode: {}", mode);
                println!("  Progress: {}", progress);
                println!();
            }
        }
        _ => {
            println!("❌ Unknown report type: {}", report_type);
            println!("Available reports: overview, fire, departments");
        }
    }

    Ok(())
}

async fn interactive_session() -> Result<()> {
    println!("🤖 Welcome to Interactive Agentic Organization Session");
    println!("Your AI-powered COO assistant is ready!");
    print_help();
    
    loop {
        print!("agentic> ");
        io::stdout().flush()?;
        
        let mut input = String::new();
        match io::stdin().read_line(&mut input) {
            Ok(0) => {
                // EOF reached (Ctrl+D or piped input ended)
                println!("\nSession ended. Goodbye! 👋");
                break;
            },
            Ok(_) => {
                let input = input.trim();
                
                if input.is_empty() {
                    continue;
                }
                
                if input == "exit" || input == "quit" {
                    println!("Session ended. Goodbye! 👋");
                    break;
                }
                
                match input {
                    "help" => print_help(),
                    "status" => {
                        println!("📊 Quick Status:");
                        println!("• Organization: Bootstrap phase");
                        println!("• Departments: 6 learning");
                        println!("• FIRE Progress: 22.7%");
                        println!("• Net Worth: $850,000");
                    }
                    "fire" => {
                        println!("💰 FIRE Summary:");
                        println!("• Current age: 33, Target: 40");
                        println!("• Progress: $850K / $3.75M (22.7%)");
                        println!("• Monthly savings needed: $41,667");
                        println!("• Years to FI: 7");
                    }
                    "mission" => {
                        println!("🎯 Mission Statement:");
                        println!("Transform theoretical concepts into practical applications");
                        println!("that solve real-world problems while building sustainable");
                        println!("financial independence and strengthening communities.");
                    }
                    _ => {
                        println!("🤖 Processing: '{}'", input);
                        
                        let response = if input.contains("analyze") || input.contains("metrics") {
                            "📊 Statistics Department: Analyzing request. In learning mode - collecting patterns for future analysis capabilities."
                        } else if input.contains("archive") || input.contains("save") || input.contains("document") {
                            "📚 Archive Department: Request noted. Building knowledge management patterns to better serve future archival needs."
                        } else if input.contains("research") || input.contains("learn") || input.contains("study") {
                            "🔬 Research Department: Initiating research protocol. Currently in learning mode - observing research patterns."
                        } else if input.contains("execute") || input.contains("manage") || input.contains("process") {
                            "⚙️ Operations Department: Request queued. Learning operational patterns to optimize future process management."
                        } else if input.contains("build") || input.contains("create") || input.contains("develop") {
                            "🛠️ Product Department: Development request received. Collecting requirements and building capability patterns."
                        } else if input.contains("community") || input.contains("family") || input.contains("share") {
                            "🤝 Community Department: Community engagement noted. Learning interaction patterns for future optimization."
                        } else {
                            "🤖 Request processed. All departments are currently in learning mode, observing patterns to better serve you in the future."
                        };
                        
                        println!("{}", response);
                    }
                }
            },
            Err(e) => {
                eprintln!("Error reading input: {}", e);
                break;
            }
        }
    }

    Ok(())
}

fn print_help() {
    println!("Available commands:");
    println!("  help     - Show this help message");
    println!("  status   - Show organization status");
    println!("  fire     - Show FIRE progress summary");
    println!("  mission  - Display mission statement");
    println!("  exit     - Exit the session");
    println!();
    println!("You can also ask questions like:");
    println!("  'analyze my spending patterns'");
    println!("  'research rust async patterns'");
    println!("  'create a budget tracker'");
    println!("  'archive this conversation'");
    println!("  'manage my daily tasks'");
    println!("  'optimize family time'");
}

fn print_status_report(status: &agentic_orchestrator::OrchestrationStatus) {
    println!("📊 Detailed Organization Status\n");
    
    println!("Phase: {:?}", status.current_phase);
    println!("Total Decisions Made: {}", status.total_decisions);
    println!("Successful Outcomes: {}", status.successful_outcomes);
    println!("Mission Alignment Score: {:.1}%\n", status.mission_alignment * 100.0);
    
    println!("FIRE Progress:");
    println!("• Net Worth: ${:.0}", status.fire_progress.current_net_worth.amount);
    println!("• FIRE Number: ${:.0}", status.fire_progress.fire_number.amount);
    println!("• Progress: {:.1}%", status.fire_progress.fire_percentage);
    println!("• Years Remaining: {}", status.fire_progress.years_remaining);
    println!("• Required Monthly Savings: ${:.0}\n", status.fire_progress.required_monthly_savings.amount);
    
    println!("Department Status:");
    for (dept_type, dept_info) in &status.department_status {
        let mode_desc = match &dept_info.current_mode {
            agentic_core::OperatingMode::Learning { observations_collected, confidence_score, .. } => {
                format!("Learning ({}/10 obs, {:.1}% confidence)", observations_collected, confidence_score * 100.0)
            }
            agentic_core::OperatingMode::Action { successful_decisions, performance_score, .. } => {
                format!("Action ({} decisions, {:.1}% performance)", successful_decisions, performance_score * 100.0)
            }
        };
        
        println!("  {:?}: {}", dept_type, mode_desc);
    }
}