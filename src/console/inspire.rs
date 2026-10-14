use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel_omega_package::Quotes;

/// Display an inspiring quote.
#[command("inspire")]
async fn inspire(console: &mut Console, quotes: Inject<Quotes>) -> laravel::Result<()> {
    console.info(quotes.random())?;

    Ok(())
}
