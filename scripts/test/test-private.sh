#!/bin/bash
# Private Directory System Test Script
# Tests all components of the private directory system

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
PRIVATE_DIR="$PROJECT_ROOT/private"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Test counters
TESTS_RUN=0
TESTS_PASSED=0
TESTS_FAILED=0

# Logging functions
log_info() { echo -e "${BLUE}[INFO]${NC} $1"; }
log_success() { echo -e "${GREEN}[PASS]${NC} $1"; }
log_fail() { echo -e "${RED}[FAIL]${NC} $1"; }
log_warn() { echo -e "${YELLOW}[WARN]${NC} $1"; }

# Test helper functions
run_test() {
    local test_name="$1"
    local test_command="$2"
    
    TESTS_RUN=$((TESTS_RUN + 1))
    log_info "Running test: $test_name"
    
    if eval "$test_command"; then
        TESTS_PASSED=$((TESTS_PASSED + 1))
        log_success "$test_name"
        return 0
    else
        TESTS_FAILED=$((TESTS_FAILED + 1))
        log_fail "$test_name"
        return 1
    fi
}

# Test directory structure
test_directory_structure() {
    local directories=(
        "organizational"
        "personas/kaya"
        "knowledge/documents"
        "knowledge/embeddings"
        "knowledge/cache"
        "memory/conversation_history"
        "memory/session_data" 
        "memory/decision_logs"
        "configurations/claude_desktop"
        "configurations/ide_integrations"
        "data/database_backups"
        "data/export_archives"
        "data/logs"
    )
    
    for dir in "${directories[@]}"; do
        if [ ! -d "$PRIVATE_DIR/$dir" ]; then
            log_fail "Directory missing: $dir"
            return 1
        fi
    done
    
    log_success "All required directories exist"
    return 0
}

# Test file permissions
test_file_permissions() {
    # Check private directory permissions (should be 700)
    local private_perms=$(stat -c "%a" "$PRIVATE_DIR" 2>/dev/null || stat -f "%A" "$PRIVATE_DIR" 2>/dev/null || echo "unknown")
    if [ "$private_perms" != "700" ]; then
        log_fail "Private directory permissions incorrect: $private_perms (expected 700)"
        return 1
    fi
    
    # Check that all files are readable only by owner
    local bad_files=$(find "$PRIVATE_DIR" -type f ! -perm 600 2>/dev/null | head -5)
    if [ -n "$bad_files" ]; then
        log_fail "Files with incorrect permissions found: $bad_files"
        return 1
    fi
    
    log_success "File permissions are secure"
    return 0
}

# Test organizational configuration files
test_organizational_files() {
    local required_files=(
        "organizational/mission_statement.toml"
        "organizational/financial_profile.json"
        "organizational/character_development.json"
    )
    
    for file in "${required_files[@]}"; do
        if [ ! -f "$PRIVATE_DIR/$file" ]; then
            log_fail "Required file missing: $file"
            return 1
        fi
        
        # Check if file is not empty
        if [ ! -s "$PRIVATE_DIR/$file" ]; then
            log_fail "Required file is empty: $file"
            return 1
        fi
    done
    
    # Validate TOML syntax for mission statement
    if command -v python3 >/dev/null 2>&1; then
        python3 -c "
import toml
try:
    with open('$PRIVATE_DIR/organizational/mission_statement.toml', 'r') as f:
        toml.load(f)
    print('TOML syntax valid')
except Exception as e:
    print(f'TOML syntax error: {e}')
    exit(1)
        " 2>/dev/null || {
            log_warn "Could not validate TOML syntax (python3-toml not available)"
        }
    fi
    
    # Validate JSON syntax for other files
    if command -v python3 >/dev/null 2>&1; then
        for json_file in "financial_profile.json" "character_development.json"; do
            python3 -c "
import json
try:
    with open('$PRIVATE_DIR/organizational/$json_file', 'r') as f:
        json.load(f)
    print('JSON syntax valid: $json_file')
