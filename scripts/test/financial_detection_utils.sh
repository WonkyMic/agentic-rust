#!/bin/bash

# Dynamic Financial Data Detection Utility
# This script detects actual financial values from CLI output
# Can be sourced by other test scripts for dynamic testing

# Function to detect actual values from CLI output
detect_financial_values() {
    echo "[INFO] Detecting actual financial values from CLI output..."
    
    # Get init output to extract financial data
    local init_output=$(cargo run --bin agentic init 2>/dev/null)
    local status_output=$(cargo run --bin agentic status 2>/dev/null)
    local fire_report=$(cargo run --bin agentic report --report-type fire 2>/dev/null)
    
    if [ $? -ne 0 ] || [ -z "$init_output" ]; then
        echo "[ERROR] Failed to get CLI command outputs"
        return 1
    fi
    
    # Extract current age
    export DETECTED_CURRENT_AGE=$(echo "$init_output" | grep -o "Age: [0-9]*" | grep -o "[0-9]*")
    
    # Extract target retirement age  
    export DETECTED_TARGET_AGE=$(echo "$init_output" | grep -o "Target retirement: [0-9]*" | grep -o "[0-9]*")
    
    # Extract net worth (try multiple sources)
    export DETECTED_NET_WORTH=$(echo "$init_output" | grep -o "Net worth: \$[0-9,]*" | grep -o "[0-9,]*" | tr -d ',' | head -1)
    if [ -z "$DETECTED_NET_WORTH" ]; then
        export DETECTED_NET_WORTH=$(echo "$status_output" | grep -o "Net worth: \$[0-9,]*" | grep -o "[0-9,]*" | tr -d ',' | head -1)
    fi
    
    # Extract FIRE number
    export DETECTED_FIRE_TARGET=$(echo "$init_output" | grep -o "FIRE number: \$[0-9,]*" | grep -o "[0-9,]*" | tr -d ',' | head -1)
    if [ -z "$DETECTED_FIRE_TARGET" ]; then
        export DETECTED_FIRE_TARGET=$(echo "$fire_report" | grep -o "FIRE number (25x): \$[0-9,]*" | grep -o "[0-9,]*" | tr -d ',' | head -1)
    fi
    
    # Extract progress percentage
    export DETECTED_PROGRESS=$(echo "$init_output" | grep -o "Progress: [0-9.]*%" | grep -o "[0-9.]*" | head -1)
    if [ -z "$DETECTED_PROGRESS" ]; then
        export DETECTED_PROGRESS=$(echo "$status_output" | grep -o "Progress: [0-9.]*%" | grep -o "[0-9.]*" | head -1)
    fi
    
    # Extract monthly savings from status/fire report (more reliable)
    export DETECTED_MONTHLY_SAVINGS=$(echo "$status_output" | grep -o "Required monthly savings: \$[0-9,]*" | grep -o "[0-9,]*" | tr -d ',' | head -1)
    if [ -z "$DETECTED_MONTHLY_SAVINGS" ]; then
        export DETECTED_MONTHLY_SAVINGS=$(echo "$fire_report" | grep -o "Required monthly savings: \$[0-9,]*" | grep -o "[0-9,]*" | tr -d ',' | head -1)
    fi
    if [ -z "$DETECTED_MONTHLY_SAVINGS" ]; then
        export DETECTED_MONTHLY_SAVINGS=$(echo "$init_output" | grep -o "Required Monthly Savings: \$[0-9,]*" | grep -o "[0-9,]*" | tr -d ',' | head -1)
    fi
    
    # Format some values for display
    export DETECTED_NET_WORTH_FORMATTED=$(printf "%'d" $DETECTED_NET_WORTH 2>/dev/null || echo $DETECTED_NET_WORTH)
    export DETECTED_FIRE_TARGET_FORMATTED=$(printf "%'d" $DETECTED_FIRE_TARGET 2>/dev/null || echo $DETECTED_FIRE_TARGET)
    export DETECTED_MONTHLY_SAVINGS_FORMATTED=$(printf "%'d" $DETECTED_MONTHLY_SAVINGS 2>/dev/null || echo $DETECTED_MONTHLY_SAVINGS)
    
    echo "[INFO] Detected financial values:"
    echo "  Current Age: $DETECTED_CURRENT_AGE"
    echo "  Target Retirement Age: $DETECTED_TARGET_AGE"
    echo "  Net Worth: \$$DETECTED_NET_WORTH_FORMATTED"
    echo "  FIRE Target: \$$DETECTED_FIRE_TARGET_FORMATTED"
    echo "  Progress: $DETECTED_PROGRESS%"
    echo "  Monthly Savings Required: \$$DETECTED_MONTHLY_SAVINGS_FORMATTED"
    
    # Validate that we got the essential values
    if [ -z "$DETECTED_NET_WORTH" ] || [ -z "$DETECTED_FIRE_TARGET" ] || [ -z "$DETECTED_PROGRESS" ]; then
        echo "[ERROR] Failed to detect essential financial values"
        echo "Net Worth: '$DETECTED_NET_WORTH', FIRE Target: '$DETECTED_FIRE_TARGET', Progress: '$DETECTED_PROGRESS'"
        return 1
    fi
    
    echo "[INFO] Financial value detection completed successfully"
    return 0
}

