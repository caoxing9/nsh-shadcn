//! The columns of a data table and the cells an app draws in them.

use nsh_core::prelude::*;

use super::state::{ColumnPin, DataTableState};
use super::widths::Mounted;

/// How a column's title and cells are aligned.
pub use nsh_base::DataTableAlign;

const SIZE: f32 = 150.0;

/// A cell the app draws (a column's `render_cell`).
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct DataTableCell {
    /// The place of its row among the rows shown, from 0.
    pub row: u32,
    /// Its row's id: [`DataTableRow::id`](crate::DataTableRow::id), or the
    /// row's entry in `rowIds`; empty without either.
    pub id: SharedString,
    /// Its column's key.
    pub column: SharedString,
    /// The text the cell would show.
    pub text: SharedString,
}

/// A column of a [`DataTable`](crate::DataTable) (TanStack's `ColumnDef`).
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct DataTableColumn {
    /// Who it is, unique among the columns: the field of the rows its cells
    /// show, and what the state and the events name it by.
    pub key: SharedString,
    /// Its title (none: an empty one).
    #[prop(default)]
    pub title: SharedString,
    /// Its width in points. Without one it is 150 and takes its share of
    /// the width the columns leave free.
    #[prop(skip_none)]
    pub size: Option<f32>,
    /// The narrowest a drag makes it (default 20).
    #[prop(skip_none)]
    pub min_size: Option<f32>,
    /// The widest a drag makes it (default 1200).
    #[prop(skip_none)]
    pub max_size: Option<f32>,
    /// `start`, `center` or `end` (numbers).
    #[prop(default)]
    pub align: DataTableAlign,
    /// Its title is a button that sorts by it.
    #[prop(default)]
    pub sortable: bool,
    /// The side it stays at while the others scroll sideways.
    #[prop(skip_none)]
    pub pinned: Option<ColumnPin>,
    /// Whether a drag of its edge resizes it (default the table's
    /// `resizable`).
    #[prop(skip_none)]
    pub resizable: Option<bool>,
    /// It does not show.
    #[prop(default)]
    pub hidden: bool,
    /// Classes of its cells (`font-medium`).
    #[prop(skip_none)]
    pub cell_class: Option<SharedString>,
    /// Draws its cells in place of their text: a badge, a menu.
    #[prop(skip_none)]
    pub render_cell: Option<Renderer<DataTableCell>>,
}

impl DataTableColumn {
    /// The column of the rows' field `key`, titled `title`.
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self { key: key.into(), title: title.into(), ..Self::default() }
    }

    /// Its width in points.
    pub fn size(mut self, size: f32) -> Self {
        self.size = Some(size);
        self
    }

    /// The narrowest and the widest a drag makes it.
    pub fn size_between(mut self, min: f32, max: f32) -> Self {
        (self.min_size, self.max_size) = (Some(min), Some(max));
        self
    }

    /// Its title and cells at the end: numbers.
    pub fn align_end(mut self) -> Self {
        self.align = DataTableAlign::End;
        self
    }

    /// Its title and cells in the middle.
    pub fn align_center(mut self) -> Self {
        self.align = DataTableAlign::Center;
        self
    }

    /// Its title is a button that sorts by it.
    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    /// It stays at `side` while the others scroll sideways.
    pub fn pinned(mut self, side: ColumnPin) -> Self {
        self.pinned = Some(side);
        self
    }

    /// Whether a drag of its edge resizes it.
    pub fn resizable(mut self, on: bool) -> Self {
        self.resizable = Some(on);
        self
    }

    /// Classes of its cells.
    pub fn cell_class(mut self, classes: impl Into<SharedString>) -> Self {
        self.cell_class = Some(classes.into());
        self
    }

    /// Draws its cells: `.render_cell(|cell: &DataTableCell| badge(cell.text.clone()))`.
    pub fn render_cell<E: IntoElement>(mut self, draw: impl Fn(&DataTableCell) -> E + 'static) -> Self {
        self.render_cell = Some(Renderer::new(draw));
        self
    }

    pub(super) fn with_state(&self, state: &DataTableState) -> Self {
        Self {
            size: state.column_size(&self.key).or(self.size),
            pinned: state.pin_of(&self.key).unwrap_or(self.pinned),
            hidden: self.hidden || !state.is_visible(&self.key),
            ..self.clone()
        }
    }

    pub(super) fn width(&self) -> f32 {
        self.size.unwrap_or(SIZE)
    }

    pub(super) fn base(
        &self,
        mounted: Mounted,
        drawn: &Renderer<nsh_base::DataTableCell>,
    ) -> nsh_base::DataTableColumn {
        let mut column = nsh_base::DataTableColumn::default();
        column.key = self.key.clone();
        column.title = Some(self.title.clone());
        column.width = Some(px(mounted.size));
        column.grow = mounted.grows.then_some(1.0);
        column.min_width = self.min_size.map(px);
        column.max_width = self.max_size.map(px);
        column.align = self.align;
        column.resizable = self.resizable;
        column.hidden = self.hidden;
        column.cell_class = self.cell_class.clone();
        column.render_cell = self.render_cell.is_some().then(|| drawn.clone());
        column.fixed = match self.pinned {
            None => nsh_base::data_table::ColumnFixed::None,
            Some(ColumnPin::Left) => nsh_base::data_table::ColumnFixed::Left,
            Some(ColumnPin::Right) => nsh_base::data_table::ColumnFixed::Right,
        };
        column
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_overrides_a_column() {
        let email = DataTableColumn::new("email", "Email").size(200.0).pinned(ColumnPin::Left);
        let mut state = DataTableState::new();
        assert_eq!(email.with_state(&state), email);
        state.set_column_size("email", 260.0);
        state.pin_column("email", None);
        state.toggle_visibility("email", false);
        let shown = email.with_state(&state);
        assert_eq!((shown.size, shown.pinned, shown.hidden), (Some(260.0), None, true));
    }
}
