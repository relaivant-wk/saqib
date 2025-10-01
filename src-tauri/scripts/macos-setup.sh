#!/bin/bash

# macOS Setup Script for rel-demo
# Installs Homebrew and BlackHole for system audio capture

set -e  # Exit on any error

echo "🍎 macOS Setup for rel-demo Audio Capture"
echo "=========================================="

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Function to print colored output
print_status() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

print_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

print_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

print_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Check if running on macOS
if [[ "$OSTYPE" != "darwin"* ]]; then
    print_error "This script is only for macOS systems"
    exit 1
fi

print_status "Checking macOS system requirements..."

# Check if Homebrew is installed
print_status "Checking if Homebrew is installed..."
if command -v brew &> /dev/null; then
    print_success "Homebrew is already installed"
    brew --version
else
    print_warning "Homebrew not found. Installing Homebrew..."
    
    # Install Homebrew
    /bin/bash -c "$(curl -fsSL https://raw.githubusercontent.com/Homebrew/install/HEAD/install.sh)"
    
    # Add Homebrew to PATH for current session
    if [[ -f "/opt/homebrew/bin/brew" ]]; then
        # Apple Silicon Mac
        eval "$(/opt/homebrew/bin/brew shellenv)"
        print_status "Added Homebrew to PATH (Apple Silicon)"
    elif [[ -f "/usr/local/bin/brew" ]]; then
        # Intel Mac
        eval "$(/usr/local/bin/brew shellenv)"
        print_status "Added Homebrew to PATH (Intel)"
    fi
    
    if command -v brew &> /dev/null; then
        print_success "Homebrew installed successfully"
        brew --version
    else
        print_error "Failed to install Homebrew"
        exit 1
    fi
fi

# Update Homebrew
print_status "Updating Homebrew..."
brew update

# Check if BlackHole is already installed
print_status "Checking if BlackHole is installed..."
if brew list blackhole-2ch &> /dev/null; then
    print_success "BlackHole 2ch is already installed"
else
    print_status "Installing BlackHole 2ch virtual audio driver..."
    
    # Install BlackHole
    brew install blackhole-2ch
    
    if brew list blackhole-2ch &> /dev/null; then
        print_success "BlackHole 2ch installed successfully"
    else
        print_error "Failed to install BlackHole 2ch"
        exit 1
    fi
fi

# Check Audio MIDI Setup instructions
print_status "Audio setup instructions:"
echo ""
echo "📋 To complete system audio capture setup:"
echo "   1. Open 'Audio MIDI Setup' app (Applications > Utilities)"
echo "   2. Click '+' button and select 'Create Multi-Output Device'"
echo "   3. Check both your speakers and 'BlackHole 2ch'"
echo "   4. Right-click the new device and 'Use This Device For Sound Output'"
echo "   5. In System Preferences > Sound, set output to the Multi-Output Device"
echo ""
echo "💡 This allows the app to capture both microphone and system audio"
echo ""

# Prompt for reboot
echo ""
print_warning "A reboot is recommended to ensure BlackHole driver is properly loaded"
echo ""
read -p "Would you like to reboot now? (y/N): " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    print_status "Rebooting system in 5 seconds..."
    sleep 5
    sudo reboot
else
    print_status "Reboot skipped. Please reboot manually when convenient."
    echo ""
    print_success "Setup complete! You can now run the application."
fi