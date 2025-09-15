use crate::display;
use defmt::{info, Format};
use embassy_time::Timer;
use microbit_bsp::Button;

#[derive(Copy, Clone, Format)]
pub enum ButtonId {
    A,
    B,
}

#[derive(Copy, Clone)]
pub enum ButtonEvent {
    Pressed,
    Released,
}

pub async fn button(mut b: Button, id: ButtonId) {
    loop {
        b.wait_for_low().await;
        display::signal(id, ButtonEvent::Pressed);
        Timer::after_millis(100).await;
        b.wait_for_high().await;
        display::signal(id, ButtonEvent::Released);
    }
}
