#![forbid(unsafe_code)]
//! BetterOffice presentation slides engine for SigmaOS.

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SlideError {
    #[error("slide index {0} out of bounds")]
    OutOfBounds(usize),
    #[error("cannot remove the last slide")]
    LastSlide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SlideTheme {
    Light,
    Dark,
    Contrast,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slide {
    pub title: String,
    pub body: Vec<String>,
    pub speaker_notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Presentation {
    pub title: String,
    pub theme: SlideTheme,
    pub slides: Vec<Slide>,
}

impl Presentation {
    pub fn new(title: impl Into<String>, theme: SlideTheme) -> Self {
        let title = title.into();
        Self {
            slides: vec![Slide {
                title: title.clone(),
                body: Vec::new(),
                speaker_notes: String::new(),
            }],
            title,
            theme,
        }
    }

    pub fn add_slide(&mut self, slide: Slide) -> usize {
        self.slides.push(slide);
        self.slides.len() - 1
    }

    pub fn reorder(&mut self, from: usize, to: usize) -> Result<(), SlideError> {
        if from >= self.slides.len() {
            return Err(SlideError::OutOfBounds(from));
        }
        if to >= self.slides.len() {
            return Err(SlideError::OutOfBounds(to));
        }
        let s = self.slides.remove(from);
        self.slides.insert(to, s);
        Ok(())
    }

    pub fn remove_slide(&mut self, idx: usize) -> Result<Slide, SlideError> {
        if idx >= self.slides.len() {
            return Err(SlideError::OutOfBounds(idx));
        }
        if self.slides.len() <= 1 {
            return Err(SlideError::LastSlide);
        }
        Ok(self.slides.remove(idx))
    }

    pub fn to_html(&self) -> String {
        let mut out = format!(
            "<!DOCTYPE html><html><meta charset=\"utf-8\"><title>{}</title><body>\n",
            self.title
        );
        for s in &self.slides {
            out.push_str(&format!("<section><h1>{}</h1><ul>", s.title));
            for line in &s.body {
                out.push_str(&format!("<li>{line}</li>"));
            }
            out.push_str("</ul></section>\n");
        }
        out.push_str("</body></html>");
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_presentation_reorder_and_html_aaa() {
        // Arrange
        let mut pres = Presentation::new("Keynote", SlideTheme::Dark);
        let idx = pres.add_slide(Slide {
            title: "Agenda".into(),
            body: vec!["Intro".into(), "Demo".into()],
            speaker_notes: String::new(),
        });

        // Act
        pres.reorder(idx, 0).unwrap();
        let html = pres.to_html();

        // Assert
        assert_eq!(pres.slides[0].title, "Agenda");
        assert!(html.contains("<li>Intro</li>"));
    }

    #[test]
    fn test_remove_last_slide_fails_aaa() {
        // Arrange
        let mut pres = Presentation::new("Solo", SlideTheme::Light);

        // Act
        let err = pres.remove_slide(0);

        // Assert
        assert_eq!(err, Err(SlideError::LastSlide));
    }
}
