#![no_main]
#![no_std]

use defmt_rtt as _;
use embedded_hal::delay::DelayNs;
use esp_backtrace as _;
use esp_hal::delay::Delay;
use esp_hal::dma_tx_buffer;
use esp_hal::gpio::{Input, InputConfig, Level, Output, OutputConfig};
use esp_hal::lcd_cam::LcdCam;
use esp_hal::lcd_cam::lcd::i8080;
use esp_hal::time::Rate;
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

    let config = esp_hal::Config::default().with_cpu_clock(esp_hal::clock::CpuClock::_160MHz);
    let peripherals = esp_hal::init(config);

    let _btn1 = Input::new(peripherals.GPIO0, InputConfig::default());
    let _btn2 = Input::new(peripherals.GPIO14, InputConfig::default());

    // power on if power source is battery
    let _power_on = Output::new(peripherals.GPIO15, Level::High, OutputConfig::default());
    let _lcd_backlight = Output::new(peripherals.GPIO38, Level::High, OutputConfig::default());
    // let _lcd_cs = Output::new(peripherals.GPIO6, Level::Low, OutputConfig::default());
    // let lcd_dc = Output::new(peripherals.GPIO7, Level::High, OutputConfig::default());
    // let lcd_wr = Output::new(peripherals.GPIO8, Level::High, OutputConfig::default());
    let mut _lcd_rst = Output::new(peripherals.GPIO5, Level::High, OutputConfig::default());
    let _lcd_rd = Input::new(peripherals.GPIO9, InputConfig::default());

    // let lcd_d0 = Output::new(peripherals.GPIO39, Level::Low, OutputConfig::default());
    // let lcd_d1 = Output::new(peripherals.GPIO40, Level::Low, OutputConfig::default());
    // let lcd_d2 = Output::new(peripherals.GPIO41, Level::Low, OutputConfig::default());
    // let lcd_d3 = Output::new(peripherals.GPIO42, Level::Low, OutputConfig::default());
    // let lcd_d4 = Output::new(peripherals.GPIO45, Level::Low, OutputConfig::default());
    // let lcd_d5 = Output::new(peripherals.GPIO46, Level::Low, OutputConfig::default());
    // let lcd_d6 = Output::new(peripherals.GPIO47, Level::Low, OutputConfig::default());
    // let lcd_d7 = Output::new(peripherals.GPIO48, Level::Low, OutputConfig::default());

    let mut delay = Delay::new();

    println!("LCD Resetting...");
    _lcd_rst.set_high();
    delay.delay_ms(100);
    _lcd_rst.set_low();
    delay.delay_ms(120);
    _lcd_rst.set_high();
    delay.delay_ms(120);
    println!("... done");

    let mut tx_dma_buffer = dma_tx_buffer!(DRAW_BUFFER_SIZE).unwrap();
    let lcd_cam = LcdCam::new(peripherals.LCD_CAM);
    let config = i8080::Config::default();
    let i8080 = i8080::I8080::new(lcd_cam.lcd, peripherals.DMA_CH0, config)
        .unwrap()
        .with_cs(peripherals.GPIO6)
        .with_dc(peripherals.GPIO7)
        .with_wrx(peripherals.GPIO8)
        .with_data0(peripherals.GPIO39)
        .with_data1(peripherals.GPIO40)
        .with_data2(peripherals.GPIO41)
        .with_data3(peripherals.GPIO42)
        .with_data4(peripherals.GPIO45)
        .with_data5(peripherals.GPIO46)
        .with_data6(peripherals.GPIO47)
        .with_data7(peripherals.GPIO48);

    tx_dma_buffer.fill(&[]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0x01u8 /* SWRESET */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    delay.delay_ms(120);

    tx_dma_buffer.fill(&[]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0x011u8 /* SLPOUT */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    delay.delay_ms(120);

    tx_dma_buffer.fill(&[]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0x013u8 /* NORON */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    delay.delay_ms(10);

    tx_dma_buffer.fill(&[0x08] /* MAD_BGR */);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0x36u8 /* MADCTL */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    tx_dma_buffer.fill(&[0x55] /* RGB565 */);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0x3Au8 /* COLMOD */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    tx_dma_buffer.fill(&[0x00]);
    let (_, i8080, mut tx_dma_buffer) =
        i8080.send(0x36u8 /* ? */, 0, tx_dma_buffer).unwrap().wait();

    tx_dma_buffer.fill(&[0x00, 0xF0]);
    let (_, i8080, mut tx_dma_buffer) =
        i8080.send(0xB0u8 /* ? */, 0, tx_dma_buffer).unwrap().wait();

    delay.delay_ms(10);

    tx_dma_buffer.fill(&[0x0b, 0x0b, 0x00, 0x33, 0x33]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0xB2u8 /* PRCTRL */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    tx_dma_buffer.fill(&[0x75]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0xB7u8 /* GCTRL */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    tx_dma_buffer.fill(&[0x28]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0xBBu8 /* VCOMS */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    tx_dma_buffer.fill(&[0x2C]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0xC0u8 /* LCMCTRL */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    tx_dma_buffer.fill(&[0x01]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0xC2u8 /* VDVVRHEN */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    tx_dma_buffer.fill(&[0x12]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0xC3u8 /* VRHS */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    tx_dma_buffer.fill(&[0x20]);
    let (_, i8080, mut tx_dma_buffer) =
        i8080.send(0xC4u8 /* ? */, 0, tx_dma_buffer).unwrap().wait();

    tx_dma_buffer.fill(&[0x13]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0xC6u8 /* FRCTR2 */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    tx_dma_buffer.fill(&[0xA4, 0xA1]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0xD0u8 /* FRCTR1 */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    tx_dma_buffer.fill(&[
        0xf0, 0x05, 0x0a, 0x06, 0x06, 0x03, 0x2b, 0x32, 0x43, 0x36, 0x11, 0x10, 0x2b, 0x32,
    ]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0xE0u8 /* PVGAMCTRL */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    tx_dma_buffer.fill(&[
        0xf0, 0x08, 0x0c, 0x0b, 0x09, 0x24, 0x2b, 0x22, 0x43, 0x38, 0x15, 0x16, 0x2f, 0x37,
    ]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0xE1u8 /* NVGAMCTRL */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    delay.delay_ms(120);

    tx_dma_buffer.fill(&[]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0x29u8 /* DISPON */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    delay.delay_ms(120);

    tx_dma_buffer.fill(&[0, 0, 0x1, 0x40]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0x2Au8 /* CASET */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    tx_dma_buffer.fill(&[0, 0, 0x0, 0xAA]);
    let (_, i8080, mut tx_dma_buffer) = i8080
        .send(0x2Bu8 /* RASET */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    for chunk in tx_dma_buffer.as_mut_slice().chunks_exact_mut(2) {
        chunk.copy_from_slice(&[0xf8, 0x00]);
    }
    let (_, mut i8080, mut tx_dma_buffer) = i8080
        .send(0x2Cu8 /* RAMWR */, 0, tx_dma_buffer)
        .unwrap()
        .wait();

    let mut i: usize = 0;
    println!("looping forever");
    loop {
        i += 1;

        if i % 2 == 0 {
            for chunk in tx_dma_buffer.as_mut_slice().chunks_exact_mut(2) {
                chunk.copy_from_slice(&[0xf8, 0x00]);
            }
            (_, i8080, tx_dma_buffer) = i8080
                .send(0x2Cu8 /* RAMWR */, 0, tx_dma_buffer)
                .unwrap()
                .wait();
        } else {
            for chunk in tx_dma_buffer.as_mut_slice().chunks_exact_mut(2) {
                chunk.copy_from_slice(&[0x55, 0x55]);
            }
            (_, i8080, tx_dma_buffer) = i8080
                .send(0x2Cu8 /* RAMWR */, 0, tx_dma_buffer)
                .unwrap()
                .wait();
        }

        delay.delay_ms(500);
        println!("tick RD: {:?}", _lcd_rd.level());
        if _btn1.is_low() {
            println!("btn1 high")
        }
        if _btn2.is_low() {
            println!("btn2 high")
        }
    }
}
