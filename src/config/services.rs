//! Credentials for third-party services.

use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Postmark {
    #[env("POSTMARK_API_KEY")]
    pub key: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Resend {
    #[env("RESEND_API_KEY")]
    pub key: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Ses {
    #[env("AWS_ACCESS_KEY_ID")]
    pub key: Option<String>,
    #[env("AWS_SECRET_ACCESS_KEY")]
    pub secret: Option<String>,
    #[env("AWS_DEFAULT_REGION", default = "us-east-1")]
    pub region: String,
}

#[derive(Debug, Clone, Section)]
pub struct Slack {
    #[env("SLACK_BOT_USER_OAUTH_TOKEN")]
    pub bot_user_oauth_token: Option<String>,
    #[env("SLACK_BOT_USER_DEFAULT_CHANNEL")]
    pub channel: Option<String>,
}
