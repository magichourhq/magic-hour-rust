#[derive(Debug)]
pub struct UploadUrlsClient<'a> {
    base_client: &'a mut crate::core::base_client::BaseClient,
}
impl<'a> UploadUrlsClient<'a> {
    pub(crate) fn _new(
        base_client: &'a mut crate::core::base_client::BaseClient,
    ) -> Self {
        Self { base_client }
    }
    /// Generate asset upload urls
    ///
    /// Generates a list of pre-signed upload URLs for the assets required. This API is only necessary if you want to upload to Magic Hour's storage. Refer to the [Input Files Guide](https://docs.magichour.ai/integration/inputs-and-outputs) for more details.
    ///
    /// The response array will match the order of items in the request body.
    ///
    /// **Valid file extensions per asset type**:
    /// - video: mp4, m4v, mov, webm
    /// - audio: mp3, wav, aac, flac, webm, weba, m4a, opus, ogg, oga, aiff, amr
    /// - image: png, jpg, jpeg, jpe, jfif, heic, heif, webp, avif, jp2, tiff, tif, bmp
    /// - gif: gif, webp, webm
    ///
    /// > Note: `gif` is only supported for face swap API `video_file_path` field.
    ///
    /// To upload an MP4 with `PUT`, run this in Bash from the folder containing `video.mp4`. At the prompt, paste the full `upload_url` for that video, including its query string, without quotes. The URL authorizes the upload. Keep it private and omit your API key.
    ///
    /// `-`-`bash
    /// (
    ///   IFS= read -rsp "Paste upload_url: " upload_url || exit 1
    ///   printf '\n' >&2
    ///   status=$(curl --disable --silent --show-error --globoff --proto '=https' \
    ///     --upload-file video.mp4 --output /dev/null --write-out '%{http_code}' \
    ///     --url "$upload_url") || exit 1
    ///   if [[ "$status" != 2?? ]]; then
    ///     echo "Upload failed (HTTP $status)" >&2
    ///     exit 1
    ///   fi
    ///   echo "Upload complete"
    /// )
    /// `-`-`
    ///
    /// After the upload succeeds, use the `file_path` from the same response item as your project input.
    ///
    ///
    /// POST /v1/files/upload-urls
    pub async fn create(
        &mut self,
        request: super::request_types::CreateRequest,
    ) -> crate::SdkResult<crate::models::V1FilesUploadUrlsCreateResponse> {
        let url = self.base_client.build_url("/v1/files/upload-urls", None);
        let mut builder = reqwest::Client::default().post(&url);
        builder = builder.header("x-sideko-sdk-language", "rust");
        builder = builder.header("content-type", "application/json");
        builder = builder
            .json(
                &crate::models::V1FilesUploadUrlsCreateBody {
                    items: request.items,
                },
            );
        builder = self
            .base_client
            .apply_auths_to_builder(builder, &["bearerAuth"])
            .await?;
        let mut response = builder.send().await?;
        response = self.base_client.error_for_status("POST", response).await?;
        crate::core::response::process_json::<
            crate::models::V1FilesUploadUrlsCreateResponse,
        >(response)
            .await
    }
}
