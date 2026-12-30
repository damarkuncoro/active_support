use super::Blank;

impl<T: Blank> Blank for Option<T> {
    fn is_blank(&self) -> bool {
        match self {
            None => true,
            Some(v) => v.is_blank(),
        }
    }
}
