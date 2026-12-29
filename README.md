# Magic Hour Rust SDK

[![Crates.io Version](https://img.shields.io/crates/v/magic_hour)](https://crates.io/crates/magic_hour)

Magic Hour provides an API (beta) that can be integrated into your own application to generate videos and images using AI.

Webhook documentation can be found [here](https://magichour.ai/docs/webhook).

If you have any questions, please reach out to us via [discord](https://discord.gg/JX5rgsZaJp).

## Install

For a new app, create a Cargo project from an empty directory.

```sh
cargo new magic-hour-quickstart
cd magic-hour-quickstart
```

Add the SDK and Tokio from inside your project directory.

```
cargo add magic_hour
cargo add tokio --features full
```

## Usage

[Generate an API key](https://magichour.ai/developer), then save this as `src/main.rs`:

```rust
use magic_hour::models::{
    V1TextToVideoCreateBodyAspectRatioEnum, V1TextToVideoCreateBodyModelEnum,
    V1TextToVideoCreateBodyResolutionEnum, V1TextToVideoCreateBodyStyle,
    V1VideoProjectsGetResponseStatusEnum as Status,
};
use magic_hour::resources::v1::{text_to_video, video_projects};

#[tokio::main]
async fn main() {
    let token = std::env::var("API_TOKEN").expect("API_TOKEN is not set");
    let mut client = magic_hour::Client::default().with_bearer_auth(&token);

    let project = client
        .v1()
        .text_to_video()
        .create(text_to_video::CreateRequest {
            name: Some("Text to Video quickstart".to_string()),
            model: Some(V1TextToVideoCreateBodyModelEnum::MinimaxH3),
            resolution: Some(V1TextToVideoCreateBodyResolutionEnum::Enum480p),
            aspect_ratio: Some(V1TextToVideoCreateBodyAspectRatioEnum::Enum169),
            end_seconds: 5.0,
            style: V1TextToVideoCreateBodyStyle {
                prompt: "a dog running through a meadow".to_string(),
                ..Default::default()
            },
            ..Default::default()
        })
        .await
        .expect("could not create the video");
    println!("Project ID: {}", project.id);

    // Rendering takes a while, so check until the project finishes.
    loop {
        let video = client
            .v1()
            .video_projects()
            .get(video_projects::GetRequest {
                id: project.id.clone(),
            })
            .await
            .expect("could not get the video");
        println!("Status: {}", video.status);

        match video.status {
            Status::Complete => {
                println!("Download URL: {}", video.downloads[0].url);
                break;
            }
            Status::Error | Status::Canceled => std::process::exit(1),
            _ => tokio::time::sleep(std::time::Duration::from_secs(5)).await,
        }
    }
}
```

Run this in Bash. It uses your exported `API_TOKEN` or prompts for your key without displaying it. This creates a video, uses credits, and prints a download URL.

```bash
(
  if [ -z "${API_TOKEN:-}" ]; then
    printf 'Magic Hour API key: ' >&2
    IFS= read -rs API_TOKEN
    printf '\n' >&2
  fi
  API_TOKEN="${API_TOKEN:?An API key is required}" cargo run
)
```

> [!WARNING]
> Any API call that renders a video will utilize frames in your account.

## Module Documentation and Snippets

### [v1.account](src/resources/v1/account/README.md)

- [list](src/resources/v1/account/README.md#list) - Get account details

### [v1.account.checkout](src/resources/v1/account/checkout/README.md)

- [create](src/resources/v1/account/checkout/README.md#create) - Create checkout

### [v1.ai_clothes_changer](src/resources/v1/ai_clothes_changer/README.md)

- [create](src/resources/v1/ai_clothes_changer/README.md#create) - AI Clothes Changer

### [v1.ai_face_editor](src/resources/v1/ai_face_editor/README.md)

- [create](src/resources/v1/ai_face_editor/README.md#create) - AI Face Editor

### [v1.ai_gif_generator](src/resources/v1/ai_gif_generator/README.md)

- [create](src/resources/v1/ai_gif_generator/README.md#create) - AI GIF Generator

### [v1.ai_headshot_generator](src/resources/v1/ai_headshot_generator/README.md)

- [create](src/resources/v1/ai_headshot_generator/README.md#create) - AI Headshot Generator

### [v1.ai_image_editor](src/resources/v1/ai_image_editor/README.md)

- [create](src/resources/v1/ai_image_editor/README.md#create) - AI Image Editor

### [v1.ai_image_generator](src/resources/v1/ai_image_generator/README.md)

- [create](src/resources/v1/ai_image_generator/README.md#create) - AI Image Generator

### [v1.ai_image_upscaler](src/resources/v1/ai_image_upscaler/README.md)

- [create](src/resources/v1/ai_image_upscaler/README.md#create) - AI Image Upscaler

### [v1.ai_meme_generator](src/resources/v1/ai_meme_generator/README.md)

- [create](src/resources/v1/ai_meme_generator/README.md#create) - AI Meme Generator

### [v1.ai_music_generator](src/resources/v1/ai_music_generator/README.md)

- [create](src/resources/v1/ai_music_generator/README.md#create) - AI Music Generator

### [v1.ai_qr_code_generator](src/resources/v1/ai_qr_code_generator/README.md)

- [create](src/resources/v1/ai_qr_code_generator/README.md#create) - AI QR Code Generator

### [v1.ai_talking_photo](src/resources/v1/ai_talking_photo/README.md)

- [create](src/resources/v1/ai_talking_photo/README.md#create) - AI Talking Photo

### [v1.ai_ugc_ad](src/resources/v1/ai_ugc_ad/README.md)

- [create](src/resources/v1/ai_ugc_ad/README.md#create) - AI UGC Ad Generator

### [v1.ai_video_editor](src/resources/v1/ai_video_editor/README.md)

- [create](src/resources/v1/ai_video_editor/README.md#create) - AI Video Editor

### [v1.ai_video_translator](src/resources/v1/ai_video_translator/README.md)

- [create](src/resources/v1/ai_video_translator/README.md#create) - AI Video Translator

### [v1.ai_video_upscaler](src/resources/v1/ai_video_upscaler/README.md)

- [create](src/resources/v1/ai_video_upscaler/README.md#create) - AI Video Upscaler

### [v1.ai_voice_cloner](src/resources/v1/ai_voice_cloner/README.md)

- [create](src/resources/v1/ai_voice_cloner/README.md#create) - AI Voice Cloner

### [v1.ai_voice_generator](src/resources/v1/ai_voice_generator/README.md)

- [create](src/resources/v1/ai_voice_generator/README.md#create) - AI Voice Generator

### [v1.animation](src/resources/v1/animation/README.md)

- [create](src/resources/v1/animation/README.md#create) - Animation

### [v1.audio_projects](src/resources/v1/audio_projects/README.md)

- [delete](src/resources/v1/audio_projects/README.md#delete) - Delete audio
- [get](src/resources/v1/audio_projects/README.md#get) - Get audio details

### [v1.audio_to_video](src/resources/v1/audio_to_video/README.md)

- [create](src/resources/v1/audio_to_video/README.md#create) - Audio-to-Video

### [v1.auto_subtitle_generator](src/resources/v1/auto_subtitle_generator/README.md)

- [create](src/resources/v1/auto_subtitle_generator/README.md#create) - Auto Subtitle Generator

### [v1.body_swap](src/resources/v1/body_swap/README.md)

- [create](src/resources/v1/body_swap/README.md#create) - Body Swap

### [v1.character_replace](src/resources/v1/character_replace/README.md)

- [create](src/resources/v1/character_replace/README.md#create) - Character Replace

### [v1.estimate.audio](src/resources/v1/estimate/audio/README.md)

- [list](src/resources/v1/estimate/audio/README.md#list) - Estimate audio credits

### [v1.estimate.image](src/resources/v1/estimate/image/README.md)

- [list](src/resources/v1/estimate/image/README.md#list) - Estimate image credits

### [v1.estimate.video](src/resources/v1/estimate/video/README.md)

- [list](src/resources/v1/estimate/video/README.md#list) - Estimate video credits

### [v1.face_detection](src/resources/v1/face_detection/README.md)

- [create](src/resources/v1/face_detection/README.md#create) - Face Detection
- [get](src/resources/v1/face_detection/README.md#get) - Get face detection details

### [v1.face_swap](src/resources/v1/face_swap/README.md)

- [create](src/resources/v1/face_swap/README.md#create) - Face Swap Video

### [v1.face_swap_photo](src/resources/v1/face_swap_photo/README.md)

- [create](src/resources/v1/face_swap_photo/README.md#create) - Face Swap Photo

### [v1.files.upload_urls](src/resources/v1/files/upload_urls/README.md)

- [create](src/resources/v1/files/upload_urls/README.md#create) - Generate asset upload urls

### [v1.head_swap](src/resources/v1/head_swap/README.md)

- [create](src/resources/v1/head_swap/README.md#create) - Head Swap

### [v1.image_background_remover](src/resources/v1/image_background_remover/README.md)

- [create](src/resources/v1/image_background_remover/README.md#create) - Image Background Remover

### [v1.image_projects](src/resources/v1/image_projects/README.md)

- [delete](src/resources/v1/image_projects/README.md#delete) - Delete image
- [get](src/resources/v1/image_projects/README.md#get) - Get image details

### [v1.image_to_video](src/resources/v1/image_to_video/README.md)

- [create](src/resources/v1/image_to_video/README.md#create) - Image-to-Video

### [v1.lip_sync](src/resources/v1/lip_sync/README.md)

- [create](src/resources/v1/lip_sync/README.md#create) - Lip Sync

### [v1.photo_colorizer](src/resources/v1/photo_colorizer/README.md)

- [create](src/resources/v1/photo_colorizer/README.md#create) - Photo Colorizer

### [v1.saved_items](src/resources/v1/saved_items/README.md)

- [list](src/resources/v1/saved_items/README.md#list) - List saved items

### [v1.text_to_video](src/resources/v1/text_to_video/README.md)

- [create](src/resources/v1/text_to_video/README.md#create) - Text-to-Video

### [v1.video_import](src/resources/v1/video_import/README.md)

- [create](src/resources/v1/video_import/README.md#create) - Import Video

### [v1.video_projects](src/resources/v1/video_projects/README.md)

- [delete](src/resources/v1/video_projects/README.md#delete) - Delete video
- [get](src/resources/v1/video_projects/README.md#get) - Get video details
- [list](src/resources/v1/video_projects/README.md#list) - List video projects

### [v1.video_to_video](src/resources/v1/video_to_video/README.md)

- [create](src/resources/v1/video_to_video/README.md#create) - Video-to-Video

### [v1.voices](src/resources/v1/voices/README.md)

- [list](src/resources/v1/voices/README.md#list) - List voices

<!-- MODULE DOCS END -->
