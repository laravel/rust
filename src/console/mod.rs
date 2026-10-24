mod inspire;

use laravel::config::Config;
use laravel::schedule::Schedule;

pub(crate) fn schedule(schedule: &mut Schedule, _: &Config) {
    schedule.command("inspire").hourly();
}
