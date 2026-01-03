use esp_idf_hal::delay::FreeRtos;
use esp_idf_hal::gpio::*;
use esp_idf_hal::peripherals::Peripherals;

fn main() -> anyhow::Result<()> {
    // It is necessary to call this function once. Otherwise some patches to the runtime
    // implemented by esp-idf-sys might not link properly. See https://github.com/esp-rs/esp-idf-template/issues/71
    esp_idf_svc::sys::link_patches();

    // Bind the log crate to the ESP Logging facilities
    esp_idf_svc::log::EspLogger::initialize_default();

    log::info!("ESP32 WROOM 32D - Starting...");

    let peripherals = Peripherals::take()?;

    // GPIO2 is the built-in LED on ESP32 WROOM 32D
    let mut led = PinDriver::output(peripherals.pins.gpio2)?;

    loop {
        log::info!("LED ON");
        led.set_high()?;
        FreeRtos::delay_ms(1000);

        log::info!("LED OFF");
        led.set_low()?;
        FreeRtos::delay_ms(1000);
    }
}
