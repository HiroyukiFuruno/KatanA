pub struct StyledComboBox<'a> {
    pub id: &'a str,
    pub selected_text: String,
    pub accessible_label: Option<String>,
    pub width: Option<f32>,
    pub truncate: bool,
}
