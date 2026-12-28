//! Sorts lists of any kind with the same code.

/// Puts the items in the order of their numbers. Equal ones stay as they are. The methods of slices do
/// the same, but the compiler writes them out for every kind of item, which makes the website larger.
pub(crate) fn by_number<T>(items: Vec<T>, number: impl Fn(&T) -> usize) -> Vec<T> {
    let mut order: Vec<(usize, usize)> =
        items.iter().enumerate().map(|(at, item)| (number(item), at)).collect();
    order.sort_unstable();
    let mut items: Vec<Option<T>> = items.into_iter().map(Some).collect();
    order.into_iter().filter_map(|(_, at)| items[at].take()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_items_keep_their_order() {
        let words = vec!["three", "to", "a", "it", "be", ""];
        assert_eq!(by_number(words, |word| word.len()), ["", "a", "to", "it", "be", "three"]);
    }
}
