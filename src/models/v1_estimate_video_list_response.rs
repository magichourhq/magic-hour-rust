/// Success
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1EstimateVideoListResponse {
    /// Credits a create request with these fields charges.
    pub estimated_credits: i64,
    /// Model used for `estimated_credits`. Only returned for `image-to-video` and `text-to-video`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// Resolution used for `estimated_credits`. Only returned for `image-to-video` and `text-to-video`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
}
