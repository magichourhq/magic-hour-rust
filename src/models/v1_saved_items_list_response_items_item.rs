/// V1SavedItemsListResponseItemsItem
#[derive(serde::Serialize, serde::Deserialize, Debug, Default, Clone)]
pub struct V1SavedItemsListResponseItemsItem {
    pub assets: Vec<crate::models::V1SavedItemsListResponseItemsItemAssetsItem>,
    /// Pass this path in the Image Editor's `assets.image_file_paths`. Collages are saved references. For a single image, include the saved item's @name in the prompt to use it as a reference, or omit the mention to edit it as a photo.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_path: Option<String>,
    /// Unique ID of the saved item.
    pub id: String,
    /// User-provided name of the saved item.
    #[serde(deserialize_with = "crate::core::patch::deserialize_required_nullable")]
    pub name: Option<String>,
    /// Saved item type.
    #[serde(rename = "type")]
    pub type_: crate::models::V1SavedItemsListResponseItemsItemTypeEnum,
}
