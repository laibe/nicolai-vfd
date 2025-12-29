//! Driver for the Nicolai Electronics I2C VFD (HCS-12SS59T)
//!
//! This driver controls a Samsung HCS-12SS59T VFD via I2C using the
//! NE-HCS12SS59T-R01 controller board.
//!
//! ```no_run
//! use nicolai_vfd::{Vfd, ScrollMode, ScrollConfig};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! # #[cfg(target_os = "linux")]
//! # {
//! # use linux_embedded_hal::I2cdev;
//! # let i2c = I2cdev::new("/dev/i2c-1")?;
//! let mut vfd = Vfd::new(i2c);
//!
//! vfd.set_control(true, false, true)?; // enable display, LED on
//! vfd.write_text("Hello world!")?;
//!
//! // Scrolling text
//! ScrollConfig::new()
//!     .mode(ScrollMode::Left)
//!     .length(50)
//!     .speed_ms(100)
//!     .apply(&mut vfd)?;
//! # }
//! # Ok(())
//! # }
//! ```

use embedded_hal::i2c::I2c;

/// Default I2C address (can be modified via jumpers: 0x10 - 0x2F)
pub const DEFAULT_ADDRESS: u8 = 0x10;

/// Maximum text length (registers 10-255)
pub const MAX_TEXT_LEN: usize = 246;

/// Register addresses
#[allow(dead_code)]
mod reg {
    pub const CTRL: u8 = 0;
    pub const OFFSET: u8 = 1;
    pub const SCROLL_LEN: u8 = 2;
    pub const SCROLL_MODE: u8 = 3;
    pub const SCROLL_SPEED_HI: u8 = 4;
    pub const SCROLL_SPEED_LO: u8 = 5;
    pub const BRIGHTNESS: u8 = 6;
    pub const DATA: u8 = 10;
}

/// Control register bit positions
mod ctrl_bits {
    pub const DISPLAY_ENABLE: u8 = 0;
    pub const TEST_MODE: u8 = 1;
    pub const LED_STATE: u8 = 2;
}

/// Scroll mode configuration
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ScrollMode {
    #[default]
    Disabled = 0,
    Left = 1,
    Right = 2,
}

/// VFD display driver
pub struct Vfd<I2C> {
    i2c: I2C,
    address: u8,
}

