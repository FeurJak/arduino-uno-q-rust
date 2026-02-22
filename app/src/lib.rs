// SPDX-License-Identifier: Apache-2.0 OR MIT
//
// Rust RGB LED Demo for Arduino Uno Q (STM32U585)
//
// This application demonstrates programming the STM32U585 MCU on the Arduino Uno Q
// board using Rust with Zephyr RTOS. It cycles through colors on both RGB LEDs.
//
// The Arduino Uno Q has two RGB LEDs available:
// - LED3 (near USB connector): Green (PH11), Red (PH10), Blue (PH12)
// - LED4 (near board edge):    Green (PH14), Red (PH13), Blue (PH15)
//
// This demo cycles through: Red -> Green -> Blue -> Yellow -> Cyan -> Magenta -> White

#![no_std]
// Allow unexpected_cfgs because the device tree configs are generated dynamically
// and the Rust compiler cannot know about them at lint time.
#![allow(unexpected_cfgs)]

use log::warn;

use zephyr::device::gpio::GpioPin;
use zephyr::raw::ZR_GPIO_OUTPUT_ACTIVE;
use zephyr::time::{sleep, Duration};

// Color definitions using (Red, Green, Blue) - true = on, false = off
const COLOR_RED: (bool, bool, bool) = (true, false, false);
const COLOR_GREEN: (bool, bool, bool) = (false, true, false);
const COLOR_BLUE: (bool, bool, bool) = (false, false, true);
const COLOR_YELLOW: (bool, bool, bool) = (true, true, false);
const COLOR_CYAN: (bool, bool, bool) = (false, true, true);
const COLOR_MAGENTA: (bool, bool, bool) = (true, false, true);
const COLOR_WHITE: (bool, bool, bool) = (true, true, true);

/// Color cycle sequence
const COLORS: [(bool, bool, bool); 7] = [
    COLOR_RED,
    COLOR_GREEN,
    COLOR_BLUE,
    COLOR_YELLOW,
    COLOR_CYAN,
    COLOR_MAGENTA,
    COLOR_WHITE,
];

/// Main entry point called from C.
/// This function is exported with C linkage so Zephyr can call it.
#[no_mangle]
extern "C" fn rust_main() {
    // Initialize the Zephyr logger for debug output
    unsafe {
        zephyr::set_logger().unwrap();
    }

    warn!("Starting RGB LED Demo on Arduino Uno Q!");
    warn!("Board: {}", zephyr::kconfig::CONFIG_BOARD);

    // Start the main RGB cycle loop
    do_rgb_cycle();
}

/// Helper function to set an RGB LED color
fn set_rgb_color(
    red: &mut GpioPin,
    green: &mut GpioPin,
    blue: &mut GpioPin,
    color: (bool, bool, bool),
) {
    red.set(color.0);
    green.set(color.1);
    blue.set(color.2);
}

/// RGB cycle function when all LEDs are defined in the device tree.
#[cfg(all(
    dt = "aliases::led0",
    dt = "aliases::led1",
    dt = "aliases::led2",
    dt = "aliases::led3",
    dt = "aliases::led4",
    dt = "aliases::led5"
))]
fn do_rgb_cycle() {
    warn!("All 6 LED channels found - starting RGB cycle");

    // Get LED3 GPIO pins (led0=green, led1=red, led2=blue)
    let mut led3_green = zephyr::devicetree::aliases::led0::get_instance().unwrap();
    let mut led3_red = zephyr::devicetree::aliases::led1::get_instance().unwrap();
    let mut led3_blue = zephyr::devicetree::aliases::led2::get_instance().unwrap();

    // Get LED4 GPIO pins (led3=green, led4=red, led5=blue)
    let mut led4_green = zephyr::devicetree::aliases::led3::get_instance().unwrap();
    let mut led4_red = zephyr::devicetree::aliases::led4::get_instance().unwrap();
    let mut led4_blue = zephyr::devicetree::aliases::led5::get_instance().unwrap();

    // Verify all GPIO devices are ready
    if !led3_green.is_ready()
        || !led3_red.is_ready()
        || !led3_blue.is_ready()
        || !led4_green.is_ready()
        || !led4_red.is_ready()
        || !led4_blue.is_ready()
    {
        warn!("One or more GPIO devices not ready!");
        loop {}
    }

    // Configure all GPIO pins as outputs (start active/on state, LEDs are active-low)
    led3_green.configure(ZR_GPIO_OUTPUT_ACTIVE);
    led3_red.configure(ZR_GPIO_OUTPUT_ACTIVE);
    led3_blue.configure(ZR_GPIO_OUTPUT_ACTIVE);
    led4_green.configure(ZR_GPIO_OUTPUT_ACTIVE);
    led4_red.configure(ZR_GPIO_OUTPUT_ACTIVE);
    led4_blue.configure(ZR_GPIO_OUTPUT_ACTIVE);

    // Color cycle interval
    let duration = Duration::millis_at_least(500);

    warn!("Entering RGB cycle loop - colors change every 500ms");
    warn!("LED3 and LED4 will show complementary colors");

    let mut color_index: usize = 0;

    // Infinite color cycle loop
    loop {
        // Get current color for LED3
        let color3 = COLORS[color_index];

        // LED4 shows complementary color (opposite in the cycle)
        let complement_index = (color_index + 3) % COLORS.len();
        let color4 = COLORS[complement_index];

        // Set LED3 color
        set_rgb_color(&mut led3_red, &mut led3_green, &mut led3_blue, color3);

        // Set LED4 complementary color
        set_rgb_color(&mut led4_red, &mut led4_green, &mut led4_blue, color4);

        sleep(duration);

        // Move to next color
        color_index = (color_index + 1) % COLORS.len();
    }
}

/// Fallback function when only led0 is defined (basic blink mode)
#[cfg(all(dt = "aliases::led0", not(dt = "aliases::led5")))]
fn do_rgb_cycle() {
    warn!("Only LED0 found - falling back to basic blink mode");

    let mut led0 = zephyr::devicetree::aliases::led0::get_instance().unwrap();

    if !led0.is_ready() {
        warn!("LED GPIO device is not ready!");
        loop {}
    }

    led0.configure(ZR_GPIO_OUTPUT_ACTIVE);
    let duration = Duration::millis_at_least(500);

    warn!("Entering basic blink loop");

    loop {
        led0.toggle_pin();
        sleep(duration);
    }
}

/// Fallback function when no LEDs are defined
#[cfg(not(dt = "aliases::led0"))]
fn do_rgb_cycle() {
    warn!("No LED aliases found in device tree!");
    warn!("Please ensure the board overlay is properly configured.");
    loop {}
}
