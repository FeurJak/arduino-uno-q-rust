# Rust RGB LED Demo for Arduino Uno Q (STM32U585)

This project demonstrates programming the STM32U585 MCU on the Arduino Uno Q board using Rust with Zephyr RTOS.

## Overview

The Arduino Uno Q features:
- **QRB2210 MPU**: Qualcomm Quad-core ARM Cortex-A53 running Linux
- **STM32U585 MCU**: ARM Cortex-M33 at 160 MHz running Zephyr RTOS
- **RGB LEDs**: Two RGB LEDs (LED3 and LED4) controllable via GPIO

This application cycles through 7 colors on both RGB LEDs:
- **LED3** (near USB): Shows the primary color
- **LED4** (near edge): Shows the complementary color (offset by 3 positions)

**Color sequence:** Red -> Green -> Blue -> Yellow -> Cyan -> Magenta -> White

## Project Structure

```
app/                            # This directory
├── CMakeLists.txt              # Zephyr build configuration
├── Cargo.toml                  # Rust package manifest
├── build.rs                    # Rust build script for device tree configs
├── prj.conf                    # Zephyr project configuration
├── QRB2210_swd.cfg             # OpenOCD config for SWD flashing
├── Makefile                    # Forwards to root Makefile
├── boards/
│   └── arduino_uno_q.overlay   # Device tree overlay for all 6 LED channels
├── src/
│   └── lib.rs                  # Main Rust application source
└── README.md                   # This file
```

**Note:** Build from the repository root using `make build`. Docker files are in `../docker/`.

## Quick Start (Docker)

The easiest way to build and flash is using Docker. This requires only Docker and ADB on your host machine.

### Prerequisites

