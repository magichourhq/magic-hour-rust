/// Use `640px` or omit all size settings for Qwen Image 2.1. It keeps the body image's shape with a 640px long edge. In group photos it targets the largest detected person, and other people may also change. `1k` and `2k` use Qwen Edit and require a paid account.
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
