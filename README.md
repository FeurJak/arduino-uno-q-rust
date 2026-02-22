# Arduino Uno Q Rust Template

A template repository for developing Rust applications for the Arduino Uno Q board (STM32U585 MCU) using Zephyr RTOS.

## Features

- **Rust on embedded**: Write firmware in Rust for the STM32U585 Cortex-M33
- **Docker-based builds**: No complex toolchain setup required
- **Simple workflow**: `make build` and `make flash`
- **CI/CD ready**: GitHub Actions workflows included
- **HIL testing**: Hardware-in-the-loop test support for self-hosted runners

## Quick Start

### Prerequisites

- **Docker**: [Install Docker Desktop](https://www.docker.com/products/docker-desktop/)
- **ADB** (for flashing only):
  ```bash
  # macOS
  brew install android-platform-tools
  
  # Linux
  sudo apt install adb
  ```

### Build and Flash

```bash
# Clone this template
git clone https://github.com/YOUR_ORG/arduino-uno-q-rust.git
cd arduino-uno-q-rust

# Build (first run takes ~10 minutes to build Docker image)
make build

# Flash to connected Arduino Uno Q
make flash

# Or do both
make all
```

## Project Structure

```
arduino-uno-q-rust/
├── .github/
│   └── workflows/
│       ├── build.yml          # CI build workflow
│       └── hil-test.yml       # Hardware-in-the-loop testing
├── app/                       # Your Rust application
│   ├── src/
│   │   └── lib.rs             # Main Rust source
│   ├── boards/
│   │   └── arduino_uno_q.overlay  # Device tree overlay
│   ├── Cargo.toml             # Rust package manifest
│   ├── CMakeLists.txt         # Zephyr build config
│   ├── prj.conf               # Zephyr project config
│   └── QRB2210_swd.cfg        # OpenOCD SWD config
├── docker/
│   └── Dockerfile             # Build environment
├── scripts/
│   └── flash.sh               # Flash helper script
├── output/                    # Build artifacts (generated)
├── west.yml                   # Zephyr workspace manifest
├── Makefile                   # Build commands
└── README.md
```

## Available Commands

| Command | Description |
|---------|-------------|
| `make build` | Build the application in Docker |
| `make flash` | Flash firmware to the board |
| `make all` | Build and flash |
| `make clean` | Remove build artifacts |
| `make shell` | Open shell in Docker container |
| `make logs` | Open shell for serial monitoring |
| `make help` | Show all available commands |

## Writing Your Application

### Rust Code Structure

The main application code is in `app/src/lib.rs`:

```rust
#![no_std]
#![allow(unexpected_cfgs)]

use zephyr::raw::ZR_GPIO_OUTPUT_ACTIVE;
use zephyr::time::{sleep, Duration};

#[no_mangle]
extern "C" fn rust_main() {
    // Your application code here
    unsafe { zephyr::set_logger().unwrap(); }
    
    // Example: Blink LED
    #[cfg(dt = "aliases::led0")]
    {
        let mut led = zephyr::devicetree::aliases::led0::get_instance().unwrap();
        led.configure(ZR_GPIO_OUTPUT_ACTIVE);
        
        loop {
            led.toggle_pin();
            sleep(Duration::millis_at_least(500));
        }
    }
}
```

### Device Tree Overlay

Customize hardware configuration in `app/boards/arduino_uno_q.overlay`:

```dts
/ {
    aliases {
        led0 = &led3_green;
        led1 = &led3_red;
        led2 = &led3_blue;
    };
};
```

### Zephyr Configuration

Adjust Zephyr settings in `app/prj.conf`:

```conf
CONFIG_GPIO=y
CONFIG_RUST=y
CONFIG_LOG=y
CONFIG_LOG_DEFAULT_LEVEL=3
```

## Hardware

### Arduino Uno Q

The Arduino Uno Q features:
- **QRB2210 MPU**: Qualcomm Quad-core ARM Cortex-A53 (runs Linux)
- **STM32U585 MCU**: ARM Cortex-M33 at 160 MHz (runs your Rust code)
- **RGB LEDs**: Two RGB LEDs (LED3 and LED4)

### LED Connections

| LED | Color | GPIO | Alias |
|-----|-------|------|-------|
| LED3 | Green | PH11 | led0 |
| LED3 | Red | PH10 | led1 |
| LED3 | Blue | PH12 | led2 |
| LED4 | Green | PH14 | led3 |
| LED4 | Red | PH13 | led4 |
| LED4 | Blue | PH15 | led5 |

## CI/CD Integration

### GitHub Actions

This template includes two workflows:

1. **build.yml**: Builds on every push/PR, creates release artifacts
2. **hil-test.yml**: Runs on self-hosted runner with physical board

### Using Pre-built Image

For faster CI builds, use the pre-built Docker image:

```yaml
jobs:
  build:
    runs-on: ubuntu-latest
    container:
      image: ghcr.io/YOUR_ORG/arduino-uno-q-rust:latest
    steps:
      - uses: actions/checkout@v4
      - run: west build -b arduino_uno_q app
```

### Self-Hosted Runner for HIL Testing

See [.github/SELF_HOSTED_RUNNER.md](.github/SELF_HOSTED_RUNNER.md) for setup instructions.

## Development Without Docker

If you prefer native development:

### Install Dependencies

```bash
# Install Zephyr dependencies
pip install west

# Initialize workspace
west init -l .
west update

# Install Zephyr SDK
wget https://github.com/zephyrproject-rtos/sdk-ng/releases/download/v0.17.1/zephyr-sdk-0.17.1_linux-x86_64_minimal.tar.xz
tar xf zephyr-sdk-0.17.1_linux-x86_64_minimal.tar.xz
cd zephyr-sdk-0.17.1
./setup.sh -t arm-zephyr-eabi -h -c

# Install Rust targets
rustup target add thumbv8m.main-none-eabi
```

### Build Natively

```bash
export ZEPHYR_BASE=$(pwd)/zephyr
export ZEPHYR_SDK_INSTALL_DIR=~/zephyr-sdk-0.17.1
west build -b arduino_uno_q app
```

## Troubleshooting

### Docker Build Fails

```bash
# Clean and rebuild
make distclean
make docker-build
```

### ADB Device Not Found

```bash
# Restart ADB
adb kill-server
adb start-server
adb devices
```

### Flash Errors

```bash
# Ensure SWD config is on board
make setup-swd

# Check OpenOCD connection
adb shell "/opt/openocd/bin/openocd \
  -s /opt/openocd/share/openocd/scripts \
  -s /opt/openocd \
  -f /home/arduino/QRB2210_swd.cfg \
  -f /opt/openocd/stm32u5x.cfg \
  -c 'init; targets; exit'"
```

### Serial Monitor

```bash
make logs
# Then in the shell:
sudo systemctl stop arduino-router
sudo minicom -b 115200 -D /dev/ttyHS1
```

## Contributing

1. Fork this repository
2. Create a feature branch
3. Make your changes
4. Run `make build` to verify
5. Submit a pull request

## License

This project is licensed under Apache-2.0 OR MIT.

## Resources

- [Zephyr RTOS Documentation](https://docs.zephyrproject.org/)
- [Zephyr Rust Support](https://github.com/zephyrproject-rtos/zephyr-lang-rust)
- [Arduino Uno Q Documentation](https://docs.arduino.cc/)
- [STM32U585 Reference](https://www.st.com/en/microcontrollers-microprocessors/stm32u585ai.html)
