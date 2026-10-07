mod inspire;

use laravel::config::Config;
use laravel::console::Commands;

pub(crate) fn commands(commands: &mut Commands, _: &Config) {
    commands.add::<inspire::Inspire>();
}
