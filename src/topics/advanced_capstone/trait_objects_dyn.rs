//! @title OOP Patterns, dyn Trait Objects, Vtables & Typestate Design
//! @chapter Ch. 17 (2018/2021) / Ch. 18 (3rd Ed. 2024: OOP Features)
//! @editions 2018, 2021, 2024
//! @summary Contrast monomorphized `T: Draw` vs dynamic-dispatch `Box<dyn Draw>` fat pointers `(data_ptr, vtable_ptr)`, dyn-compatibility rules, and State vs Typestate patterns.
//! @order 1

use crate::outln;

pub trait Draw {
    fn draw(&self) -> String;
}

pub struct Button {
    pub width: u32,
    pub height: u32,
    pub label: String,
}

impl Draw for Button {
    fn draw(&self) -> String {
        format!("[Button {}x{}: {}]", self.width, self.height, self.label)
    }
}

pub struct SelectBox {
    pub width: u32,
    pub options: Vec<&'static str>,
}

impl Draw for SelectBox {
    fn draw(&self) -> String {
        format!("[SelectBox w={}: {:?}]", self.width, self.options)
    }
}

/// Heterogeneous GUI screen storing distinct types (`Button`, `SelectBox`) in a single `Vec`
/// via `Box<dyn Draw>` trait objects (impossible with `Vec<T>` where `T: Draw`!).
pub struct Screen {
    pub components: Vec<Box<dyn Draw>>,
}

impl Screen {
    pub fn render_all(&self) -> Vec<String> {
        self.components.iter().map(|c| c.draw()).collect()
    }
}

/// Classic Ch. 17.3 / 18.3 Type-State Pattern alternative to OOP dynamic State objects:
/// invalid transitions (`DraftPost::content()`) fail at COMPILE TIME instead of returning empty strings!
pub struct DraftPost {
    content: String,
}
pub struct PendingReviewPost {
    content: String,
}
pub struct PublishedPost {
    content: String,
}

impl DraftPost {
    pub fn new() -> Self {
        Self { content: String::new() }
    }
    pub fn add_text(&mut self, text: &str) {
        self.content.push_str(text);
    }
    pub fn request_review(self) -> PendingReviewPost {
        PendingReviewPost { content: self.content }
    }
}

impl Default for DraftPost {
    fn default() -> Self {
        Self::new()
    }
}

impl PendingReviewPost {
    pub fn approve(self) -> PublishedPost {
        PublishedPost { content: self.content }
    }
}

impl PublishedPost {
    pub fn content(&self) -> &str {
        &self.content
    }
}

pub fn demo() -> String {
    let mut buf = String::new();
    let screen = Screen {
        components: vec![
            Box::new(SelectBox { width: 75, options: vec!["Yes", "No", "Maybe"] }),
            Box::new(Button { width: 50, height: 10, label: "OK".into() }),
        ],
    };
    outln!(buf, "Heterogeneous dyn Draw render: {:?}", screen.render_all());
    outln!(
        buf,
        "Pointer sizes => Box<Button>:{}B (thin) vs Box<dyn Draw>:{}B (fat: data_ptr + vtable_ptr)",
        std::mem::size_of::<Box<Button>>(),
        std::mem::size_of::<Box<dyn Draw>>()
    );

    let mut post = DraftPost::new();
    post.add_text("I ate a salad for lunch today");
    let review = post.request_review();
    let published = review.approve();
    outln!(buf, "Type-state workflow published content: {:?}", published.content());
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_renders_heterogeneous_trait_objects() {
        let s = Screen {
            components: vec![
                Box::new(Button { width: 10, height: 5, label: "Go".into() }),
                Box::new(SelectBox { width: 20, options: vec!["A", "B"] }),
            ],
        };
        assert_eq!(s.render_all(), vec!["[Button 10x5: Go]", "[SelectBox w=20: [\"A\", \"B\"]]"]);
    }

    #[test]
    fn dyn_trait_box_is_two_pointer_words() {
        assert_eq!(std::mem::size_of::<Box<dyn Draw>>(), 2 * std::mem::size_of::<usize>());
    }

    #[test]
    fn typestate_blog_workflow_transitions() {
        let mut draft = DraftPost::new();
        draft.add_text("rust");
        let pub_post = draft.request_review().approve();
        assert_eq!(pub_post.content(), "rust");
    }
}
