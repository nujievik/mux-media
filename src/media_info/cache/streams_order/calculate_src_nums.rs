use super::*;
use rustc_hash::{FxBuildHasher, FxHashMap};
use std::collections::HashMap;

impl StreamsOrder {
    pub(crate) fn calculate_src_numbers(mut self) -> Self {
        let mut src_numbers: FxHashMap<ArcPathBuf, usize> =
            HashMap::with_capacity_and_hasher(self.items.len(), FxBuildHasher::default());
        let mut src_num = 0;

        for item in &mut self.items {
            if item.src.is_some() {
                item.is_first_entry = true;
                item.src_num = src_num;
                src_num += 1;
            } else {
                item.is_first_entry = false;

                let num = src_numbers.entry(item.key.clone()).or_insert_with(|| {
                    item.is_first_entry = true;
                    let num = src_num;
                    src_num += 1;
                    num
                });
                item.src_num = *num;
            }
        }

        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(key: &str, src: Option<&str>) -> StreamsOrderItem {
        StreamsOrderItem {
            ty: StreamType::Video,
            is_signs: false,
            key: ArcPathBuf::from(key),
            key_i_stream: 0,
            src: src.map(PathBuf::from),
            i_stream: 0,
            src_num: usize::MAX,
            is_first_entry: true,
            filename: None,
            lowercased_filename: None,
            is_font_file: false,
        }
    }

    fn order(items: Vec<StreamsOrderItem>) -> StreamsOrder {
        StreamsOrder {
            items,
            attach_filenames: FxHashSet::default(),
            text_subs: TextSubs::default(),
        }
    }

    fn assert_numbers(order: &StreamsOrder, expected: &[(usize, bool)]) {
        let actual: Vec<_> = order
            .iter()
            .map(|item| (item.src_num, item.is_first_entry))
            .collect();

        assert_eq!(actual, expected);
    }

    #[test]
    fn calculate_src_numbers_original_sources() {
        let order = order(vec![
            item("a.mkv", None),
            item("b.mkv", None),
            item("a.mkv", None),
            item("c.mkv", None),
            item("b.mkv", None),
        ])
        .calculate_src_numbers();

        assert_numbers(
            &order,
            &[(0, true), (1, true), (0, false), (2, true), (1, false)],
        );
    }

    #[test]
    fn calculate_src_numbers_converted_sources() {
        let order = order(vec![
            item("a.mkv", None),
            item("a.mkv", Some("a.ass")),
            item("a.mkv", None),
            item("b.mkv", None),
            item("b.mkv", Some("b.ass")),
            item("b.mkv", None),
            item("c.mkv", Some("c.ass")),
        ])
        .calculate_src_numbers();

        assert_numbers(
            &order,
            &[
                (0, true),
                (1, true),
                (0, false),
                (2, true),
                (3, true),
                (2, false),
                (4, true),
            ],
        );
    }

    #[test]
    fn calculate_src_numbers_resets_first_entry() {
        let mut items = vec![
            item("a.mkv", None),
            item("a.mkv", None),
            item("b.mkv", Some("b.ass")),
        ];

        items[0].is_first_entry = false;
        items[1].is_first_entry = true;
        items[2].is_first_entry = false;

        let order = order(items).calculate_src_numbers();

        assert_numbers(&order, &[(0, true), (0, false), (1, true)]);
    }
}
