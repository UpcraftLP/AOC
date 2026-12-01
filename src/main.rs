use env_logger::Env;

mod day1;
mod util;
//---------

fn main() -> rootcause::Result<()> {
    env_logger::init_from_env(Env::default().default_filter_or("info"));
    day1::run()?;
    Ok(())
}
