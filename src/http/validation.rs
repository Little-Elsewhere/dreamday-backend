use std::collections::BTreeMap;

use serde::Serialize;

#[derive(Debug, Default, Serialize)]
#[serde(transparent)]
pub(crate) struct FieldErrors(BTreeMap<&'static str, Vec<&'static str>>);

impl FieldErrors {
    pub(crate) fn single(
        field: &'static str,
        codes: impl IntoIterator<Item = impl Into<&'static str>>,
    ) -> FieldErrors {
        let mut errors = FieldErrors::default();
        errors.add(field, codes);
        errors
    }

    pub(crate) fn add(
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
