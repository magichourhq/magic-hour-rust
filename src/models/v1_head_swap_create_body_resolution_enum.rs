/// 1k and 2k require a paid account. This setting overrides `max_resolution`.
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub enum V1HeadSwapCreateBodyResolutionEnum {
    #[default]
    #[serde(rename = "1k")]
    Enum1k,
    #[serde(rename = "2k")]
    Enum2k,
    #[serde(rename = "640px")]
    Enum640px,
}
impl std::fmt::Display for V1HeadSwapCreateBodyResolutionEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str_val = match self {
            V1HeadSwapCreateBodyResolutionEnum::Enum1k => "1k",
            V1HeadSwapCreateBodyResolutionEnum::Enum2k => "2k",
            V1HeadSwapCreateBodyResolutionEnum::Enum640px => "640px",
        };
        write!(f, "{}", str_val)
    }
}
