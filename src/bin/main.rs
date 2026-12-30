#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget is generally not safe to do with esp_hal types, especially those \
    holding buffers for the duration of a data transfer."
)]

use embassy_executor::Spawner;
use embassy_time::{Timer};
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::gpio::Level;
use esp_hal::rmt::{PulseCode, Rmt, RmtConfig, TxConfig};
use esp_hal::time::Rate;
use esp_hal::timer::timg::TimerGroup;

// This creates a default app-descriptor required by the esp-idf bootloader.
// For more information see: <https://docs.espressif.com/projects/esp-idf/en/stable/esp32/api-reference/system/app_image_format.html#application-description>
esp_bootloader_esp_idf::esp_app_desc!();

const LED_COUNT: usize = 3;

#[allow(
    clippy::large_stack_frames,
    reason = "it's not unusual to allocate larger buffers etc. in main"
)]
#[esp_rtos::main]
async fn main(spawner: Spawner) -> ! {
    // generator version: 2.0.0
    // generator parameters: -o esp32 -o unstable-hal -o alloc -o embassy -o esp-backtrace -o esp32-wroom-32e
	// edit: updated a bit to accomodate the wroom setup for neopixel control

    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);
	esp_log::init_uart!(peripherals);

    esp_alloc::heap_allocator!(
		#[esp_hal::ram(reclaimed)] size: esp_bootloader_esp_idf::RECLAIMED_MEMORY_SIZE
	);

	let timg0 = TimerGroup::new(peripherals.TIMG0);
	esp_rtos::start(timg0.timer0);

	// 80mHz tick rate: one tick is 12.5 ns
	let rmt = Rmt::new(peripherals.RMT, RmtConfig::default())
		.unwrap()
		.into_async();

	// TODO: check if gpio18 can be used for this
	let mut channel = rmt.async_tx_channel(
		(peripherals.RMT_CH0, peripherals.RMT_CH1),
	    TxConfig::default().with_tick_rate(Rate::from_mhz(80))
	).unwrap()
	.with_pin(peripherals.GPIO18);


	let mut data: [u8; LED_COUNT * 3] = [
		20, 0,  0, // led 0
		0,  0, 20, // led 1 
		0,  20, 0  // led 2
	];
    //The following pins are used to bootstrap the chip. They are available
    // for use, but check the datasheet of the module for more information on them.
    // - GPIO0
    // - GPIO2
    // - GPIO5
    // - GPIO12
    // - GPIO15
	// 
	// what was generated here and why? 
    // These GPIO pins are in use by some feature of the module and should not be used.
    let _gpio6 = peripherals.GPIO6;
    let _gpio7 = peripherals.GPIO7;
    let _gpio8 = peripherals.GPIO8;
    let _gpio9 = peripherals.GPIO9;
    let _gpio10 = peripherals.GPIO10;
    let _gpio11 = peripherals.GPIO11;
    let _gpio16 = peripherals.GPIO16;
    let _gpio20 = peripherals.GPIO20;

    // Spawn some tasks
    // let _ = spawner;

    loop {
		// one extra slot, left as the end marker
		let mut pulses = [PulseCode::end_marker(); LED_COUNT * 24 + 1];

		for (chunk, byte) in pulses.chunks_mut(8).zip(data) {
			chunk.copy_from_slice(&byte_to_pulses(byte));
		}

		channel.transmit_async(&pulses).await.unwrap();

		Timer::after_millis(20).await;

		// fade led 0 from green towards teal, wrapping around
		data[2] = data[2].wrapping_add(10);
    }

    // for inspiration have a look at the examples at https://github.com/esp-rs/esp-hal/tree/esp-hal-v1.2.2/examples
}

fn byte_to_pulses(b: u8) -> [PulseCode; 8] {
	[7, 6, 5, 4, 3, 2, 1, 0].map(|i| match (b >> i) & 1 {
		0 => PulseCode::new(Level::High, 32, Level::Low, 68),
		_ => PulseCode::new(Level::High, 64, Level::Low, 36),
	})
}
