use laravel::config::app::App;
use laravel::config::{self, Env};

#[config::section]
fn app(env: &Env) -> App {
    let mut app = App::from_env(env);

    if env.get::<String>("APP_NAME").is_none() {
        app.name = "OxidePaper".into();
    }

    app
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_defaults_to_oxidepaper() {
        assert_eq!(app(&Env::from_iter([("APP_ENV", "production")])).name, "OxidePaper");
        assert_eq!(app(&Env::from_iter([("APP_NAME", "Hallway")])).name, "Hallway");
    }
}
