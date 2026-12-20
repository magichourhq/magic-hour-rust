#[serial_test::serial]
#[tokio::test]
async fn test_create_200_success_all_params() {
    let mut client = magic_hour::Client::default()
        .with_bearer_auth("API_TOKEN")
        .with_environment(magic_hour::Environment::MockServer);
    let res = client
        .v1()
        .lip_sync()
        .create(magic_hour::resources::v1::lip_sync::CreateRequest {
            assets: magic_hour::models::V1LipSyncCreateBodyAssets {
                audio_file_path: "api-assets/id/1234.mp3".to_string(),
                video_file_path: Some("api-assets/id/1234.mp4".to_string()),
                video_source: magic_hour::models::V1LipSyncCreateBodyAssetsVideoSourceEnum::File,
                youtube_url: Some("http://www.example.com".to_string()),
            },
            end_seconds: 5.0,
            height: magic_hour::Patch::new(123),
            max_fps_limit: Some(12.0),
            name: Some("My Lip Sync video".to_string()),
            resolution: Some(
                magic_hour::models::V1LipSyncCreateBodyResolutionEnum::Enum480p,
            ),
            start_seconds: 0.0,
            style: Some(magic_hour::models::V1LipSyncCreateBodyStyle {
                generation_mode: Some(
                    magic_hour::models::V1LipSyncCreateBodyStyleGenerationModeEnum::Lite,
                ),
            }),
            width: magic_hour::Patch::new(123),
        })
        .await;
    println!("{res:?}");
    assert!(res.is_ok());
}
