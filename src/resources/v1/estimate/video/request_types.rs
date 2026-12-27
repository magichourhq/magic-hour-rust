/// ListRequest
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct ListRequest {
    /// The `end_seconds` of the create request. Used by every tool.
    pub end_seconds: f64,
    /// The create endpoint to price, named by its path. For example `image-to-video` for `POST /v1/image-to-video`.
    pub tool: crate::models::V1EstimateVideoListToolEnum,
    /// The `audio` of the create request. Used by `image-to-video`, `text-to-video`. Defaults to `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<bool>,
    /// Whether the create request sends `references`. If any is a video, set `has_video_reference` instead, which implies this and prices the video input. Used by `text-to-video`, where it can change the model that `default` selects. Defaults to `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_references: Option<bool>,
    /// Whether any of the create request's `references` is a video. Used by `text-to-video`. Defaults to `false`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_video_reference: Option<bool>,
    /// The `style.mode` of the create request. Used by `character-replace`. Defaults to `replace`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<crate::models::V1EstimateVideoListModeEnum>,
    /// The `model` of the create request. Used by `image-to-video`, `text-to-video`, `ai-ugc-ad`, `ai-video-editor`, `character-replace`. `image-to-video` and `text-to-video` default to `default`, the model the create request picks for your plan, resolution and duration. For `ai-video-editor`, omit the model or pass `default` to price the plan default. For `character-replace`, omit the model to price `wan-animate`, the create request's default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    /// The `resolution` of the create request. Used by `image-to-video`, `text-to-video`, `ai-ugc-ad`, `ai-video-editor`, `character-replace`, `audio-to-video`, `ai-video-translator`, `ai-video-upscaler`, `face-swap`. `image-to-video`, `text-to-video`, `ai-video-editor` and `character-replace` default to the resolution the create request uses for your model and plan. `ai-video-translator` and `face-swap` default to `480p`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub resolution: Option<String>,
    /// The `start_seconds` of the create request, for tools whose create request has it. Defaults to 0.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub start_seconds: Option<f64>,
}
