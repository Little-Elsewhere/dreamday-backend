use serde::Deserialize;

use crate::http::validation::FieldErrors;
use crate::shared::display_name::DisplayName;

#[derive(Deserialize)]
pub(crate) struct UpdateMeRequest {
    pub(crate) display_name: String,
}

impl TryFrom<UpdateMeRequest> for DisplayName {
    type Error = FieldErrors;

    fn try_from(request: UpdateMeRequest) -> Result<DisplayName, FieldErrors> {
        DisplayName::parse(&request.display_name)
            .map_err(|codes| FieldErrors::single("display_name", codes))
    }
}
