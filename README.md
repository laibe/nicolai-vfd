# nicolai-vfd

Rust driver for the Nicolai Electronics I2C VFD (HCS-12SS59T).

## Usage

```rust
use nicolai_vfd::{Vfd, ScrollMode, ScrollConfig};

let i2c = /* your I2C bus */;
let mut vfd = Vfd::new(i2c);

vfd.set_control(true, false, true)?; // enable display, LED on
vfd.write_text("Hello world!")?;

// Scrolling text
ScrollConfig::new()
    .mode(ScrollMode::Left)
    .length(50)
    .speed_ms(100)
    .apply(&mut vfd)?;
```

## Resources

- [Firmware](https://github.com/Nicolai-Electronics/i2c-vfd-firmware)
- [Documentation](https://nicolaielectronics.nl/docs/ne-hcs12ss59t-r1_i2c_vfd/)
