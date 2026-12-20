/// V1AiVideoUpscalerCreateBody
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1AiVideoUpscalerCreateBody {
    /// Source video for the upscale job.
    pub assets: crate::models::V1AiVideoUpscalerCreateBodyAssets,
    /// End time of your clip (seconds). Must be greater than start_seconds.
    pub end_seconds: f64,
    /// Give your video a custom name for easy identification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Requires a paid account. `720p` and `1080p` set the shorter side of the output. `2k` and `4k` set the longer side. The aspect ratio stays the same.
    pub resolution: crate::models::V1AiVideoUpscalerCreateBodyResolutionEnum,
    /// Start time of your clip (seconds). Must be ≥ 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_seconds: Option<f64>,
}