impl<I2C> Vfd<I2C>
where
    I2C: I2c,
{
    /// Create a new VFD driver with the default I2C address (0x10)
    pub fn new(i2c: I2C) -> Self {
        Self {
            i2c,
            address: DEFAULT_ADDRESS,
        }
    }

    /// Create a new VFD driver with a custom I2C address
    pub fn new_with_address(i2c: I2C, address: u8) -> Self {
        Self { i2c, address }
    }

    /// Release the I2C bus
    pub fn release(self) -> I2C {
        self.i2c
    }

    // --- Low-level register access ---

    fn write_reg(&mut self, reg: u8, value: u8) -> Result<(), I2C::Error> {
        self.i2c.write(self.address, &[reg, value])
    }

    fn write_regs(&mut self, reg: u8, values: &[u8]) -> Result<(), I2C::Error> {
        let mut buf = [0u8; 256];
        buf[0] = reg;
        let len = values.len().min(255);
        buf[1..=len].copy_from_slice(&values[..len]);
        self.i2c.write(self.address, &buf[..=len])
    }

    fn read_reg(&mut self, reg: u8) -> Result<u8, I2C::Error> {
        let mut buf = [0u8];
        self.i2c.write_read(self.address, &[reg], &mut buf)?;
        Ok(buf[0])
    }

    // --- Control register methods ---

    /// Enable or disable the display
    pub fn set_display_enabled(&mut self, enabled: bool) -> Result<(), I2C::Error> {
        let mut ctrl = self.read_reg(reg::CTRL)?;
        if enabled {
            ctrl |= 1 << ctrl_bits::DISPLAY_ENABLE;
        } else {
            ctrl &= !(1 << ctrl_bits::DISPLAY_ENABLE);
        }
        self.write_reg(reg::CTRL, ctrl)
    }

    /// Enable or disable test mode (all segments on)
    pub fn set_test_mode(&mut self, enabled: bool) -> Result<(), I2C::Error> {
        let mut ctrl = self.read_reg(reg::CTRL)?;
        if enabled {
            ctrl |= 1 << ctrl_bits::TEST_MODE;
        } else {
            ctrl &= !(1 << ctrl_bits::TEST_MODE);
        }
        self.write_reg(reg::CTRL, ctrl)
    }

    /// Control the amber LED on the back of the board
    pub fn set_led(&mut self, on: bool) -> Result<(), I2C::Error> {
        let mut ctrl = self.read_reg(reg::CTRL)?;
        if on {
            ctrl |= 1 << ctrl_bits::LED_STATE;
        } else {
            ctrl &= !(1 << ctrl_bits::LED_STATE);
        }
        self.write_reg(reg::CTRL, ctrl)
    }

    /// Set all control flags at once
    pub fn set_control(&mut self, enabled: bool, test: bool, led: bool) -> Result<(), I2C::Error> {
        let mut ctrl = 0u8;
        if enabled {
            ctrl |= 1 << ctrl_bits::DISPLAY_ENABLE;
        }
        if test {
            ctrl |= 1 << ctrl_bits::TEST_MODE;
        }
        if led {
            ctrl |= 1 << ctrl_bits::LED_STATE;
        }
        self.write_reg(reg::CTRL, ctrl)
    }

    // --- Display configuration ---

    /// Set the display offset (which character in the buffer appears first)
    pub fn set_offset(&mut self, offset: u8) -> Result<(), I2C::Error> {
        self.write_reg(reg::OFFSET, offset)
    }

    /// Set brightness (default: 110). Too low = dim, too high = reduced lifespan
    pub fn set_brightness(&mut self, brightness: u8) -> Result<(), I2C::Error> {
        self.write_reg(reg::BRIGHTNESS, brightness)
    }

    // --- Scroll configuration ---

    /// Set scroll mode and loop behavior
    pub fn set_scroll_mode(&mut self, mode: ScrollMode, loop_enabled: bool) -> Result<(), I2C::Error> {
        let mut val = mode as u8;
        if loop_enabled {
            val |= 1 << 4;
        }
        self.write_reg(reg::SCROLL_MODE, val)
    }

    /// Set the scroll length (how many characters to scroll through)
    pub fn set_scroll_length(&mut self, length: u8) -> Result<(), I2C::Error> {
        self.write_reg(reg::SCROLL_LEN, length)
    }

    /// Set scroll speed in milliseconds per character
    pub fn set_scroll_speed(&mut self, speed_ms: u16) -> Result<(), I2C::Error> {
        // Note: firmware expects LO byte first at register 4, HI at register 5
        // Based on Arduino example: values[0] = speed & 0xFF, values[1] = speed >> 8
        self.write_regs(reg::SCROLL_SPEED_HI, &[
            (speed_ms & 0xFF) as u8,
            (speed_ms >> 8) as u8,
        ])
    }

    // --- Text display ---

    /// Write ASCII text to the display buffer (max 246 characters)
    pub fn write_text(&mut self, text: &str) -> Result<(), I2C::Error> {
        let bytes = text.as_bytes();
        let len = bytes.len().min(MAX_TEXT_LEN);
        self.write_regs(reg::DATA, &bytes[..len])
    }

    /// Clear the display by writing spaces
    pub fn clear(&mut self) -> Result<(), I2C::Error> {
        self.write_text("            ") // 12 spaces for 12-character display
    }
}

/// Builder for VFD scroll configuration
pub struct ScrollConfig {
    mode: ScrollMode,
    loop_enabled: bool,
    length: u8,
    speed_ms: u16,
}

impl Default for ScrollConfig {
    fn default() -> Self {
        Self {
            mode: ScrollMode::Disabled,
            loop_enabled: false,
            length: 0,
            speed_ms: 100,
        }
    }
}

impl ScrollConfig {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mode(mut self, mode: ScrollMode) -> Self {
        self.mode = mode;
        self
    }

    pub fn loop_enabled(mut self, enabled: bool) -> Self {
        self.loop_enabled = enabled;
        self
    }

    pub fn length(mut self, length: u8) -> Self {
        self.length = length;
        self
    }

    pub fn speed_ms(mut self, speed: u16) -> Self {
        self.speed_ms = speed;
        self
    }

    /// Apply this scroll configuration to a VFD
    pub fn apply<I2C: I2c>(self, vfd: &mut Vfd<I2C>) -> Result<(), I2C::Error> {
        vfd.set_scroll_length(self.length)?;
        vfd.set_scroll_speed(self.speed_ms)?;
        vfd.set_scroll_mode(self.mode, self.loop_enabled)?;
        Ok(())
    }
}
