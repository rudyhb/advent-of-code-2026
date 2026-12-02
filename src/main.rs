use crate::shared::context::DayContext;
use env_logger::Env;

mod days;
mod shared;

fn main() {
    let day_index = std::env::var("APP_DAY")
        .ok()
        .and_then(|i| i.parse::<usize>().ok())
        .unwrap_or_else(|| days::days().len() - 1);

    let mut context = DayContext::new((day_index + 1) as u8);
    if let Ok(debug) = std::env::var("APP_DEBUG").as_deref()
        && let Ok(debug) = debug.parse::<isize>()
    {
        if debug >= 0 {
            context.debug = Some(debug as usize);
        }
    } else if cfg!(debug_assertions) {
        context.set_debug(0);
    }

    let day = days::days().swap_remove(day_index);

    day.prepare(&mut context);

    let default_filter = if cfg!(debug_assertions) {
        "debug"
    } else {
        "info"
    };
    env_logger::Builder::from_env(Env::default().default_filter_or(default_filter)).init();

    let _timer = shared::utils::Timer::start(format!("day {} done", day_index + 1));

    if let Err(e) = day.run(context) {
        eprintln!("run failed: {}", e);
    }
}
