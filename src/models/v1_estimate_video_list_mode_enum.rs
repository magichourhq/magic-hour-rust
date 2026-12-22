/// The `style.mode` of the create request. Used by `character-replace`. Defaults to `replace`.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub enum V1EstimateVideoListModeEnum {
    #[default]
    #[serde(rename = "animate")]
    Animate,
    #[serde(rename = "replace")]
    Replace,
}
impl std::fmt::Display for V1EstimateVideoListModeEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str_val = match self {
            V1EstimateVideoListModeEnum::Animate => "animate",
            V1EstimateVideoListModeEnum::Replace => "replace",
        };
        write!(f, "{}", str_val)
    }
}
