mod inspire;

use laravel::config::Config;
use laravel::console::Commands;
use laravel::schedule::Schedule;

pub(crate) fn commands(commands: &mut Commands, _: &Config) {
    commands.add::<inspire::Inspire>();
}

pub(crate) fn schedule(schedule: &mut Schedule, _: &Config) {
    schedule.command("inspire").hourly();
}
