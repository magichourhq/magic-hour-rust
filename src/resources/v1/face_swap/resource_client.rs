#[derive(Debug)]
pub struct FaceSwapClient<'a> {
    base_client: &'a mut crate::core::base_client::BaseClient,
}
impl<'a> FaceSwapClient<'a> {
    pub(crate) fn _new(
        base_client: &'a mut crate::core::base_client::BaseClient,
    ) -> Self {
        Self { base_client }
    }
    /// Face Swap Video
    ///
    /// Replace facial identity in an existing video while retaining the source body, clothing, scene and performance. Supply assets.video_source, the matching video_file_path or youtube_url, and start_seconds/end_seconds. Use a replacement image for all-faces mode, or detected-face mappings for individual-faces mode. For whole-character recasting or motion transfer to a reference character, use Character Replace instead. Costs credits and returns a project ID; poll GET /v1/video-projects/{id} for status and downloads. Read the parameter definitions for face selection, version and plan constraints. Review identity, occlusions, temporal stability and whether other people remain unchanged.
    ///
    /// POST /v1/face-swap
    pub async fn create(
        &mut self,
        request: super::request_types::CreateRequest,
    ) -> crate::SdkResult<crate::models::V1FaceSwapCreateResponse> {
        let url = self.base_client.build_url("/v1/face-swap", None);
        let mut builder = reqwest::Client::default().post(&url);
        builder = builder.header("x-sideko-sdk-language", "rust");
        builder = builder.header("content-type", "application/json");
        builder = builder
            .json(
                &crate::models::V1FaceSwapCreateBody {
                    height: request.height,
                    name: request.name,
                    resolution: request.resolution,
                    style: request.style,
                    width: request.width,
                    assets: request.assets,
                    end_seconds: request.end_seconds,
                    start_seconds: request.start_seconds,
                },
            );
        builder = self
            .base_client
            .apply_auths_to_builder(builder, &["bearerAuth"])
            .await?;
        let mut response = builder.send().await?;
        response = self.base_client.error_for_status("POST", response).await?;
        crate::core::response::process_json::<
            crate::models::V1FaceSwapCreateResponse,
        >(response)
            .await
    }
}
