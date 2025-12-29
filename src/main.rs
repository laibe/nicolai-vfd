#[cfg(target_os = "linux")]
use linux_embedded_hal::I2cdev;
#[cfg(target_os = "linux")]
use nicolai_vfd::{ScrollConfig, ScrollMode, Vfd};
#[cfg(target_os = "linux")]
use std::{thread, time::Duration};

#[cfg(target_os = "linux")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("Initializing I2C bus...");

    // Open I2C bus 1 (pins GPIO2/GPIO3 on Pi Zero)
    let i2c = I2cdev::new("/dev/i2c-1")?;
    let mut vfd = Vfd::new(i2c);

    // Configure display and show a message
    println!("Configure the display and show a message");
    vfd.set_scroll_mode(ScrollMode::Disabled, false)?;
    vfd.set_offset(0)?;
    vfd.write_text("Hello world ")?;
    vfd.set_control(true, false, true)?; // Enable display, LED on
    thread::sleep(Duration::from_secs(1));

    // Demonstrate scrolling
    println!("Demonstrate scrolling");
    let text = "            The quick brown fox jumps over the lazy dog 0123456789 !@$%^&*()-_=+";
    vfd.write_text(text)?;

    ScrollConfig::new()
        .mode(ScrollMode::Left)
        .length((text.len() - 12) as u8)
        .speed_ms(100)
        .loop_enabled(false)
        .apply(&mut vfd)?;

    vfd.set_led(false)?;
    thread::sleep(Duration::from_secs(10));

    // Scroll right
    vfd.set_scroll_mode(ScrollMode::Right, false)?;
    vfd.set_led(true)?;
    thread::sleep(Duration::from_secs(10));

    // Scroll left with loop
    vfd.set_scroll_mode(ScrollMode::Left, true)?;
    vfd.set_led(false)?;
    thread::sleep(Duration::from_secs(20));

    // Clear and show counter
    vfd.set_scroll_mode(ScrollMode::Disabled, false)?;
    vfd.clear()?;
    vfd.set_offset(0)?;
    vfd.set_led(true)?;

    println!("Starting counter loop");
    for counter in 0..100 {
        use std::time::Duration;

        vfd.write_text(&format!("{:<12}", counter))?;
        thread::sleep(Duration::from_millis(100));
    }
    vfd.clear()?;

    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn main() {
    eprintln!("This binary requires Linux to run (needs I2C hardware access)");
    eprintln!("Build and run on your Raspberry Pi Zero");
}