except Exception as e:
    print(f'JSON syntax error in $json_file: {e}')
    exit(1)
            " 2>/dev/null || {
                log_fail "JSON syntax error in $json_file"
                return 1
            }
        done
    fi
    
    log_success "Organizational configuration files are valid"
    return 0
}

# Test Kaya persona files
test_kaya_persona() {
    local kaya_files=(
        "personas/kaya/personality.toml"
        "personas/kaya/memory.json"
        "personas/kaya/knowledge_base.json"
    )
    
    for file in "${kaya_files[@]}"; do
        if [ ! -f "$PRIVATE_DIR/$file" ]; then
            log_fail "Kaya file missing: $file"
            return 1
        fi
        
        if [ ! -s "$PRIVATE_DIR/$file" ]; then
            log_fail "Kaya file is empty: $file"
            return 1
        fi
    done
    
    # Validate JSON files
    if command -v python3 >/dev/null 2>&1; then
        for json_file in "memory.json" "knowledge_base.json"; do
            python3 -c "
import json
try:
    with open('$PRIVATE_DIR/personas/kaya/$json_file', 'r') as f:
        data = json.load(f)
    print('JSON syntax valid: $json_file')
except Exception as e:
    print(f'JSON syntax error in $json_file: {e}')
    exit(1)
            " 2>/dev/null || {
                log_fail "JSON syntax error in Kaya $json_file"
                return 1
            }
        done
    fi
    
    log_success "Kaya persona files are valid"
    return 0
}

# Test API configuration
test_api_configuration() {
    local api_file="$PRIVATE_DIR/configurations/api_keys.toml"
    
    if [ ! -f "$api_file" ]; then
        log_fail "API keys file missing: $api_file"
        return 1
    fi
    
    # Check for required sections
    local required_sections=("ollama" "embedding_services" "security")
    for section in "${required_sections[@]}"; do
        if ! grep -q "^\[$section\]" "$api_file"; then
            log_fail "Missing section in API config: [$section]"
            return 1
        fi
    done
    
    # Validate TOML syntax
    if command -v python3 >/dev/null 2>&1; then
        python3 -c "
import toml
try:
    with open('$api_file', 'r') as f:
        config = toml.load(f)
    
    # Check for security keys
    if 'security' in config:
        security = config['security']
        if not security.get('jwt_secret') or security['jwt_secret'] in ['', 'change_this_jwt_secret']:
            print('Warning: Default JWT secret detected')
        if not security.get('encryption_key') or security['encryption_key'] in ['', 'change_this_encryption_key']:
            print('Warning: Default encryption key detected')
    
    print('API configuration valid')
except Exception as e:
    print(f'API configuration error: {e}')
    exit(1)
        " 2>/dev/null || {
            log_fail "API configuration validation failed"
            return 1
        }
    fi
    
    log_success "API configuration is valid"
    return 0
}

# Test Claude Desktop configuration
test_claude_config() {
    local claude_file="$PRIVATE_DIR/configurations/claude_desktop/claude_desktop_config.json"
    
    if [ ! -f "$claude_file" ]; then
        log_fail "Claude Desktop config missing: $claude_file"
        return 1
    fi
    
    # Validate JSON syntax and structure
    if command -v python3 >/dev/null 2>&1; then
        python3 -c "
import json
import os
try:
    with open('$claude_file', 'r') as f:
        config = json.load(f)
    
    # Check required structure
    if 'mcpServers' not in config:
        print('Missing mcpServers section')
        exit(1)
    
    if 'agentic-financial-ai' not in config['mcpServers']:
        print('Missing agentic-financial-ai server config')
        exit(1)
    
    server_config = config['mcpServers']['agentic-financial-ai']
    
    # Check for required fields
    required_fields = ['command', 'args', 'env', 'description']
    for field in required_fields:
        if field not in server_config:
            print(f'Missing required field: {field}')
            exit(1)
    
    # Check environment variables
    env = server_config.get('env', {})
    if 'PRIVATE_CONFIG_PATH' not in env:
        print('Missing PRIVATE_CONFIG_PATH environment variable')
        exit(1)
    
    # Verify path points to our private directory
    private_path = env['PRIVATE_CONFIG_PATH']
    if not os.path.exists(private_path):
        print(f'PRIVATE_CONFIG_PATH does not exist: {private_path}')
        exit(1)
    
    print('Claude Desktop configuration valid')
except Exception as e:
    print(f'Claude Desktop config error: {e}')
    exit(1)
        " 2>/dev/null || {
            log_fail "Claude Desktop configuration validation failed"
            return 1
        }
    fi
    
    log_success "Claude Desktop configuration is valid"
    return 0
}

