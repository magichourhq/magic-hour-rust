/// State of Auto Reload on the account.
/// - `disabled`: off or never set up.
/// - `active`: on, with no refill processing or blocked.
/// - `auto_reload_pending`: a refill is processing. Check again shortly.
/// - `payment_failed`: the last refill failed and Auto Reload is paused. In [Developer Billing](https://magichour.ai/developer?tab=analytics-billing), update the payment method in Auto Reload and turn it back on.
/// - `spending_limit_reached`: the monthly limit blocked the last refill.
///
/// After an `insufficient_credits` rejection, resubmit the same request, including any `model` and `resolution` from the rejection, once `credits` covers its `credits_required`. If the rejection omits that field, estimate the same request first.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub enum V1AccountListResponseAutoReloadStatusEnum {
    #[default]
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "auto_reload_pending")]
    AutoReloadPending,
    #[serde(rename = "disabled")]
    Disabled,
    #[serde(rename = "payment_failed")]
    PaymentFailed,
    #[serde(rename = "spending_limit_reached")]
    SpendingLimitReached,
}
impl std::fmt::Display for V1AccountListResponseAutoReloadStatusEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str_val = match self {
            V1AccountListResponseAutoReloadStatusEnum::Active => "active",
            V1AccountListResponseAutoReloadStatusEnum::AutoReloadPending => {
                "auto_reload_pending"
            }
            V1AccountListResponseAutoReloadStatusEnum::Disabled => "disabled",
            V1AccountListResponseAutoReloadStatusEnum::PaymentFailed => "payment_failed",
            V1AccountListResponseAutoReloadStatusEnum::SpendingLimitReached => {
                "spending_limit_reached"
            }
        };
        write!(f, "{}", str_val)
    }
}
