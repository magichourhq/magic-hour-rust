/// The AI model to use for image generation. Each model has different capabilities and costs.
///
/// **Models:**
/// - `default` - Use the model we recommend, which will change over time. This is recommended unless you need a specific model. This is the default behavior.
/// - `flux-2-klein` - from 5 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: free, creator, pro, business
///   - Image count allowed: 1
/// - `flux-3-klein` - from 5 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: free, creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `flux-schnell` - from 5 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: free, creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `gpt-image-2` - from 50 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `gpt-image-2.5-flare` - from 100 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `gpt-image-2.6-sunburst` - from 100 credits/image
///   - Supported resolutions: 1k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `krea-2` - from 10 credits/image
///   - Supported resolutions: 640px, 1k
///   - Available for tiers: free, creator, pro, business
///   - Image count allowed: 1
/// - `mai-image-2.7` - from 75 credits/image
///   - Supported resolutions: 1k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `mai-image-2.7-flash` - from 25 credits/image
///   - Supported resolutions: 1k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `nano-banana` - from 50 credits/image
///   - Supported resolutions: 640px, 1k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `nano-banana-2` - from 100 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 4, 9, 16
/// - `nano-banana-2-lite` - from 50 credits/image
///   - Supported resolutions: 640px, 1k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `nano-banana-2.1` - from 50 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 4, 9, 16
/// - `nano-banana-3` - from 50 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 4, 9, 16
/// - `nano-banana-pro` - from 150 credits/image
///   - Supported resolutions: 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 4, 9, 16
/// - `qwen-image-2.1` - from 10 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: free, creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `seedream-v4` - from 40 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `seedream-v4.5` - from 50 credits/image
///   - Supported resolutions: 640px, 1k, 2k, 4k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `seedream-v5-flash` - from 30 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `seedream-v5-pro` - from 75 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
/// - `z-image-turbo` - from 5 credits/image
///   - Supported resolutions: 640px, 1k, 2k
///   - Available for tiers: free, creator, pro, business
///   - Image count allowed: 1, 2, 3, 4
///
/// **Deprecated Enum Values:**
/// - `seedream` - Use `seedream-v4` instead.
///
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub enum V1AiImageGeneratorCreateBodyModelEnum {
    #[default]
    #[serde(rename = "default")]
    Default,
    #[serde(rename = "flux-2-klein")]
    Flux2Klein,
    #[serde(rename = "flux-3-klein")]
    Flux3Klein,
    #[serde(rename = "flux-schnell")]
    FluxSchnell,
    #[serde(rename = "gpt-image-2")]
    GptImage2,
    #[serde(rename = "gpt-image-2.5-flare")]
    GptImage25Flare,
    #[serde(rename = "gpt-image-2.6-sunburst")]
    GptImage26Sunburst,
    #[serde(rename = "krea-2")]
    Krea2,
    #[serde(rename = "mai-image-2.7")]
    MaiImage27,
    #[serde(rename = "mai-image-2.7-flash")]
    MaiImage27Flash,
    #[serde(rename = "nano-banana")]
    NanoBanana,
    #[serde(rename = "nano-banana-2")]
    NanoBanana2,
    #[serde(rename = "nano-banana-2-lite")]
    NanoBanana2Lite,
    #[serde(rename = "nano-banana-2.1")]
    NanoBanana21,
    #[serde(rename = "nano-banana-3")]
    NanoBanana3,
    #[serde(rename = "nano-banana-pro")]
    NanoBananaPro,
    #[serde(rename = "qwen-image-2.1")]
    QwenImage21,
    #[serde(rename = "seedream")]
    Seedream,
    #[serde(rename = "seedream-v4")]
    SeedreamV4,
    #[serde(rename = "seedream-v4.5")]
    SeedreamV45,
    #[serde(rename = "seedream-v5-flash")]
    SeedreamV5Flash,
    #[serde(rename = "seedream-v5-pro")]
    SeedreamV5Pro,
    #[serde(rename = "z-image-turbo")]
    ZImageTurbo,
}
impl std::fmt::Display for V1AiImageGeneratorCreateBodyModelEnum {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let str_val = match self {
            V1AiImageGeneratorCreateBodyModelEnum::Default => "default",
            V1AiImageGeneratorCreateBodyModelEnum::Flux2Klein => "flux-2-klein",
            V1AiImageGeneratorCreateBodyModelEnum::Flux3Klein => "flux-3-klein",
            V1AiImageGeneratorCreateBodyModelEnum::FluxSchnell => "flux-schnell",
            V1AiImageGeneratorCreateBodyModelEnum::GptImage2 => "gpt-image-2",
            V1AiImageGeneratorCreateBodyModelEnum::GptImage25Flare => {
                "gpt-image-2.5-flare"
            }
            V1AiImageGeneratorCreateBodyModelEnum::GptImage26Sunburst => {
                "gpt-image-2.6-sunburst"
            }
            V1AiImageGeneratorCreateBodyModelEnum::Krea2 => "krea-2",
            V1AiImageGeneratorCreateBodyModelEnum::MaiImage27 => "mai-image-2.7",
            V1AiImageGeneratorCreateBodyModelEnum::MaiImage27Flash => {
                "mai-image-2.7-flash"
            }
            V1AiImageGeneratorCreateBodyModelEnum::NanoBanana => "nano-banana",
            V1AiImageGeneratorCreateBodyModelEnum::NanoBanana2 => "nano-banana-2",
            V1AiImageGeneratorCreateBodyModelEnum::NanoBanana2Lite => {
                "nano-banana-2-lite"
            }
            V1AiImageGeneratorCreateBodyModelEnum::NanoBanana21 => "nano-banana-2.1",
            V1AiImageGeneratorCreateBodyModelEnum::NanoBanana3 => "nano-banana-3",
            V1AiImageGeneratorCreateBodyModelEnum::NanoBananaPro => "nano-banana-pro",
            V1AiImageGeneratorCreateBodyModelEnum::QwenImage21 => "qwen-image-2.1",
            V1AiImageGeneratorCreateBodyModelEnum::Seedream => "seedream",
            V1AiImageGeneratorCreateBodyModelEnum::SeedreamV4 => "seedream-v4",
            V1AiImageGeneratorCreateBodyModelEnum::SeedreamV45 => "seedream-v4.5",
            V1AiImageGeneratorCreateBodyModelEnum::SeedreamV5Flash => "seedream-v5-flash",
            V1AiImageGeneratorCreateBodyModelEnum::SeedreamV5Pro => "seedream-v5-pro",
            V1AiImageGeneratorCreateBodyModelEnum::ZImageTurbo => "z-image-turbo",
        };
        write!(f, "{}", str_val)
    }
}
