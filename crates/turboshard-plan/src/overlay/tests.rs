//! Properties of overlays.

use bolero::check;

use super::*;

#[test]
fn an_overlay_serializes_back_to_itself() {
    check!().with_type::<Overlay>().for_each(|overlay| {
        let json = serde_json::to_string(overlay).unwrap_or_default();
        assert_eq!(
            serde_json::from_str::<Overlay>(&json).ok().as_ref(),
            Some(overlay)
        );
    });
}

#[test]
fn an_overlay_with_an_unknown_key_or_a_broken_template_fails() {
    check!().with_type::<Overlay>().for_each(|overlay| {
        let mut json = serde_json::to_value(overlay).unwrap_or_default();
        if let Some(object) = json.as_object_mut() {
            object.insert("when".to_owned(), "{".into());
        }
        assert!(serde_json::from_value::<Overlay>(json.clone()).is_err());
        if let Some(object) = json.as_object_mut() {
            object.insert("unless".to_owned(), "x".into());
        }
        assert!(serde_json::from_value::<Overlay>(json).is_err());
    });
}
