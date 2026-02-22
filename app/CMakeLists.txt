# SPDX-License-Identifier: Apache-2.0 OR MIT
# Rust Blinky Application for Arduino Uno Q (STM32U585)

cmake_minimum_required(VERSION 3.20.0)
find_package(Zephyr REQUIRED HINTS $ENV{ZEPHYR_BASE})
project(blinky_rust)

rust_cargo_application()
