#![no_main]
#![no_std]

use defmt_rtt as _;
use embedded_graphics::pixelcolor::Rgb565;
use embedded_graphics::prelude::{DrawTarget, RgbColor};
use embedded_hal::delay::DelayNs;
use esp_backtrace as _;
use esp_hal::delay::Delay;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig};
use esp_println::println;
esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal::main]
fn main() -> ! {
    println!("Start firmware");

    const DISPLAY_WIDTH: u16 = 170;
    const DISPLAY_HEIGHT: u16 = 320;
    const DISPLAY_OFFSET_X: u16 = 35;
    const DISPLAY_OFFSET_Y: u16 = 0;
    const DRAW_BUFFER_SIZE: usize = DISPLAY_WIDTH as usize * DISPLAY_HEIGHT as usize * 2;

    let config = esp_hal::Config::default().with_cpu_clock(esp_hal::clock::CpuClock::max());
    let peripherals = esp_hal::init(config);

    let _btn1 = Input::new(peripherals.GPIO0, InputConfig::default());
    let _btn2 = Input::new(peripherals.GPIO14, InputConfig::default());

    let _lcd_power_on = Output::new(peripherals.GPIO15, Level::High, OutputConfig::default());
    let _lcd_backlight = Output::new(peripherals.GPIO38, Level::High, OutputConfig::default());
    let _lcd_cs = Output::new(peripherals.GPIO6, Level::Low, OutputConfig::default());
    let lcd_dc = Output::new(peripherals.GPIO7, Level::High, OutputConfig::default());
    let lcd_wr = Output::new(peripherals.GPIO8, Level::High, OutputConfig::default());
    let lcd_rst = Output::new(peripherals.GPIO5, Level::High, OutputConfig::default());
    let _lcd_rd = Input::new(peripherals.GPIO9, InputConfig::default());

    let lcd_d0 = Output::new(peripherals.GPIO39, Level::Low, OutputConfig::default());
    let lcd_d1 = Output::new(peripherals.GPIO40, Level::Low, OutputConfig::default());
    let lcd_d2 = Output::new(peripherals.GPIO41, Level::Low, OutputConfig::default());
    let lcd_d3 = Output::new(peripherals.GPIO42, Level::Low, OutputConfig::default());
    let lcd_d4 = Output::new(peripherals.GPIO45, Level::Low, OutputConfig::default());
    let lcd_d5 = Output::new(peripherals.GPIO46, Level::Low, OutputConfig::default());
    let lcd_d6 = Output::new(peripherals.GPIO47, Level::Low, OutputConfig::default());
    let lcd_d7 = Output::new(peripherals.GPIO48, Level::Low, OutputConfig::default());

    let mut delay = Delay::new();
    let generic8bit = mipidsi::interface::Generic8BitBus::new((
        lcd_d0, lcd_d1, lcd_d2, lcd_d3, lcd_d4, lcd_d5, lcd_d6, lcd_d7,
    ));

    let parallel_interface =
        mipidsi::interface::ParallelInterface::new(generic8bit, lcd_dc, lcd_wr);
    let mut display = mipidsi::Builder::new(mipidsi::models::ST7789, parallel_interface)
        .display_size(DISPLAY_WIDTH, DISPLAY_HEIGHT)
        .display_offset(DISPLAY_OFFSET_X, DISPLAY_OFFSET_Y)
        .orientation(mipidsi::options::Orientation::new().rotate(mipidsi::options::Rotation::Deg90))
        .color_order(mipidsi::options::ColorOrder::Bgr)
        .reset_pin(lcd_rst)
        .init(&mut delay)
        .unwrap();

    display.clear(Rgb565::RED).unwrap();

    println!("looping forever");
    loop {
        delay.delay_ms(500);
        println!("tick RD: {:?}", _lcd_rd.level());
        if _btn1.is_low() {
            println!("btn1 low")
        }
        if _btn2.is_low() {
            println!("btn2 low")
        }
    }
}
