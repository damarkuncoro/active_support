//! String core extensions from ActiveSupport.

mod at;
mod first;
mod from;
mod indent;
mod last;
mod remove;
mod squish;
mod str_ext_trait;
mod strip_heredoc;
mod to;
mod truncate;
mod truncate_words;

pub use at::at;
pub use first::first;
pub use from::from;
pub use indent::indent_with;
pub use last::last;
pub use remove::remove;
pub use squish::squish;
pub use str_ext_trait::StrExt;
pub use strip_heredoc::strip_heredoc;
pub use to::to;
pub use truncate::truncate_with_omission;
pub use truncate_words::truncate_words_with_omission;
