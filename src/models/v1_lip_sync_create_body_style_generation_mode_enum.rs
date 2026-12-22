/// Choose a lip sync mode. Pricing is per started second at the selected resolution.
/// * `lite` - Fast lip sync - best for simple videos. Costs 25 credits per second at 480p.
/// * `standard` - Natural, accurate lip sync - best for most creators. Requires visible mouth movement in the opening seconds of the input video. Costs 25 credits per second at 480p.
/// * `pro` - Premium fidelity with enhanced detail - best for professionals. Requires visible mouth movement in the opening seconds of the input video. Costs 50 credits per second at 480p. Requires a paid plan, a qualifying credit pack purchase or a successful Auto Reload.
///
/// If your source is a still image, including a still image saved as a static video, use [AI Talking Photo](https://docs.magichour.ai/api-reference/video-projects/ai-talking-photo) with the original image and your audio instead.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub enum V1LipSyncCreateBodyStyleGenerationModeEnum {
    #[default]
    #[serde(rename = "lite")]
    Lite,
    #[serde(rename = "pro")]
    Pro,
    #[serde(rename = "standard")]
    Standard,
}
impl std::fmt::Display for V1LipSyncCreateBodyStyleGenerationModeEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str_val = match self {
            V1LipSyncCreateBodyStyleGenerationModeEnum::Lite => "lite",
            V1LipSyncCreateBodyStyleGenerationModeEnum::Pro => "pro",
            V1LipSyncCreateBodyStyleGenerationModeEnum::Standard => "standard",
        };
        write!(f, "{}", str_val)
    }
}
