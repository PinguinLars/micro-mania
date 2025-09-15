use crate::buttons::{ButtonEvent, ButtonId};
use cortex_m::asm::delay;
use defmt::info;
use embassy_futures::select;
use embassy_futures::select::{Select, select};
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, TimeoutError, WithTimeout};
use microbit_bsp::{Button, LedMatrix, display::fonts};
use select::Either;

static SIGNAL_A: Signal<ThreadModeRawMutex, ButtonEvent> = Signal::new();
static SIGNAL_B: Signal<ThreadModeRawMutex, ButtonEvent> = Signal::new();

pub fn signal(btn: ButtonId, event: ButtonEvent) {
    match btn {
        ButtonId::A => SIGNAL_A.signal(event),
        ButtonId::B => SIGNAL_B.signal(event),
    }
}

#[embassy_executor::task]
pub async fn display_task(mut matrix: LedMatrix) {
    let delay = Duration::from_millis(100);
    let mut pressed_buttons = (false, false);
    loop {
        match select(
            SIGNAL_A.wait().with_timeout(delay),
            SIGNAL_B.wait().with_timeout(delay),
        )
        .await
        {
            Either::First(Ok(ButtonEvent::Pressed)) => info!("A pressed"),
            Either::First(Ok(ButtonEvent::Released)) => info!("A released"),
            Either::Second(Ok(ButtonEvent::Pressed)) => info!("B pressed"),
            Either::Second(Ok(ButtonEvent::Released)) => info!("B released"),
            Either::First(Err(_)) | Either::Second(Err(_)) => {} //done instead of _ => {} to prevent bugs
        }
    }
}
