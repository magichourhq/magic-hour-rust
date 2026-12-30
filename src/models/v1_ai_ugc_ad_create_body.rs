/// V1AiUgcAdCreateBody
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1AiUgcAdCreateBody {
    pub assets: crate::models::V1AiUgcAdCreateBodyAssets,
    /// Video duration in seconds. Supported values by model:
    /// * kling-3.0: 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15 seconds.
    /// * ltx-2.5: 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20, 25, 30, 35, 40, 45, 50, 55, 60 seconds.
    /// * veo3.1: 4, 6, 8, 15, 22, 29, 36, 43, 50, 57, 64, 71, 78, 85, 92, 99, 106, 113, 120, 127, 134, 141 seconds.
    /// Free plans are limited to 5 seconds unless a credit pack has been purchased.
    pub end_seconds: f64,
    /// Defaults to kling-3.0 with a paid plan, a qualifying credit pack purchase or a successful Auto Reload. Otherwise, the default is ltx-2.5.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<crate::models::V1AiUgcAdCreateBodyModelEnum>,
    /// Defaults to 720p with a paid plan, a qualifying credit pack purchase or a successful Auto Reload. Otherwise, the default is 480p. The API rejects resolutions unavailable for your model or account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<crate::models::V1AiUgcAdCreateBodyResolutionEnum>,
    /// The words the actor should speak. Character limits apply after trimming:
    /// * kling-3.0: 2304 characters.
    /// * ltx-2.5: 9804 characters.
    /// * veo3.1: 2500 characters.
    /// LTX and Kling dialogue wrappers count toward their model prompt limit.
    pub script: String,
    #[serde(flatten)]
    pub additional_properties: std::collections::HashMap<String, serde_json::Value>,
}
