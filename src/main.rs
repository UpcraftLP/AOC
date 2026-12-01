use env_logger::Env;

mod util;
//---------

fn main() -> rootcause::Result<()> {
    env_logger::init_from_env(Env::default().default_filter_or("info"));
    Ok(())
}
