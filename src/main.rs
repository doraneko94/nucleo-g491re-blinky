#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;

use stm32g4xx_hal as hal;
use hal::prelude::*;
use hal::rcc::Config;
use hal::stm32;
use hal::time::ExtU32;
use hal::timer::Timer;

#[entry]
fn main() -> ! {
    let dp = stm32::Peripherals::take().expect("cannot take peripherals");
    let cp = cortex_m::Peripherals::take().expect("cannot take core peripherals");
    let pwr = dp.PWR.constrain().freeze();
    let mut rcc = dp.RCC.freeze(Config::hsi(), pwr);

    let gpioa = dp.GPIOA.split(&mut rcc);
    let mut led = gpioa.pa5.into_push_pull_output();

    let mut delay_syst = cp.SYST.delay(&rcc.clocks);

    let timer2 = Timer::new(dp.TIM2, &rcc.clocks);
    let mut delay_tim2 = timer2.start_count_down(100.millis()).delay();

    loop {
        led.toggle();
        delay_syst.delay(100.millis());
        led.toggle();
        delay_tim2.delay_ms(100);
    }
}