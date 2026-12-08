/// Optional style controls for replace vs animate mode and subject selection.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1CharacterReplaceCreateBodyStyle {
    /// Processing mode. `replace` swaps the detected subject with your reference character. `animate` transfers motion from the video onto your character image.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<crate::models::V1CharacterReplaceCreateBodyStyleModeEnum>,
    /// On-frame markers for manual subject selection. Required when `selection_mode` is `point`. Ignored when `selection_mode` is `auto` or omitted. Rejected for models without subject selection (supported by `wan-animate`, `minimax-h3`). `minimax-h3` subject `points` are `replace`-only; `animate` with `selection_mode` `point` returns 422, and with `auto` or no `selection_mode` the points are ignored. MiniMax H3 manual replacement accepts 1 to 10 points; each must satisfy `start_seconds <= time_seconds < end_seconds`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub points: Option<Vec<crate::models::V1CharacterReplaceCreateBodyStylePointsItem>>,
    /// Optional direction. Supported by kling-3.0, kling-4.0, minimax-h3. Maximum length in characters: `kling-3.0` 2,090 in replace mode and 2,500 in animate mode; `kling-4.0` 10,000; `minimax-h3` 2,000. Longer prompts are rejected with 422 before the project is created. For MiniMax H3 in replace mode, ignored and not saved when `selection_mode` is `point`; applies only to automatic person selection.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prompt: Option<String>,
    /// How to locate the subject in the source video. `auto` detects a person automatically. `point` uses your `points` to mark the subject and is supported by `wan-animate`, `minimax-h3`. `minimax-h3` subject `points` are `replace`-only; `animate` with `selection_mode` `point` returns 422, and with `auto` or no `selection_mode` the points are ignored. Defaults to `auto`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub selection_mode: Option<
        crate::models::V1CharacterReplaceCreateBodyStyleSelectionModeEnum,
    >,
}