# Test Git exclusion
test_git_exclusion() {
    if [ ! -f "$PROJECT_ROOT/.gitignore" ]; then
        log_warn "No .gitignore file found"
        return 0
    fi
    
    # Check if private directory is excluded
    if ! grep -q "^private/" "$PROJECT_ROOT/.gitignore" && ! grep -q "^/private/" "$PROJECT_ROOT/.gitignore"; then
        log_fail "Private directory not excluded in .gitignore"
        return 1
    fi
    
    # Test that git would ignore the private directory
    if command -v git >/dev/null 2>&1 && [ -d "$PROJECT_ROOT/.git" ]; then
        if git check-ignore "$PRIVATE_DIR" >/dev/null 2>&1; then
            log_success "Private directory properly excluded from Git"
            return 0
        else
            log_fail "Private directory not properly excluded from Git"
            return 1
        fi
    else
        log_warn "Cannot test Git exclusion (not a Git repository or Git not available)"
        return 0
    fi
}

# Test FIRE calculations
test_fire_calculations() {
    local financial_file="$PRIVATE_DIR/organizational/financial_profile.json"
    
    if [ ! -f "$financial_file" ]; then
        log_fail "Financial profile missing for FIRE calculation test"
        return 1
    fi
    
    if command -v python3 >/dev/null 2>&1; then
        python3 -c "
import json
import sys

try:
    with open('$financial_file', 'r') as f:
        profile = json.load(f)
    
    fp = profile['financial_profile']
    fire_target = fp['fire_target']
    annual_expenses = fp['annual_expenses']
    monthly_savings = fp['monthly_savings']
    
    # Basic FIRE validation
    safe_withdrawal = fire_target * 0.04
    if safe_withdrawal < annual_expenses:
        print(f'Warning: FIRE target may be insufficient. Safe withdrawal: {safe_withdrawal}, Annual expenses: {annual_expenses}')
    
    # Savings rate validation
    if 'savings_rate' in fp:
        savings_rate = fp['savings_rate']
        if savings_rate <= 0 or savings_rate > 1:
            print(f'Invalid savings rate: {savings_rate}')
            sys.exit(1)
    
    # Time to FIRE validation
    if 'fire_calculation' in fp and 'years_to_fire' in fp['fire_calculation']:
        years_to_fire = fp['fire_calculation']['years_to_fire']
        if years_to_fire <= 0:
            print(f'Invalid years to FIRE: {years_to_fire}')
            sys.exit(1)
    
    print('FIRE calculations appear valid')
except Exception as e:
    print(f'FIRE calculation validation error: {e}')
    sys.exit(1)
        " || {
            log_fail "FIRE calculations validation failed"
            return 1
        }
    fi
    
    log_success "FIRE calculations are valid"
    return 0
}

# Test private config integration
test_private_config_integration() {
    local rust_config_file="$PROJECT_ROOT/core/src/private_config.rs"
    
    if [ ! -f "$rust_config_file" ]; then
        log_warn "Rust private config module not found"
        return 0
    fi
    
    # Check for key functions
    local required_functions=("load_mission_statement" "load_financial_profile" "load_kaya_persona")
    for func in "${required_functions[@]}"; do
        if ! grep -q "$func" "$rust_config_file"; then
            log_fail "Missing function in private config: $func"
            return 1
        fi
    done
    
    log_success "Private config integration looks good"
    return 0
}

