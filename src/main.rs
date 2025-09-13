#![no_std]
#![no_main]

mod buttons;
mod display;

use crate::buttons::ButtonId;
use ButtonId::{A, B};
use defmt::info;
use embassy_executor::Spawner;
use embassy_futures::join::join;
use microbit_bsp::Microbit;
//logging
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    info!("Starting...");
    let b = Microbit::default();
    let display = b.display;
    spawner.spawn(display::display_task(display)).unwrap();
    let button_a = buttons::button(b.btn_a, A);
    let button_b = buttons::button(b.btn_b, B);
    join(button_a, button_b).await;
}
