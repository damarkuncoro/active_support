//! Array core extensions from ActiveSupport.

mod array_ext_trait;
mod compact_blank;
mod fifth;
mod forty_two;
mod fourth;
mod from;
mod in_groups;
mod in_groups_of;
mod many;
mod second;
mod sole;
mod split;
mod third;
mod to;
mod to_sentence;
mod without;

pub use array_ext_trait::ArrayExt;
pub use compact_blank::compact_blank;
pub use fifth::fifth;
pub use forty_two::forty_two;
pub use fourth::fourth;
pub use from::from;
pub use in_groups::in_groups;
pub use in_groups_of::in_groups_of;
pub use many::many;
pub use second::second;
pub use sole::sole;
pub use split::split;
pub use third::third;
pub use to::to;
pub use to_sentence::to_sentence;
pub use without::without;
