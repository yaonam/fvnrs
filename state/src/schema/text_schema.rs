use std::borrow::Cow;

use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct TextBoxSchema {
    pub say_schema: SaySchema,
    pub text_color: Option<String>,

    /// For NVL mode. Keeps track of text within the scene.
    pub text_history: Option<Vec<SaySchema>>,

    /// In pixels (1920x1080) where origin is top left of screen. (x,y)
    pub size: Option<[f32; 2]>,
    pub position: Option<[f32; 2]>,
    pub visible: bool,

    /// Flip to true on new text
    pub start_scroll: bool,
}

impl Default for TextBoxSchema {
    fn default() -> Self {
        Self {
            say_schema: SaySchema::default(),
            text_color: None,
            text_history: None,
            size: None,
            position: None,
            visible: true,
            start_scroll: false,
        }
    }
}

impl TextBoxSchema {
    pub fn clear_start_scroll(&mut self) {
        self.start_scroll = false;
    }

    pub fn enable_nvl_mode(&mut self) {
        if self.text_history.is_none() {
            self.text_history = Some(Vec::new());
            self.say_schema = SaySchema::default();
        }
    }

    pub fn disable_nvl_mode(&mut self) {
        self.text_history = None;
        self.say_schema = SaySchema::default();
    }

    pub fn apply(&mut self, say: &SaySchema) {
        let old_text_schema = std::mem::replace(&mut self.say_schema, say.clone());
        self.text_color = None;
        if let Some(history) = &mut self.text_history
            && !old_text_schema.text.is_empty()
        {
            // NVL mode
            history.push(old_text_schema);
        }
        // Retain position and visibility
        self.start_scroll = true;
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug, Default)]
pub struct SaySchema {
    pub character_name: Cow<'static, str>,
    pub character_color: Cow<'static, str>,
    pub text: Cow<'static, str>,
}

impl SaySchema {
    pub const fn new(
        character_name: &'static str,
        charactor_color: &'static str,
        text: &'static str,
    ) -> Self {
        Self {
            character_name: Cow::Borrowed(character_name),
            character_color: Cow::Borrowed(charactor_color),
            text: Cow::Borrowed(text),
        }
    }
}

// TODO: Refactor to LIFO stack?
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct TextModifiers {
    pub color: Option<String>,
    pub size: Option<f32>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
}

impl Default for TextModifiers {
    fn default() -> Self {
        Self {
            color: Some("#FFFFFF".to_string()),
            size: None,
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
        }
    }
}