# Function to get formatted values for display in test output
get_display_values() {
    if [ -n "$DETECTED_NET_WORTH" ]; then
        echo "Current Data (detected from CLI):"
        echo "  Age: $DETECTED_CURRENT_AGE → $DETECTED_TARGET_AGE"
        echo "  Net Worth: \$$DETECTED_NET_WORTH_FORMATTED"
        echo "  FIRE Target: \$$DETECTED_FIRE_TARGET_FORMATTED"
        echo "  Progress: $DETECTED_PROGRESS%"
        echo "  Monthly Savings: \$$DETECTED_MONTHLY_SAVINGS_FORMATTED"
    else
        echo "No financial values detected. Run detect_financial_values first."
    fi
}

# Function to check if values are available
check_detected_values() {
    local missing=()
    
    [ -z "$DETECTED_CURRENT_AGE" ] && missing+=("current_age")
    [ -z "$DETECTED_TARGET_AGE" ] && missing+=("target_age")
    [ -z "$DETECTED_NET_WORTH" ] && missing+=("net_worth")
    [ -z "$DETECTED_FIRE_TARGET" ] && missing+=("fire_target")
    [ -z "$DETECTED_PROGRESS" ] && missing+=("progress")
    [ -z "$DETECTED_MONTHLY_SAVINGS" ] && missing+=("monthly_savings")
    
    if [ ${#missing[@]} -gt 0 ]; then
        echo "[WARNING] Missing detected values: ${missing[*]}"
        return 1
    else
        echo "[INFO] All financial values successfully detected"
        return 0
    fi
}

# If script is run directly (not sourced), run detection
if [ "${BASH_SOURCE[0]}" = "${0}" ]; then
    echo "🔍 Financial Data Detection Utility"
    echo "===================================="
    
    if [ ! -f "Cargo.toml" ]; then
        echo "[ERROR] Not in agentic-rust project directory"
        exit 1
    fi
    
    if ! cargo build --bin agentic > /dev/null 2>&1; then
        echo "[ERROR] Project build failed"
        exit 1
    fi
    
    if detect_financial_values; then
        echo ""
        get_display_values
        echo ""
        echo "Values are now available as environment variables:"
        echo "  DETECTED_CURRENT_AGE=$DETECTED_CURRENT_AGE"
        echo "  DETECTED_TARGET_AGE=$DETECTED_TARGET_AGE"
        echo "  DETECTED_NET_WORTH=$DETECTED_NET_WORTH"
        echo "  DETECTED_FIRE_TARGET=$DETECTED_FIRE_TARGET"
        echo "  DETECTED_PROGRESS=$DETECTED_PROGRESS"
        echo "  DETECTED_MONTHLY_SAVINGS=$DETECTED_MONTHLY_SAVINGS"
        echo ""
        echo "To use in other scripts:"
        echo "  source scripts/test/financial_detection_utils.sh"
        echo "  detect_financial_values"
    else
        echo "[ERROR] Failed to detect financial values"
        exit 1
    fi
fi
