use laravel::console::{Console, clap};
use laravel::container::Inject;
use laravel_omega_package::Quotes;

#[derive(clap::Parser)]
#[command(name = "inspire", about = "Display an inspiring quote")]
pub(super) struct Inspire;

#[laravel::console::command]
impl Inspire {
    async fn handle(self, console: &mut Console, quotes: Inject<Quotes>) -> laravel::Result<()> {
        console.info(quotes.random())?;
        Ok(())
    }
}
