use env_logger::Env;

mod util;
//---------
mod day1;
mod day2;

fn main() -> rootcause::Result<()> {
    env_logger::init_from_env(Env::default().default_filter_or("info"));
    day1::run()?;
    day2::run()?;
    Ok(())
}