# Test database integration scripts
test_database_scripts() {
    local db_scripts=(
        "scripts/database/install.sh"
        "scripts/database/backup.sh"
        "scripts/database/restore.sh"
    )
    
    for script in "${db_scripts[@]}"; do
        if [ ! -f "$PROJECT_ROOT/$script" ]; then
            log_fail "Database script missing: $script"
            return 1
        fi
        
        if [ ! -x "$PROJECT_ROOT/$script" ]; then
            log_fail "Database script not executable: $script"
            return 1
        fi
        
        # Basic syntax check
        if ! bash -n "$PROJECT_ROOT/$script" 2>/dev/null; then
            log_fail "Syntax error in database script: $script"
            return 1
        fi
    done
    
    log_success "Database integration scripts are valid"
    return 0
}

# Main test execution
main() {
    echo "🧪 Agentic Organization Private Directory System Tests"
    echo "====================================================="
    echo ""
    
    if [ ! -d "$PRIVATE_DIR" ]; then
        log_fail "Private directory does not exist: $PRIVATE_DIR"
        echo "Please run ./scripts/setup-private.sh first"
        exit 1
    fi
    
    log_info "Testing private directory system..."
    echo ""
    
    # Run all tests
    run_test "Directory Structure" "test_directory_structure"
    run_test "File Permissions" "test_file_permissions"
    run_test "Organizational Files" "test_organizational_files"
    run_test "Kaya Persona" "test_kaya_persona"
    run_test "API Configuration" "test_api_configuration"
    run_test "Claude Desktop Config" "test_claude_config"
    run_test "Git Exclusion" "test_git_exclusion"
    run_test "FIRE Calculations" "test_fire_calculations"
    run_test "Private Config Integration" "test_private_config_integration"
    run_test "Database Scripts" "test_database_scripts"
    
    echo ""
    echo "📊 Test Results Summary"
    echo "======================="
    echo "Tests run: $TESTS_RUN"
    echo "Passed: $TESTS_PASSED"
    echo "Failed: $TESTS_FAILED"
    
    if [ $TESTS_FAILED -eq 0 ]; then
        log_success "All tests passed! ✅"
        echo ""
        echo "🎉 Your private directory system is properly configured and ready to use!"
        echo ""
        echo "Next steps:"
        echo "1. Run the application: docker-compose up -d"
        echo "2. Test database installation: ./scripts/database/install.sh"
        echo "3. Configure Claude Desktop with your private config"
        echo "4. Start using Kaya for strategic planning!"
        exit 0
    else
        log_fail "Some tests failed! ❌"
        echo ""
        echo "Please review the failures above and fix any issues."
        echo "You may need to re-run ./scripts/setup-private.sh"
        exit 1
    fi
}

# Show help if requested
if [[ "$1" == "--help" || "$1" == "-h" ]]; then
    echo "Agentic Organization Private Directory System Test Script"
    echo ""
    echo "This script validates the private directory setup and configuration."
    echo ""
    echo "Usage:"
    echo "  $0              # Run all tests"
    echo "  $0 --help      # Show this help message"
    echo ""
    echo "Tests performed:"
    echo "  • Directory structure validation"
    echo "  • File permissions and security"
    echo "  • Configuration file syntax and content"
    echo "  • Kaya persona setup"
    echo "  • API and Claude Desktop configuration"
    echo "  • Git exclusion validation"
    echo "  • FIRE calculations verification"
    echo "  • Integration with Rust codebase"
    echo "  • Database scripts validation"
    echo ""
    echo "Prerequisites:"
    echo "  • Private directory must be set up (run setup-private.sh first)"
    echo "  • Python3 with json/toml modules (optional, for validation)"
    echo "  • Git (optional, for exclusion testing)"
    exit 0
fi

# Execute main function
main "$@"
