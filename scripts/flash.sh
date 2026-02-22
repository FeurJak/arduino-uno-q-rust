#!/bin/bash
#
# Flash script for Arduino Uno Q (STM32U585)
#
# This script flashes firmware to the Arduino Uno Q board via ADB.
# The QRB2210 MPU acts as an SWD debug adapter for the STM32U585 MCU.
#
# Usage:
#   ./scripts/flash.sh <firmware.elf>
#   ./scripts/flash.sh build/zephyr/zephyr.elf
#
# Requirements:
#   - ADB (Android Debug Bridge) installed on host
#   - Arduino Uno Q connected via USB-C
#   - QRB2210_swd.cfg present on the board at /home/arduino/

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
CYAN='\033[0;36m'
NC='\033[0m' # No Color

# Configuration
REMOTE_ELF="/home/arduino/zephyr.elf"
OPENOCD_BIN="/opt/openocd/bin/openocd"
OPENOCD_SCRIPTS="/opt/openocd/share/openocd/scripts"
OPENOCD_CFG_DIR="/opt/openocd"
SWD_CFG="/home/arduino/QRB2210_swd.cfg"
STM32_CFG="/opt/openocd/stm32u5x.cfg"

# Show usage
usage() {
    echo "Usage: $0 <firmware.elf>"
    echo ""
    echo "Flash firmware to Arduino Uno Q via ADB"
    echo ""
    echo "Arguments:"
    echo "  firmware.elf    Path to the ELF file to flash"
    echo ""
    echo "Examples:"
    echo "  $0 build/zephyr/zephyr.elf"
    echo "  $0 output/zephyr.elf"
    exit 1
}

# Check arguments
if [ -z "$1" ]; then
    usage
fi

FIRMWARE="$1"

# Check if firmware file exists
if [ ! -f "$FIRMWARE" ]; then
    echo -e "${RED}Error: Firmware file not found: $FIRMWARE${NC}"
    exit 1
fi

# Check if ADB is available
if ! command -v adb &> /dev/null; then
    echo -e "${RED}Error: ADB is not installed${NC}"
    echo "Install via: brew install android-platform-tools (macOS)"
    echo "         or: sudo apt install adb (Linux)"
    exit 1
fi

# Check if device is connected
if ! adb devices | grep -q "device$"; then
    echo -e "${RED}Error: No ADB device found${NC}"
    echo "Make sure the Arduino Uno Q is connected via USB-C"
    exit 1
fi

echo -e "${CYAN}Flashing Arduino Uno Q...${NC}"

# Push firmware to board
echo -e "${YELLOW}Pushing firmware to board...${NC}"
adb push "$FIRMWARE" "$REMOTE_ELF"

# Flash via OpenOCD
echo -e "${YELLOW}Flashing via OpenOCD...${NC}"
adb shell "$OPENOCD_BIN \
    -s $OPENOCD_SCRIPTS \
    -s $OPENOCD_CFG_DIR \
    -f $SWD_CFG \
    -f $STM32_CFG \
    -c 'program $REMOTE_ELF verify reset exit'"

echo -e "${GREEN}Flash complete!${NC}"
