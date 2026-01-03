# ESP32 WROOM 32D Rust Project

A starter Rust project for ESP32 WROOM 32D development using esp-idf-hal.

## Prerequisites

Before building this project, you need to install:

1. **Python and virtual environment** (required for ESP toolchain):
   ```bash
   apt install python3 python3.13-venv
   ```

2. **Rust ESP toolchain**:
   ```bash
   cargo install espup
   espup install
   . $HOME/export-esp.sh
   ```
   
   **Note**: If `espup` is not found in your PATH after installation, you may need to add Cargo's bin directory to your PATH:
   ```bash
   export PATH="$HOME/.cargo/bin:$PATH"
   ```
   You can add this line to your `~/.bashrc` or `~/.profile` to make it permanent.

3. **cargo-espflash** (for flashing):
   ```bash
   cargo install cargo-espflash
   ```

4. **ldproxy** (for linking):
   ```bash
   cargo install ldproxy
   ```

## Building

**Important**: You must use the `+esp` toolchain override when building for ESP32:

```bash
cargo +esp build
```

The `+esp` tells Cargo to use the ESP-specific Rust toolchain (installed via `espup`) instead of the standard Rust toolchain. This is required for cross-compiling to the Xtensa architecture used by ESP32.

## Flashing to ESP32

Connect your ESP32 WROOM 32D via USB and run:

```bash
cargo +esp espflash flash --monitor
```

This command will build the project, flash it to your ESP32, and open a serial monitor to view the output.

Alternatively, you can build first and then flash:

```bash
cargo +esp build
cargo +esp espflash flash --monitor
```

**Note on Permissions**: If you encounter permission issues accessing `/dev/ttyUSB0`, you need to add your user to the `dialout` group:

```bash
sudo usermod -a -G dialout $USER
```

After running this command, you must **log out and log back in** (or restart your session) for the changes to take effect.

## What This Does

The starter code blinks the built-in LED (GPIO2) on the ESP32 WROOM 32D with a 1-second interval.

## Project Structure

- `src/main.rs` - Main application code
- `Cargo.toml` - Project dependencies and configuration
- `.cargo/config.toml` - Cargo build configuration for ESP32
- `sdkconfig.defaults` - ESP-IDF SDK configuration
- `build.rs` - Build script

## Tips

- Make sure to source the ESP environment before building: `. $HOME/export-esp.sh`
- Use `cargo clean` if you encounter build issues
- Check the serial monitor output with `--monitor` flag when flashing
