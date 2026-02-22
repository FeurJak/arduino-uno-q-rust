# Self-Hosted Runner Setup for HIL Testing

This document describes how to set up a self-hosted GitHub Actions runner for Hardware-in-the-Loop (HIL) testing of Arduino Uno Q applications.

## Overview

The HIL test workflow (`hil-test.yml`) runs on a self-hosted runner with physical access to an Arduino Uno Q board. This enables:

- Automated firmware flashing after successful builds
- Hardware verification tests
- LED/GPIO state verification
- Serial communication tests

## Requirements

### Hardware

- **Host machine**: Linux (x86_64 or ARM64) or macOS
- **Arduino Uno Q**: Connected via USB-C
- **Stable USB connection**: Preferably a powered USB hub

### Software

The self-hosted runner machine needs:

1. **ADB (Android Debug Bridge)**
   ```bash
   # Ubuntu/Debian
   sudo apt install adb
   
   # macOS
   brew install android-platform-tools
   ```

2. **Docker** (optional, for consistent builds)
   ```bash
   # Ubuntu
   curl -fsSL https://get.docker.com | sudo sh
   sudo usermod -aG docker $USER
   ```

3. **Git**
   ```bash
   sudo apt install git
   ```

## Setup Instructions

### 1. Install GitHub Actions Runner

1. Go to your repository on GitHub
2. Navigate to **Settings** > **Actions** > **Runners**
3. Click **New self-hosted runner**
4. Follow the instructions to download and configure the runner

```bash
# Example for Linux x64
mkdir actions-runner && cd actions-runner
curl -o actions-runner-linux-x64-2.311.0.tar.gz -L https://github.com/actions/runner/releases/download/v2.311.0/actions-runner-linux-x64-2.311.0.tar.gz
tar xzf ./actions-runner-linux-x64-2.311.0.tar.gz
./config.sh --url https://github.com/YOUR_ORG/YOUR_REPO --token YOUR_TOKEN
```

### 2. Add Runner Labels

Configure the runner with these labels:
- `self-hosted`
- `arduino-uno-q`
- `hil`

```bash
./config.sh --labels arduino-uno-q,hil
```

### 3. Set Up USB Permissions

Ensure the runner user can access USB devices:

```bash
# Add user to plugdev group
sudo usermod -aG plugdev $USER

# Create udev rule for ADB
echo 'SUBSYSTEM=="usb", ATTR{idVendor}=="18d1", MODE="0666", GROUP="plugdev"' | sudo tee /etc/udev/rules.d/51-android.rules
sudo udevadm control --reload-rules
```

### 4. Verify Arduino Uno Q Connection

```bash
# Check ADB connection
adb devices

# Should show something like:
# List of devices attached
# 539985843	device
```

### 5. Install Runner as Service

```bash
# Install and start the runner service
sudo ./svc.sh install
sudo ./svc.sh start

# Check status
sudo ./svc.sh status
```

## Runner Configuration

### Environment Variables

Create a `.env` file in the runner directory:

```bash
# Optional: Board-specific configuration
BOARD_SERIAL=539985843
OPENOCD_TIMEOUT=30
```

### SWD Configuration

Ensure the SWD configuration is present on the board:

```bash
adb push app/QRB2210_swd.cfg /home/arduino/
```

## Workflow Configuration

The HIL test workflow uses these runner labels:

```yaml
jobs:
  hil-test:
    runs-on: [self-hosted, arduino-uno-q]
```

You can also use:
- `[self-hosted, hil]` - Any HIL-capable runner
- `[self-hosted, linux, arduino-uno-q]` - Linux runner with Arduino Uno Q

## Troubleshooting

### ADB Device Not Found

```bash
# Restart ADB server
adb kill-server
adb start-server

# Check USB connection
lsusb | grep -i qualcomm
```

### Permission Denied

```bash
# Check user groups
groups

# Add to required groups
sudo usermod -aG plugdev,dialout $USER

# Re-login or restart runner
```

### OpenOCD Errors

```bash
# Test OpenOCD directly on the board
adb shell "/opt/openocd/bin/openocd \
  -s /opt/openocd/share/openocd/scripts \
  -s /opt/openocd \
  -f /home/arduino/QRB2210_swd.cfg \
  -f /opt/openocd/stm32u5x.cfg \
  -c 'init; targets; exit'"
```

### Runner Not Picking Up Jobs

```bash
# Check runner status
sudo ./svc.sh status

# View logs
journalctl -u actions.runner.* -f
```

## Security Considerations

1. **Network isolation**: Consider running the HIL test machine on an isolated network
2. **USB isolation**: Use a dedicated USB controller for the Arduino
3. **Repository access**: Limit which repositories can use the runner
4. **Secrets**: Never store secrets on the runner machine

## Multiple Boards

To support multiple Arduino Uno Q boards:

1. Set up multiple runners with different labels (e.g., `arduino-uno-q-1`, `arduino-uno-q-2`)
2. Use `ANDROID_SERIAL` environment variable to target specific devices:

```yaml
env:
  ANDROID_SERIAL: 539985843
```

## Monitoring

Consider setting up monitoring for:

- Runner availability
- Board connection status
- Test success rate
- Flash/test duration
