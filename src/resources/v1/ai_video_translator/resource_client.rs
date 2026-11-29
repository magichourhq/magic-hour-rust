#[derive(Debug)]
pub struct AiVideoTranslatorClient<'a> {
    base_client: &'a mut crate::core::base_client::BaseClient,
}
impl<'a> AiVideoTranslatorClient<'a> {
    pub(crate) fn _new(
        base_client: &'a mut crate::core::base_client::BaseClient,
    ) -> Self {
        Self { base_client }
    }
    /// AI Video Translator
    ///
    /// Dub a source video's speech into a supported target language while preserving the speaker's voice and synchronizing lip movements. Supply assets.video_file_path, target_language and end_seconds; start_seconds selects the segment's start. Translation, voice preservation and lip sync are included in one operation, so separate voice cloning and lip-sync jobs are unnecessary for the same dub. For an already prepared replacement recording, use the Lip Sync API instead. Costs credits and returns a project ID; poll GET /v1/video-projects/{id} for status and downloads. Read the parameter definitions for current language, duration, resolution and plan constraints. Review translated meaning, voice likeness and lip timing in the finished video.
    ///
    /// POST /v1/ai-video-translator
    pub async fn create(
        &mut self,
        request: super::request_types::CreateRequest,
    ) -> crate::SdkResult<crate::models::V1AiVideoTranslatorCreateResponse> {
        let url = self.base_client.build_url("/v1/ai-video-translator", None);
        let mut builder = reqwest::Client::default().post(&url);
        builder = builder.header("x-sideko-sdk-language", "rust");
        builder = builder.header("content-type", "application/json");
        builder = builder
            .json(
                &crate::models::V1AiVideoTranslatorCreateBody {
                    name: request.name,
                    resolution: request.resolution,
                    start_seconds: request.start_seconds,
                    assets: request.assets,
                    end_seconds: request.end_seconds,
                    target_language: request.target_language,
                },
            );
        builder = self
            .base_client
            .apply_auths_to_builder(builder, &["bearerAuth"])
            .await?;
        let mut response = builder.send().await?;
        response = self.base_client.error_for_status("POST", response).await?;
        crate::core::response::process_json::<
            crate::models::V1AiVideoTranslatorCreateResponse,
        >(response)
            .await
    }
}
