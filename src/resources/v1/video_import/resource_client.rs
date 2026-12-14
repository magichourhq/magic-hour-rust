#[derive(Debug)]
pub struct VideoImportClient<'a> {
    base_client: &'a mut crate::core::base_client::BaseClient,
}
impl<'a> VideoImportClient<'a> {
    pub(crate) fn _new(
        base_client: &'a mut crate::core::base_client::BaseClient,
    ) -> Self {
        Self { base_client }
    }
    /// Import Video
    ///
    /// Turn an uploaded video into a completed video project, so it can be downloaded and appears in the project history. Nothing is generated and no credits are charged.
    ///
    /// POST /v1/video-import
    pub async fn create(
        &mut self,
        request: super::request_types::CreateRequest,
    ) -> crate::SdkResult<crate::models::V1VideoImportCreateResponse> {
        let url = self.base_client.build_url("/v1/video-import", None);
        let mut builder = reqwest::Client::default().post(&url);
        builder = builder.header("x-sideko-sdk-language", "rust");
        builder = builder.header("content-type", "application/json");
        builder = builder
            .json(
                &crate::models::V1VideoImportCreateBody {
                    name: request.name,
                    assets: request.assets,
                    end_seconds: request.end_seconds,
                },
            );
        builder = self
            .base_client
            .apply_auths_to_builder(builder, &["bearerAuth"])
            .await?;
        let mut response = builder.send().await?;
        response = self.base_client.error_for_status("POST", response).await?;
        crate::core::response::process_json::<
            crate::models::V1VideoImportCreateResponse,
        >(response)
            .await
    }
}
