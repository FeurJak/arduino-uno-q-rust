// SPDX-License-Identifier: Apache-2.0 OR MIT
// Build script for Rust Blinky Application

fn main() {
    // This call makes config entries available in the code for every device tree node,
    // allowing conditional compilation based on whether it is present in the device tree.
    // For example, it will be possible to have:
    // ```rust
    // #[cfg(dt = "aliases::led0")]
    // ```
    zephyr_build::dt_cfgs();
}
