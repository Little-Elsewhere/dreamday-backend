use std::collections::BTreeMap;

use serde::Serialize;

#[derive(Debug, Default, Serialize)]
#[serde(transparent)]
pub struct FieldErrors(BTreeMap<&'static str, Vec<&'static str>>);

impl FieldErrors {
    pub fn add(
        &mut self,
        field: &'static str,
        codes: impl IntoIterator<Item = impl Into<&'static str>>,
    ) {
        self.0
            .entry(field)
            .or_default()
            .extend(codes.into_iter().map(Into::into));
    }
}
