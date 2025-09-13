use crate::buttons::{ButtonEvent, ButtonId};
use embassy_sync::blocking_mutex::raw::ThreadModeRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, WithTimeout};
use microbit_bsp::{LedMatrix, display::fonts};
static SIGNAL: Signal<ThreadModeRawMutex, ButtonEvent> = Signal::new();

pub fn signal(b: ButtonEvent) {
    SIGNAL.signal(b)
}

#[embassy_executor::task]
pub async fn display_task(mut matrix: LedMatrix) {
    let delay = Duration::from_millis(50);
    let time = Duration::from_millis(200);
    let mut buttons_pressed: (bool, bool) = (false, false);
    loop {
        if let Ok(v) = SIGNAL.wait().with_timeout(delay).await {
            match v {
                ButtonEvent::Pressed(ButtonId::A) => buttons_pressed.0 = true,
                ButtonEvent::Pressed(ButtonId::B) => buttons_pressed.1 = true,
                ButtonEvent::Released(ButtonId::A) => buttons_pressed.0 = false,
                ButtonEvent::Released(ButtonId::B) => buttons_pressed.1 = false,
            }
            match buttons_pressed {
                (true, true) => matrix.display(fonts::CHECK_MARK, time).await,
                (true, false) => matrix.display(fonts::ARROW_LEFT, time).await,
                (false, true) => matrix.display(fonts::ARROW_RIGHT, time).await,
                (false, false) => matrix.display(fonts::CROSS_MARK, time).await,
            }
        } else {
            match buttons_pressed {
                (true, true) => matrix.display(fonts::CHECK_MARK, time).await,
                (true, false) => matrix.display(fonts::ARROW_LEFT, time).await,
                (false, true) => matrix.display(fonts::ARROW_RIGHT, time).await,
                (false, false) => matrix.display(fonts::CROSS_MARK, time).await,
            }
        }
    }
}
