#[derive(Debug)]
pub struct CharacterReplaceClient<'a> {
    base_client: &'a mut crate::core::base_client::BaseClient,
}
impl<'a> CharacterReplaceClient<'a> {
    pub(crate) fn _new(
        base_client: &'a mut crate::core::base_client::BaseClient,
    ) -> Self {
        Self { base_client }
    }
    /// Character Replace
    ///
    /// Recast a subject in existing footage or transfer its motion onto a reference character. Supply assets.video_file_path, assets.image_file_path and the selected start_seconds/end_seconds interval. style.mode replace substitutes the subject in the source scene; animate transfers the performance onto the reference image's character and composition. For face-only identity changes that retain the source body and clothing, use Face Swap Video instead. Costs credits and returns a project ID; poll GET /v1/video-projects/{id} for status and downloads. Read the parameter definitions for model-dependent duration, resolution, prompt direction and subject-selection controls. Review the intended subject, character likeness, action timing and scene continuity.
    ///
    /// POST /v1/character-replace
    pub async fn create(
        &mut self,
        request: super::request_types::CreateRequest,
    ) -> crate::SdkResult<crate::models::V1CharacterReplaceCreateResponse> {
        let url = self.base_client.build_url("/v1/character-replace", None);
        let mut builder = reqwest::Client::default().post(&url);
        builder = builder.header("x-sideko-sdk-language", "rust");
        builder = builder.header("content-type", "application/json");
        builder = builder
            .json(
                &crate::models::V1CharacterReplaceCreateBody {
                    model: request.model,
                    name: request.name,
                    resolution: request.resolution,
                    start_seconds: request.start_seconds,
                    style: request.style,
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
            crate::models::V1CharacterReplaceCreateResponse,
        >(response)
            .await
    }
}
