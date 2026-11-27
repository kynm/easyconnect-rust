use anyhow::{Result, ensure};
use reqwest::Url;
use rust_decimal::{Decimal, RoundingStrategy};
use serde::Serialize;

#[derive(Clone)]
pub struct BankTransfer {
    bank_id: String,
    bank_name: String,
    account_number: String,
    account_holder: String,
    template: String,
}

impl BankTransfer {
    pub fn new(
        bank_id: String,
        bank_name: String,
        account_number: String,
        account_holder: String,
        template: String,
    ) -> Result<Self> {
        ensure!(
            !bank_id.is_empty()
                && bank_id.len() <= 24
                && bank_id.bytes().all(|byte| byte.is_ascii_alphanumeric()),
            "VIETQR_BANK_ID không hợp lệ"
        );
        ensure!(
            (3..=19).contains(&account_number.len())
                && account_number.bytes().all(|byte| byte.is_ascii_digit()),
            "VIETQR_ACCOUNT_NO không hợp lệ"
        );
        ensure!(
            !account_holder.trim().is_empty() && account_holder.chars().count() <= 80,
            "VIETQR_ACCOUNT_NAME không hợp lệ"
        );
        ensure!(
            matches!(
                template.as_str(),
                "compact2" | "compact" | "qr_only" | "print"
            ),
            "VIETQR_TEMPLATE không hợp lệ"
        );
        Ok(Self {
            bank_id,
            bank_name,
            account_number,
            account_holder,
            template,
        })
    }

    pub(super) fn details(&self, code: &str, amount: Decimal) -> Option<PaymentDetails> {
        let whole_amount = amount.round_dp_with_strategy(0, RoundingStrategy::MidpointAwayFromZero);
        if whole_amount <= Decimal::ZERO
            || code.is_empty()
            || code.len() > 50
            || !code
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return None;
        }
        let mut url = Url::parse(&format!(
            "https://img.vietqr.io/image/{}-{}-{}.png",
            self.bank_id, self.account_number, self.template,
        ))
        .ok()?;
        url.query_pairs_mut()
            .append_pair("amount", &whole_amount.to_string())
            .append_pair("addInfo", code)
            .append_pair("accountName", &self.account_holder);
        Some(PaymentDetails {
            bank_name: self.bank_name.clone(),
            account_number: self.account_number.clone(),
            account_holder: self.account_holder.clone(),
            transfer_reference: code.to_owned(),
            amount: whole_amount,
            qr_url: url.into(),
        })
    }
}

#[derive(Serialize)]
pub(super) struct PaymentDetails {
    bank_name: String,
    account_number: String,
    account_holder: String,
    transfer_reference: String,
    amount: Decimal,
    qr_url: String,
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn payment_link_binds_amount_account_and_order_reference() {
        let bank = BankTransfer::new(
            "970415".into(),
            "Ngân hàng thử".into(),
            "1234567890".into(),
            "TRUNG TAM THU".into(),
            "compact2".into(),
        )
        .unwrap();
        let details = bank.details("EC-TEST01", Decimal::new(500000, 0)).unwrap();
        let url = Url::parse(&details.qr_url).unwrap();
        assert_eq!(url.host_str(), Some("img.vietqr.io"));
        assert_eq!(url.path(), "/image/970415-1234567890-compact2.png");
        assert!(
            url.query_pairs()
                .any(|(key, value)| key == "addInfo" && value == "EC-TEST01")
        );
        assert!(
            url.query_pairs()
                .any(|(key, value)| key == "amount" && value == "500000")
        );
        assert!(bank.details("EC-TEST01", Decimal::ZERO).is_none());
    }
}
