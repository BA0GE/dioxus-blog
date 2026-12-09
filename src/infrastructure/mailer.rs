//! 邮件通知（SMTP）。
//!
//! 配置缺省（`SMTP_HOST` 为空）时静默跳过；发送失败只记录日志，
//! 不影响主流程（如评论提交）。

use dioxus_logger::tracing;
use lettre::transport::smtp::authentication::Credentials;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};

use crate::config;
use crate::error::AppError;

/// 发送一封纯文本邮件；未配置 SMTP 时直接返回 Ok。
pub async fn send(to: &str, subject: &str, body: &str) -> Result<(), AppError> {
    let cfg = config::current();
    let Some(host) = cfg.smtp_host.clone() else {
        return Ok(());
    };

    let from = cfg
        .smtp_from
        .clone()
        .unwrap_or_else(|| "blog@localhost".to_string());
    let message = Message::builder()
        .from(from.parse().map_err(|err| invalid(err, "from 地址"))?)
        .to(to.parse().map_err(|err| invalid(err, "to 地址"))?)
        .subject(subject.to_string())
        .body(body.to_string())
        .map_err(|err| {
            tracing::warn!("build mail failed: {err}");
            AppError::External("build mail".to_string())
        })?;

    let mut transport = if cfg.smtp_port == 465 {
        AsyncSmtpTransport::<Tokio1Executor>::relay(&host)
            .map_err(|err| invalid(err, "smtp relay"))?
            .port(cfg.smtp_port)
    } else {
        AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&host)
            .map_err(|err| invalid(err, "smtp starttls"))?
            .port(cfg.smtp_port)
    };

    if let (Some(user), Some(password)) = (cfg.smtp_user.clone(), cfg.smtp_password.clone()) {
        transport = transport.credentials(Credentials::new(user, password));
    }

    transport.build().send(message).await.map_err(|err| {
        tracing::warn!("smtp send failed: {err}");
        AppError::External("smtp send".to_string())
    })?;
    Ok(())
}

fn invalid<E: std::fmt::Display>(err: E, what: &str) -> AppError {
    tracing::warn!("mail {what} failed: {err}");
    AppError::External(format!("mail {what}"))
}