- **Docker**: [Install Docker Desktop](https://www.docker.com/products/docker-desktop/)
- **ADB**: For flashing only
  ```bash
  # macOS
  brew install android-platform-tools
  
  # Linux
  sudo apt install adb
  ```

### Build and Flash

```bash
# Build the application (first run builds Docker image, ~5-10 min)
make build

# Flash to the connected Arduino Uno Q
make flash

# Or do both in one command
make all
```

### Available Make Targets

| Target | Description |
|--------|-------------|
| `make build` | Build the application in Docker |
| `make flash` | Flash the firmware to the board |
| `make all` | Build and flash (default) |
| `make clean` | Remove build artifacts |
| `make shell` | Open a shell in the Docker container |
| `make docker-build` | Rebuild the Docker image |
| `make setup-swd` | Copy SWD config to board (first-time) |
| `make logs` | Show serial output from the board |
| `make help` | Show all available targets |

### CI/CD Integration

The Docker-based build is suitable for CI/CD pipelines:

```yaml
# Example GitHub Actions workflow
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - name: Build firmware
        run: make build
      - name: Upload artifacts
        uses: actions/upload-artifact@v4
        with:
          name: firmware
          path: output/zephyr.*
```

---

## Manual Setup (Without Docker)

If you prefer not to use Docker, you can set up the build environment manually.

### Prerequisites

1. **Zephyr SDK and West**: Follow the [Zephyr Getting Started Guide](https://docs.zephyrproject.org/latest/develop/getting_started/index.html)

2. **Rust Toolchain**: Install via rustup
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

3. **ARM Target for Rust**: Install the Cortex-M33 target
   ```bash
   rustup target add thumbv8m.main-none-eabihf
   ```

4. **Clang**: Required by bindgen for generating syscall bindings
   ```bash
   # macOS
   xcode-select --install
   
   # Linux (Ubuntu/Debian)
   sudo apt install clang libclang-dev
   ```

5. **ADB (Android Debug Bridge)**: For communication with the board
   ```bash
   # macOS
   brew install android-platform-tools
   
   # Linux
   sudo apt install adb
   ```

### Zephyr Workspace Setup

Ensure your Zephyr workspace includes the necessary modules. The project expects:
- Zephyr base at `$ZEPHYR_BASE`
- zephyr-lang-rust module for Rust support
- Arduino Uno Q board support

## Building (Manual)

### Option 1: Using West (Recommended)

```bash
# Navigate to your Zephyr workspace
cd /path/to/zephyr-workspace

# Build for Arduino Uno Q
west build -p auto -b arduino_uno_q /path/to/arduino-uno-q-rust/lab-001

# The output ELF file will be at: build/zephyr/zephyr.elf
```

### Option 2: Manual CMake Build

```bash
# Set environment variables
source /path/to/zephyr-workspace/zephyr/zephyr-env.sh

# Create build directory
mkdir -p build && cd build

# Configure with CMake
cmake -DBOARD=arduino_uno_q /path/to/arduino-uno-q-rust/lab-001

# Build
make -j$(nproc)
```

## Flashing

The Arduino Uno Q uses the QRB2210 MPU as an SWD debug adapter to program the STM32U585 MCU. There are several methods to flash the firmware:

### Method 1: Using ADB and OpenOCD (Recommended)

1. **Connect the board** via USB-C cable

2. **Verify ADB connection**
   ```bash
   adb devices
   ```

3. **Transfer the firmware to the board**
   ```bash
   adb push build/zephyr/zephyr.elf /home/arduino/
   ```

4. **Transfer the OpenOCD config** (if not already present)
   ```bash
   adb push /path/to/QRB2210_swd.cfg /home/arduino/
   ```
   
   Contents of `QRB2210_swd.cfg`:
   ```
   adapter driver linuxgpiod
   adapter gpio swclk -chip 1 26
   adapter gpio swdio -chip 1 25
   adapter gpio srst -chip 1 38
   transport select swd
   adapter speed 1000
   reset_config srst_only srst_push_pull
   ```

5. **Flash via ADB shell**
   ```bash
   adb shell "/opt/openocd/bin/openocd \
       -s /opt/openocd/share/openocd/scripts \
       -s /opt/openocd \
       -f /home/arduino/QRB2210_swd.cfg \
       -f /opt/openocd/stm32u5x.cfg \
       -c 'program /home/arduino/zephyr.elf verify reset exit'"
   ```

### Method 2: Using Port Forwarding and West Debug

1. **Set up port forwarding and start debug server**
   ```bash
   adb forward tcp:3333 tcp:3333
   adb shell arduino-debug
   ```

2. **In a separate terminal, flash using west**
   ```bash
   west flash -r openocd
   ```

### Method 3: Using SSH (Network Connection)

If your Arduino Uno Q is on the network:

1. **Transfer firmware via SCP**
   ```bash
   scp build/zephyr/zephyr.elf arduino@<board-ip>:/home/arduino/
   ```

2. **SSH into the board and flash**
   ```bash
   ssh arduino@<board-ip>
   /opt/openocd/bin/openocd \
       -s /opt/openocd/share/openocd/scripts \
       -s /opt/openocd \
       -f /home/arduino/QRB2210_swd.cfg \
       -f /opt/openocd/stm32u5x.cfg \
       -c "program /home/arduino/zephyr.elf verify reset exit"
   ```

### Method 4: Using Arduino CLI (Restore Bootloader)

If you need to restore the original Arduino sketch loader:

```bash
adb shell arduino-cli burn-bootloader -b arduino:zephyr:unoq -P jlink
```

## Monitoring Serial Output

The application outputs debug messages via UART. To view them:

### Via LPUART (Recommended)

1. **Stop the Arduino router service** (on the board)
   ```bash
   adb shell "sudo systemctl stop arduino-router"
   ```

2. **Monitor serial output**
   ```bash
   adb shell "sudo picocom -b 115200 /dev/ttyHS1"
   ```

### Via USART1 Console

The board is configured to use USART1 as the console. Connect a serial adapter to the appropriate pins if available.

## Expected Behavior

When successfully flashed:
1. Both RGB LEDs will cycle through colors at 2Hz (500ms per color)
2. LED3 and LED4 show complementary colors (e.g., when LED3 is Red, LED4 is Yellow)
3. Debug output will show:
   ```
   Starting RGB LED Demo on Arduino Uno Q!
   Board: arduino_uno_q
   All 6 LED channels found - starting RGB cycle
   Entering RGB cycle loop - colors change every 500ms
   LED3 and LED4 will show complementary colors
   ```

## How It Works

### Device Tree Overlay

The `boards/arduino_uno_q.overlay` file exposes all 6 LED channels as aliases:

| Alias | LED   | Color | GPIO |
|-------|-------|-------|------|
| led0  | LED3  | Green | PH11 |
| led1  | LED3  | Red   | PH10 |
| led2  | LED3  | Blue  | PH12 |
| led3  | LED4  | Green | PH14 |
| led4  | LED4  | Red   | PH13 |
| led5  | LED4  | Blue  | PH15 |

### Rust Application

The Rust code (`src/lib.rs`):
1. Uses conditional compilation (`#[cfg(dt = "aliases::led0")]`) to check device tree availability
2. Configures all 6 GPIO pins as outputs
3. Defines colors as RGB tuples: `(red: bool, green: bool, blue: bool)`
4. Cycles through: Red, Green, Blue, Yellow, Cyan, Magenta, White
5. LED4 shows a complementary color (offset by 3 positions in the cycle)

## Troubleshooting

### Build Errors

1. **"can't find crate for `core`"**
   - Install the correct Rust target:
     ```bash
     rustup target add thumbv8m.main-none-eabihf
     ```

2. **"Unable to find libclang"**
   - Install clang and set LIBCLANG_PATH if needed

3. **"CONFIG_RUST is not set"**
   - Ensure your Zephyr installation includes the Rust language support module

### Flash Errors

1. **"Error: unable to open adapter"**
   - Check GPIO permissions on the board
   - Ensure the OpenOCD config file path is correct

2. **ADB device not found**
   - Check USB connection
   - Run `adb kill-server && adb start-server`

### LEDs Not Working

1. Verify the firmware was actually flashed (check OpenOCD output for "verified")
2. Check if the device tree overlay was applied (look for "Found devicetree overlay" in build output)
3. Monitor serial output for error messages
4. If only LED3 green blinks, the overlay may not be applied - ensure it's in `boards/arduino_uno_q.overlay`

## Hardware Notes

### LED Connections on Arduino Uno Q

| LED     | Color | GPIO  | Active State |
|---------|-------|-------|--------------|
| LED3    | Red   | PH10  | Active Low   |
| LED3    | Green | PH11  | Active Low   |
| LED3    | Blue  | PH12  | Active Low   |
| LED4    | Red   | PH13  | Active Low   |
| LED4    | Green | PH14  | Active Low   |
| LED4    | Blue  | PH15  | Active Low   |

All LEDs are active-low, meaning setting the GPIO high turns the LED off, and setting it low turns the LED on. The Zephyr GPIO abstraction handles this automatically via the `GPIO_ACTIVE_LOW` flag in the device tree.

## Docker Image Details

The Docker image (`arduino-uno-q-rust`) includes:
- Ubuntu 24.04 base
- Zephyr SDK 0.17.1 (ARM toolchain)
- Rust stable with `thumbv8m.main-none-eabi` target
- Zephyr RTOS and all required modules
- zephyr-lang-rust for Rust support
- West build system and Python dependencies

The image is approximately 5GB and supports both x86_64 and ARM64 (Apple Silicon) hosts.

### Rebuilding the Docker Image

```bash
# Force rebuild (e.g., to update Zephyr)
make distclean
make docker-build
```

## License

This project is licensed under Apache-2.0 OR MIT.

## References

- [Zephyr RTOS Documentation](https://docs.zephyrproject.org/)
- [Zephyr Rust Language Support](https://github.com/zephyrproject-rtos/zephyr-lang-rust)
- [Arduino Uno Q Documentation](https://docs.arduino.cc/)
- [STM32U585 Reference Manual](https://www.st.com/resource/en/reference_manual/rm0456-stm32u585-artery-mcus-stmicroelectronics.pdf)
