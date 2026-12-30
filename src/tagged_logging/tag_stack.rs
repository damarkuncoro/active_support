use crate::blank::Blank;

/// Stack of log tags that formats messages as `"[tag1] [tag2] message"`,
/// mirroring `ActiveSupport::TaggedLogging::TagStack`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TagStack {
    tags: Vec<String>,
}

impl TagStack {
    /// Create an empty `TagStack`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Push non-blank tags onto the stack, returning how many were actually pushed.
    pub fn push_tags(&mut self, tags: &[&str]) -> usize {
        let mut pushed = 0;
        for tag in tags {
            if !tag.is_blank() {
                self.tags.push((*tag).to_string());
                pushed += 1;
            }
        }
        pushed
    }

    /// Pop up to `count` tags from the top of the stack.
    pub fn pop_tags(&mut self, count: usize) -> Vec<String> {
        let new_len = self.tags.len().saturating_sub(count);
        self.tags.split_off(new_len)
    }

    /// Remove all tags from the stack.
    pub fn clear(&mut self) {
        self.tags.clear();
    }

    /// Return the currently active tags.
    pub fn tags(&self) -> &[String] {
        &self.tags
    }

    /// Format `message` prefixed by all currently active tags.
    pub fn format_message(&self, message: &str) -> String {
        if self.tags.is_empty() {
            message.to_string()
        } else if self.tags.len() == 1 {
            format!("[{}] {}", self.tags[0], message)
        } else {
            format!("[{}] {}", self.tags.join("] ["), message)
        }
    }

    /// Run `f` with `tags` temporarily pushed onto the stack.
    pub fn tagged<R, F>(&mut self, tags: &[&str], f: F) -> R
    where
        F: FnOnce(&Self) -> R,
    {
        let pushed = self.push_tags(tags);
        let result = f(self);
        self.pop_tags(pushed);
        result
    }
}
