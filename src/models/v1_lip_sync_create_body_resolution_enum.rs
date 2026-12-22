/// Defaults to 480p. 720p and higher require a paid plan, a qualifying credit pack purchase or a successful Auto Reload. Each started second is billed at the selected resolution. The source video limits output resolution.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub enum V1LipSyncCreateBodyResolutionEnum {
    #[default]
    #[serde(rename = "1080p")]
    Enum1080p,
    #[serde(rename = "480p")]
    Enum480p,
    #[serde(rename = "4k")]
    Enum4k,
    #[serde(rename = "720p")]
    Enum720p,
}
impl std::fmt::Display for V1LipSyncCreateBodyResolutionEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str_val = match self {
            V1LipSyncCreateBodyResolutionEnum::Enum1080p => "1080p",
            V1LipSyncCreateBodyResolutionEnum::Enum480p => "480p",
            V1LipSyncCreateBodyResolutionEnum::Enum4k => "4k",
            V1LipSyncCreateBodyResolutionEnum::Enum720p => "720p",
        };
        write!(f, "{}", str_val)
    }
}
