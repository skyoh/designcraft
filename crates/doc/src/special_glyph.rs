//! Special glyphs: glyphs of a font that no character stands for, placed in text by glyph ID.
//!
//! Each is one [`SPECIAL_GLYPH`] character in the story; [`crate::Story::glyphs`] holds one
//! [`SpecialGlyph`] per character, in text order. The ID is an index into the font of the text
//! around it, so it draws the right shape only in that font.

use serde::{Deserialize, Serialize};

pub const SPECIAL_GLYPH: char = '\u{E013}';

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpecialGlyph {
    /// The glyph ID; `None` when the file did not say which glyph it is.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<u32>,
}
