use crate::display;
use defmt::info;
use embassy_time::Timer;
use microbit_bsp::Button;

#[derive(Copy, Clone)]
pub enum ButtonId {
    A,
    B,
}

#[derive(Copy, Clone)]
pub enum ButtonEvent {
    Pressed(ButtonId),
    Released(ButtonId),
}

pub async fn button(mut b: Button, id: ButtonId) {
    loop {
        b.wait_for_low().await;
        info!(
            "Button {} pressed (fut)",
            match id {
                ButtonId::A => "A",
                ButtonId::B => "B",
            }
        );
        display::signal(ButtonEvent::Pressed(id));
        Timer::after_millis(200).await;
        b.wait_for_high().await;
        display::signal(ButtonEvent::Released(id));
    }
}
