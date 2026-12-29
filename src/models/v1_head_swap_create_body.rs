/// V1HeadSwapCreateBody
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1HeadSwapCreateBody {
    /// Provide the body and head images for head swap
    pub assets: crate::models::V1HeadSwapCreateBodyAssets,
    /// Deprecated: use `resolution`. Still accepted with Qwen Edit as a larger-dimension cap, limited by your plan (up to 2048px). Ignored when `resolution` is provided.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_resolution: Option<i64>,
    /// Give your image a custom name for easy identification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Use `640px` or omit all size settings for Qwen Image 2.1. It keeps the body image's shape with a 640px long edge. In group photos it targets the largest detected person, and other people may also change. `1k` and `2k` use Qwen Edit and require a paid account.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<crate::models::V1HeadSwapCreateBodyResolutionEnum>,
}
