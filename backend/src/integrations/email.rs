use anyhow::{Context, Result, anyhow, ensure};
use lettre::message::Mailbox;
use lettre::{AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor};
use reqwest::Url;
use std::time::Duration;

#[derive(Clone)]
pub struct SmtpMail {
    sender: Mailbox,
    transport: AsyncSmtpTransport<Tokio1Executor>,
}

impl SmtpMail {
    pub fn new(smtp_url: &str, sender: &str) -> Result<Self> {
        let url = Url::parse(smtp_url).map_err(|_| anyhow!("SMTP_URL không hợp lệ"))?;
        ensure!(
            url.scheme() == "smtps"
                || (url.scheme() == "smtp"
                    && url
                        .query_pairs()
                        .filter(|(key, _)| key == "tls")
                        .map(|(_, value)| value)
                        .eq(["required"])),
            "SMTP_URL phải dùng SMTPS hoặc STARTTLS bắt buộc"
        );
        let transport = AsyncSmtpTransport::<Tokio1Executor>::from_url(smtp_url)
            .map_err(|_| anyhow!("Không thể cấu hình SMTP_URL"))?
            .timeout(Some(Duration::from_secs(8)))
            .build();
        Ok(Self {
            sender: sender
                .parse()
                .map_err(|_| anyhow!("SMTP_FROM không hợp lệ"))?,
            transport,
        })
    }

    pub async fn send_password_reset(&self, app_url: &str, email: &str, token: &str) -> Result<()> {
        let recipient = email
            .parse()
            .map_err(|_| anyhow!("Địa chỉ nhận không hợp lệ"))?;
        let link = password_reset_link(app_url, email, token)?;
        let message = Message::builder()
            .from(self.sender.clone())
            .to(recipient)
            .subject("Đặt lại mật khẩu EasyConnect")
            .body(format!(
                "Bạn có thể đặt lại mật khẩu trong vòng 60 phút qua liên kết sau:\n\n{link}\n\nNếu bạn không yêu cầu đặt lại mật khẩu, hãy bỏ qua thư này."
            ))
            .map_err(|_| anyhow!("Không thể soạn thư đặt lại mật khẩu"))?;
        self.transport
            .send(message)
            .await
            .map_err(|_| anyhow!("Không thể gửi thư đặt lại mật khẩu"))?;
        Ok(())
    }
}

fn password_reset_link(app_url: &str, email: &str, token: &str) -> Result<Url> {
    let mut link = Url::parse(app_url).context("APP_URL không hợp lệ")?;
    ensure!(
        link.scheme() == "https"
            || (link.scheme() == "http"
                && matches!(link.host_str(), Some("127.0.0.1" | "localhost" | "[::1]"))),
        "Liên kết khôi phục yêu cầu HTTPS"
    );
    link.set_path("/reset-password");
    link.set_query(None);
    link.query_pairs_mut()
        .append_pair("token", token)
        .append_pair("email", email);
    let fragment = link.query().map(str::to_owned);
    link.set_query(None);
    link.set_fragment(fragment.as_deref());
    Ok(link)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn secrets_stay_in_browser_fragment() {
        let link = password_reset_link("https://example.test", "a+b@example.test", "sample-token")
            .unwrap();
        assert_eq!(link.path(), "/reset-password");
        assert!(link.query().is_none());
        assert_eq!(
            link.fragment(),
            Some("token=sample-token&email=a%2Bb%40example.test")
        );
        assert!(
            password_reset_link("http://example.test", "a@example.test", "sample-token").is_err()
        );
    }
}
