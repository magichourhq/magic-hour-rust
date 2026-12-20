/// V1AiImageUpscalerCreateBody
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1AiImageUpscalerCreateBody {
    /// Provide the assets for upscaling
    pub assets: crate::models::V1AiImageUpscalerCreateBodyAssets,
    /// Give your image a custom name for easy identification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Set the scale factor to 2 or 4. On Free, use 2 unless you've bought a qualifying credit pack or completed an Auto Reload. Either purchase unlocks 4x upscaling. Creator, Pro, and Business support both scale factors.
    pub scale_factor: f64,
    /// Style settings for the upscale. Use `mode` (`"preserve"`, `"balanced"`, or `"creative"`). Defaults to `"balanced"`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<crate::models::V1AiImageUpscalerCreateBodyStyle>,
}
