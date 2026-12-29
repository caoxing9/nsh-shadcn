use std::collections::HashMap;

use nsh_core::prelude::*;

use super::column::DataTableColumn;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Mounted {
    pub(super) size: f32,
    pub(super) grows: bool,
}

#[derive(Clone, Copy)]
struct Width {
    mounted: Mounted,
    asked: f32,
    shown: f32,
}

#[derive(Default)]
pub(super) struct Widths(HashMap<SharedString, Width>);

impl Widths {
    pub(super) fn mounted(&mut self, column: &DataTableColumn) -> Mounted {
        let size = column.width();
        let mounted = Mounted { size, grows: column.size.is_none() };
        let new = Width { mounted, asked: size, shown: size };
        self.0.entry(column.key.clone()).or_insert(new).mounted
    }

    pub(super) fn dragged(&mut self, key: &str, size: f32) {
        if let Some(width) = self.0.get_mut(key) {
            width.shown = size;
        }
    }

    pub(super) fn changed(&mut self, columns: &[DataTableColumn]) -> Vec<(SharedString, f32)> {
        let mut apply = Vec::new();
        for column in columns {
            let size = column.width();
            let Some(width) = self.0.get_mut(&column.key) else {
                continue;
            };
            if width.asked != size && width.shown != size {
                width.shown = size;
                apply.push((column.key.clone(), size));
            }
            width.asked = size;
        }
        apply
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn email(size: f32) -> DataTableColumn {
        DataTableColumn::new("email", "Email").size(size)
    }

    #[test]
    fn a_drag_stays_when_the_app_keeps_it_and_when_it_does_not_listen() {
        let mut widths = Widths::default();
        let mounted = Mounted { size: 200.0, grows: false };
        assert_eq!(widths.mounted(&email(200.0)), mounted);
        widths.dragged("email", 260.0);
        assert!(widths.changed(&[email(200.0)]).is_empty());
        assert!(widths.changed(&[email(260.0)]).is_empty());
        assert_eq!(widths.mounted(&email(260.0)), mounted);
    }

    #[test]
    fn only_a_column_without_a_size_grows_and_keeps_growing_once_dragged() {
        let mut widths = Widths::default();
        let free = DataTableColumn::new("email", "Email");
        assert!(widths.mounted(&free).grows);
        assert!(widths.mounted(&email(260.0)).grows);
        assert!(!Widths::default().mounted(&email(80.0)).grows);
    }

    #[test]
    fn a_size_the_app_sets_or_resets_applies() {
        let mut widths = Widths::default();
        widths.mounted(&email(200.0));
        widths.dragged("email", 260.0);
        widths.changed(&[email(260.0)]);
        assert_eq!(widths.changed(&[email(200.0)]), [("email".into(), 200.0)]);
        assert_eq!(widths.changed(&[email(90.0)]), [("email".into(), 90.0)]);
        assert!(widths.changed(&[email(90.0)]).is_empty());
    }
}
