use laravel::config::Env;
use laravel::config::mail::{Mail, MailerConfig, Resend, Ses, Smtp};

pub fn config(env: &Env) -> Mail {
    let mut mail = Mail::from_env(env);

    mail.add_mailer("smtp", Smtp::from_env(env));
    mail.add_mailer("resend", Resend::from_env(env));
    mail.add_mailer("ses", Ses::from_env(env));
    mail.add_mailer("log", MailerConfig::Log);
    mail.add_mailer("failover", MailerConfig::failover(["resend", "ses"]));

    mail
}
