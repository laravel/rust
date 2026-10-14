//! Credentials for third-party services, such as Resend, Postmark and AWS.
//!
//! Each service is a config section of its own, read from the environment when the application
//! starts. Handlers and service functions take one as an argument, such as `Section<Ses>`.

use laravel::config::Section;

/// Postmark.
#[derive(Debug, Clone, Section)]
pub struct Postmark {
    /// The server API token.
    #[env("POSTMARK_API_KEY")]
    pub key: Option<String>,
}

/// Resend.
#[derive(Debug, Clone, Section)]
pub struct Resend {
    /// The API key.
    #[env("RESEND_API_KEY")]
    pub key: Option<String>,
}

/// Amazon SES.
#[derive(Debug, Clone, Section)]
pub struct Ses {
    /// The access key ID.
    #[env("AWS_ACCESS_KEY_ID")]
    pub key: Option<String>,
    /// The secret access key.
    #[env("AWS_SECRET_ACCESS_KEY")]
    pub secret: Option<String>,
    /// The region to send from.
    #[env("AWS_DEFAULT_REGION", default = "us-east-1")]
    pub region: String,
}

/// Slack notifications.
#[derive(Debug, Clone, Section)]
pub struct Slack {
    /// The bot's OAuth token.
    #[env("SLACK_BOT_USER_OAUTH_TOKEN")]
    pub bot_user_oauth_token: Option<String>,
    /// The channel notifications are sent to by default.
    #[env("SLACK_BOT_USER_DEFAULT_CHANNEL")]
    pub channel: Option<String>,
}
