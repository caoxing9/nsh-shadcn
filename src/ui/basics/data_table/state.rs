//! The headless state: TanStack Table's sorting, filters, column visibility,
//! sizes and pinning, row selection and pages.

use std::cmp::Ordering;
use std::collections::HashSet;

use nsh_core::prelude::*;

/// A value of a row's column, which filters and sorts it.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum DataTableValue<'a> {
    /// Text: filtered by substring, sorted alphanumerically.
    Text(&'a str),
    /// A number: sorted by value, filtered by its decimal text.
    Number(f64),
    /// No value: never matches a filter, sorts last.
    None,
}

/// A row of a data table: its id and its columns' values.
pub trait DataTableRow {
    /// Who the row is, unique among the rows (TanStack's `getRowId`): the
    /// selection keeps it, so a row stays selected while it is filtered
    /// out, sorted elsewhere or on another page.
    fn id(&self) -> &str;
    /// The value of its column `column` (an accessor's key, `"email"`).
    fn value(&self, column: &str) -> DataTableValue<'_>;
    /// What its column `column` shows in a [`data_table`](crate::data_table):
    /// the value as text, unless the app formats it (`$316.00`).
    fn text(&self, column: &str) -> SharedString {
        match self.value(column) {
            DataTableValue::Text(text) => SharedString::from(text.to_owned()),
            DataTableValue::Number(n) => SharedString::from(n.to_string()),
            DataTableValue::None => SharedString::default(),
        }
    }
}

/// Which way a column is sorted.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum SortDirection {
    /// Smallest first.
    #[default]
    Asc,
    /// Largest first.
    Desc,
}

/// A column the rows are sorted by (TanStack's `ColumnSort`).
#[derive(Clone, Debug, Default, PartialEq, JsObject)]
#[non_exhaustive]
pub struct DataTableSorting {
    /// The column's key.
    pub column: SharedString,
    /// Largest first.
    #[prop(default)]
    pub desc: bool,
}

impl DataTableSorting {
    /// By `column`, largest first when `desc`.
    pub fn new(column: impl Into<SharedString>, desc: bool) -> Self {
        Self { column: column.into(), desc }
    }

    /// The direction.
    pub fn direction(&self) -> SortDirection {
        if self.desc {
            SortDirection::Desc
        } else {
            SortDirection::Asc
        }
    }
}

/// The side a pinned column stays at while the others scroll sideways
/// (TanStack's `ColumnPinningPosition`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PropEnum)]
#[non_exhaustive]
pub enum ColumnPin {
    /// Before the other columns.
    #[default]
    Left,
    /// After the other columns.
    Right,
}

const PAGE_SIZE: usize = 10;

/// The state of a data table: sort, filters, hidden columns, column sizes
/// and pins, selected rows and page (TanStack's `sorting`, `columnFilters`,
/// `columnVisibility`, `columnSizing`, `columnPinning`, `rowSelection` and
/// `pagination`). Keep it in a signal and change it with
/// `state.update(|s| s.toggle_sorting("email", false))`; the methods that
/// take the rows compute TanStack's row models from it.
#[derive(Clone, Debug, PartialEq)]
pub struct DataTableState {
    sorting: Vec<DataTableSorting>,
    filters: Vec<(SharedString, SharedString)>,
    hidden: Vec<SharedString>,
    sizes: Vec<(SharedString, f32)>,
    pins: Vec<(SharedString, Option<ColumnPin>)>,
    selected: HashSet<SharedString>,
    page_index: usize,
    page_size: usize,
}

impl Default for DataTableState {
    fn default() -> Self {
        Self {
            sorting: Vec::new(),
            filters: Vec::new(),
            hidden: Vec::new(),
            sizes: Vec::new(),
            pins: Vec::new(),
            selected: HashSet::new(),
            page_index: 0,
            page_size: PAGE_SIZE,
        }
    }
}

impl DataTableState {
    /// No sort, filter, hidden column or selection; the first page of 10
    /// rows.
    pub fn new() -> Self {
        Self::default()
    }

    /// The same with pages of `size` rows (at least 1).
    pub fn with_page_size(mut self, size: usize) -> Self {
        self.page_size = size.max(1);
        self
    }

    /// The same with every row on one page, for a table that scrolls
    /// through them ([`data_table`](crate::data_table) makes only the rows
    /// in view).
    pub fn without_pages(self) -> Self {
        self.with_page_size(usize::MAX)
    }

    pub(super) fn row_model(&self) -> Self {
        Self {
            sorting: self.sorting.clone(),
            filters: self.filters.clone(),
            page_index: self.page_index,
            page_size: self.page_size,
            ..Self::default()
        }
    }

    /// The direction `column` is sorted in, if the table is sorted by it
    /// (`column.getIsSorted()`).
    pub fn sorted(&self, column: &str) -> Option<SortDirection> {
        self.sorting
            .iter()
            .find(|s| s.column.as_ref() == column)
            .map(DataTableSorting::direction)
    }

    /// The place of `column` among the sorted ones, from 0
    /// (`column.getSortIndex()`).
    pub fn sort_index(&self, column: &str) -> Option<usize> {
        self.sorting.iter().position(|s| s.column.as_ref() == column)
    }

    /// The columns the rows are sorted by, the first first; rows equal in
    /// one are sorted by the next.
    pub fn sorting(&self) -> &[DataTableSorting] {
        &self.sorting
    }

    /// Sorts by these columns (`table.setSorting(sorting)`).
    pub fn set_sorting(&mut self, sorting: Vec<DataTableSorting>) {
        self.sorting = sorting;
        self.page_index = 0;
    }

    /// Sorts by `column` alone, descending when `desc`
    /// (`column.toggleSorting(desc)`); shadcn's header passes whether it is
    /// sorted ascending, so presses go ascending, descending, ascending.
    pub fn toggle_sorting(&mut self, column: &str, desc: bool) {
        self.set_sorting(vec![DataTableSorting::new(column.to_owned(), desc)]);
    }

    /// Sorts by `column` too, after the columns the rows are sorted by
    /// already; one of those keeps its place and changes its direction
    /// (`column.toggleSorting(desc, true)`).
    pub fn toggle_multi_sorting(&mut self, column: &str, desc: bool) {
        match self.sort_index(column) {
            Some(at) => self.sorting[at].desc = desc,
            None => self.sorting.push(DataTableSorting::new(column.to_owned(), desc)),
        }
        self.page_index = 0;
    }

    /// Sorts by `column` no more, by the others still
    /// (`column.clearSorting()`).
    pub fn remove_sorting(&mut self, column: &str) {
        self.sorting.retain(|s| s.column.as_ref() != column);
        self.page_index = 0;
    }

    /// No sort: the rows in their order.
    pub fn clear_sorting(&mut self) {
        self.set_sorting(Vec::new());
    }

    /// `column`'s filter text, empty when it has none
    /// (`column.getFilterValue()`).
    pub fn filter_value(&self, column: &str) -> &str {
        self.filters
            .iter()
            .find(|(c, _)| c.as_ref() == column)
            .map_or("", |(_, v)| v.as_ref())
    }

    /// Keeps the rows whose `column` holds `value`, ignoring case; an empty
    /// `value` removes the filter (`column.setFilterValue(value)`).
    pub fn set_filter_value(&mut self, column: &str, value: impl Into<SharedString>) {
        let value = value.into();
        self.filters.retain(|(c, _)| c.as_ref() != column);
        if !value.is_empty() {
            self.filters
                .push((SharedString::from(column.to_owned()), value));
        }
        self.page_index = 0;
    }

    /// Whether `column` shows (`column.getIsVisible()`): every column does
    /// until hidden.
    pub fn is_visible(&self, column: &str) -> bool {
        !self.hidden.iter().any(|c| c.as_ref() == column)
    }

    /// Shows or hides `column` (`column.toggleVisibility(visible)`).
    pub fn toggle_visibility(&mut self, column: &str, visible: bool) {
        self.hidden.retain(|c| c.as_ref() != column);
        if !visible {
            self.hidden.push(SharedString::from(column.to_owned()));
        }
    }

    /// The width the user or the app gave `column`, in points
    /// (`columnSizing[column]`); none: its own.
    pub fn column_size(&self, column: &str) -> Option<f32> {
        self.sizes
            .iter()
            .find(|(c, _)| c.as_ref() == column)
            .map(|(_, size)| *size)
    }

    /// Makes `column` `size` points wide (`table.setColumnSizing(..)`).
    pub fn set_column_size(&mut self, column: &str, size: f32) {
        match self.sizes.iter_mut().find(|(c, _)| c.as_ref() == column) {
            Some((_, own)) => *own = size,
            None => self.sizes.push((SharedString::from(column.to_owned()), size)),
        }
    }

    /// Gives `column` its own width back (`column.resetSize()`).
    pub fn reset_column_size(&mut self, column: &str) {
        self.sizes.retain(|(c, _)| c.as_ref() != column);
    }

    /// Where `column` was pinned with [`pin_column`](Self::pin_column)
    /// (`column.getIsPinned()`).
    pub fn pinned(&self, column: &str) -> Option<ColumnPin> {
        self.pin_of(column).flatten()
    }

    pub(super) fn pin_of(&self, column: &str) -> Option<Option<ColumnPin>> {
        self.pins
            .iter()
            .find(|(c, _)| c.as_ref() == column)
            .map(|(_, side)| *side)
    }

    /// Pins `column` at a side, or lets it scroll with `None`, whatever its
    /// [`DataTableColumn`](crate::DataTableColumn) says (`column.pin(side)`).
    pub fn pin_column(&mut self, column: &str, side: Option<ColumnPin>) {
        self.pins.retain(|(c, _)| c.as_ref() != column);
        self.pins.push((SharedString::from(column.to_owned()), side));
    }

    /// Whether the row `id` is selected (`row.getIsSelected()`).
    pub fn is_selected(&self, id: &str) -> bool {
        self.selected.contains(id)
    }

    /// Selects or deselects the row `id` (`row.toggleSelected(selected)`).
    pub fn toggle_selected(&mut self, id: &str, selected: bool) {
        if selected {
            self.selected.insert(SharedString::from(id.to_owned()));
        } else {
            self.selected.remove(id);
        }
    }

    /// Selects or deselects every row of the page
    /// (`table.toggleAllPageRowsSelected(selected)`).
    pub fn toggle_all_page_rows_selected<T: DataTableRow>(&mut self, rows: &[T], selected: bool) {
        let ids: Vec<SharedString> = self
            .page_rows(rows)
            .iter()
            .map(|r| SharedString::from(r.id().to_owned()))
            .collect();
        for id in ids {
            self.toggle_selected(&id, selected);
        }
    }

    /// Whether the page has rows and every one is selected
    /// (`table.getIsAllPageRowsSelected()`).
    pub fn all_page_rows_selected<T: DataTableRow>(&self, rows: &[T]) -> bool {
        let page = self.page_rows(rows);
        !page.is_empty() && page.iter().all(|r| self.is_selected(r.id()))
    }

    /// Whether some but not all rows of the page are selected
    /// (`table.getIsSomePageRowsSelected()`).
    pub fn some_page_rows_selected<T: DataTableRow>(&self, rows: &[T]) -> bool {
        let page = self.page_rows(rows);
        let count = page.iter().filter(|r| self.is_selected(r.id())).count();
        count > 0 && count < page.len()
    }

    /// How many of the filtered rows are selected
    /// (`table.getFilteredSelectedRowModel().rows.length`).
    pub fn filtered_selected_count<T: DataTableRow>(&self, rows: &[T]) -> usize {
        self.filtered_rows(rows)
            .iter()
            .filter(|r| self.is_selected(r.id()))
            .count()
    }

    /// The rows the filters keep, sorted (TanStack's sorted row model of
    /// the filtered rows; `getFilteredRowModel().rows.length` is its
    /// length).
    pub fn filtered_rows<'a, T: DataTableRow>(&self, rows: &'a [T]) -> Vec<&'a T> {
        let filters: Vec<(&str, String)> = self
            .filters
            .iter()
            .map(|(column, query)| (column.as_ref(), query.to_lowercase()))
            .collect();
        let kept = rows.iter().filter(|row| {
            filters
                .iter()
                .all(|(column, query)| includes_string(row.value(column), query))
        });
        if self.sorting.is_empty() {
            return kept.collect();
        }
        let mut keyed: Vec<(Vec<SortKey>, &T)> = kept
            .map(|row| {
                let keys = self.sorting.iter().map(|s| SortKey::of(row.value(&s.column)));
                (keys.collect(), row)
            })
            .collect();
        keyed.sort_by(|(a, _), (b, _)| {
            self.sorting
                .iter()
                .zip(a.iter().zip(b))
                .map(|(sort, (a, b))| a.compare(b, sort.direction()))
                .find(|order| order.is_ne())
                .unwrap_or(Ordering::Equal)
        });
        keyed.into_iter().map(|(_, row)| row).collect()
    }

    /// The rows of the current page (`table.getRowModel().rows`).
    pub fn page_rows<'a, T: DataTableRow>(&self, rows: &'a [T]) -> Vec<&'a T> {
        self.filtered_rows(rows)
            .into_iter()
            .skip(self.page_index.saturating_mul(self.page_size))
            .take(self.page_size)
            .collect()
    }

    /// The current page, from 0.
    pub fn page_index(&self) -> usize {
        self.page_index
    }

    /// Rows per page.
    pub fn page_size(&self) -> usize {
        self.page_size
    }

    /// How many pages the filtered rows make (`table.getPageCount()`), at
    /// least 1.
    pub fn page_count<T: DataTableRow>(&self, rows: &[T]) -> usize {
        self.filtered_rows(rows)
            .len()
            .div_ceil(self.page_size)
            .max(1)
    }

    /// Whether there is a page before (`table.getCanPreviousPage()`).
    pub fn can_previous_page(&self) -> bool {
        self.page_index > 0
    }

    /// Whether there is a page after (`table.getCanNextPage()`).
    pub fn can_next_page<T: DataTableRow>(&self, rows: &[T]) -> bool {
        self.page_index + 1 < self.page_count(rows)
    }

    /// The page before, if any (`table.previousPage()`).
    pub fn previous_page(&mut self) {
        self.page_index = self.page_index.saturating_sub(1);
    }

    /// The page after, if any (`table.nextPage()`).
    pub fn next_page<T: DataTableRow>(&mut self, rows: &[T]) {
        if self.can_next_page(rows) {
            self.page_index += 1;
        }
    }
}

fn includes_string(value: DataTableValue<'_>, lowercase_query: &str) -> bool {
    match value {
        DataTableValue::Text(text) => text.to_lowercase().contains(lowercase_query),
        DataTableValue::Number(n) => n.to_string().contains(lowercase_query),
        DataTableValue::None => false,
    }
}

enum SortKey {
    Text(String),
    Number(f64),
    Missing,
}

impl SortKey {
    fn of(value: DataTableValue<'_>) -> Self {
        match value {
            DataTableValue::Text(text) => SortKey::Text(text.to_lowercase()),
            DataTableValue::Number(n) => SortKey::Number(n),
            DataTableValue::None => SortKey::Missing,
        }
    }

    fn compare(&self, other: &Self, direction: SortDirection) -> Ordering {
        use SortKey::*;
        let order = match (self, other) {
            (Missing, Missing) => Ordering::Equal,
            (Missing, _) => Ordering::Greater,
            (_, Missing) => Ordering::Less,
            (Number(a), Number(b)) => a.partial_cmp(b).unwrap_or(Ordering::Equal),
            (Number(a), Text(b)) => alphanumeric(&a.to_string(), b),
            (Text(a), Number(b)) => alphanumeric(a, &b.to_string()),
            (Text(a), Text(b)) => alphanumeric(a, b),
        };
        match direction {
            SortDirection::Asc => order,
            SortDirection::Desc => order.reverse(),
        }
    }
}

fn alphanumeric(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (chunks(a), chunks(b));
    loop {
        match (a.next(), b.next()) {
            (None, None) => return Ordering::Equal,
            (None, _) => return Ordering::Less,
            (_, None) => return Ordering::Greater,
            (Some(x), Some(y)) => {
                let order = match (x.parse::<u128>(), y.parse::<u128>()) {
                    (Ok(x), Ok(y)) => x.cmp(&y),
                    _ => x.cmp(y),
                };
                if order != Ordering::Equal {
                    return order;
                }
            }
        }
    }
}

fn chunks(text: &str) -> impl Iterator<Item = &str> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let first = rest.chars().next()?;
        let digit = first.is_ascii_digit();
        let end = rest
            .char_indices()
            .find(|(_, c)| c.is_ascii_digit() != digit)
            .map_or(rest.len(), |(i, _)| i);
        let (chunk, tail) = rest.split_at(end);
        rest = tail;
        Some(chunk)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Payment(&'static str, f64, &'static str, &'static str);

    impl DataTableRow for Payment {
        fn id(&self) -> &str {
            self.0
        }
        fn value(&self, column: &str) -> DataTableValue<'_> {
            match column {
                "amount" => DataTableValue::Number(self.1),
                "status" => DataTableValue::Text(self.2),
                "email" => DataTableValue::Text(self.3),
                _ => DataTableValue::None,
            }
        }
    }

    const DATA: [Payment; 5] = [
        Payment("m5gr84i9", 316.0, "success", "ken99@example.com"),
        Payment("3u1reuv4", 242.0, "success", "Abe45@example.com"),
        Payment("derv1ws0", 837.0, "processing", "Monserrat44@example.com"),
        Payment("5kma53ae", 874.0, "success", "Silas22@example.com"),
        Payment("bhqecj4p", 721.0, "failed", "carmella@example.com"),
    ];

    fn ids(rows: Vec<&Payment>) -> Vec<&str> {
        rows.into_iter().map(|r| r.0).collect()
    }

    #[test]
    fn filters_ignoring_case() {
        let mut s = DataTableState::new();
        s.set_filter_value("email", "MON");
        assert_eq!(ids(s.filtered_rows(&DATA)), ["derv1ws0"]);
        s.set_filter_value("email", "");
        assert_eq!(s.filtered_rows(&DATA).len(), 5);
        assert_eq!(s.filter_value("email"), "");
    }

    #[test]
    fn sorts_ascending_then_descending() {
        let mut s = DataTableState::new();
        s.toggle_sorting("email", s.sorted("email") == Some(SortDirection::Asc));
        assert_eq!(s.sorted("email"), Some(SortDirection::Asc));
        assert_eq!(
            ids(s.filtered_rows(&DATA)),
            ["3u1reuv4", "bhqecj4p", "m5gr84i9", "derv1ws0", "5kma53ae"]
        );
        s.toggle_sorting("email", s.sorted("email") == Some(SortDirection::Asc));
        assert_eq!(s.sorted("email"), Some(SortDirection::Desc));
        assert_eq!(ids(s.filtered_rows(&DATA))[0], "5kma53ae");
        s.toggle_sorting("amount", false);
        assert_eq!(s.sorted("email"), None);
        assert_eq!(ids(s.filtered_rows(&DATA))[0], "3u1reuv4");
    }

    #[test]
    fn alphanumeric_compares_digit_runs_by_value() {
        let compare = |a, b| {
            let key = |text| SortKey::of(DataTableValue::Text(text));
            key(a).compare(&key(b), SortDirection::Asc)
        };
        assert_eq!(compare("a9", "a10"), Ordering::Less);
        assert_eq!(compare("B", "a"), Ordering::Greater);
        assert_eq!(compare("abc", "ABC"), Ordering::Equal);
    }

    #[test]
    fn sorts_by_several_columns() {
        let mut s = DataTableState::new();
        s.toggle_sorting("status", false);
        s.toggle_multi_sorting("amount", true);
        assert_eq!((s.sort_index("status"), s.sort_index("amount")), (Some(0), Some(1)));
        assert_eq!(
            ids(s.filtered_rows(&DATA)),
            ["bhqecj4p", "derv1ws0", "5kma53ae", "m5gr84i9", "3u1reuv4"]
        );
        s.toggle_multi_sorting("status", true);
        assert_eq!(s.sort_index("status"), Some(0));
        assert_eq!(ids(s.filtered_rows(&DATA))[..2], ["5kma53ae", "m5gr84i9"]);
        s.remove_sorting("status");
        assert_eq!(s.sorting(), [DataTableSorting::new("amount", true)]);
        s.clear_sorting();
        assert_eq!(ids(s.filtered_rows(&DATA))[0], "m5gr84i9");
    }

    #[test]
    fn sizes_and_pins_columns() {
        let mut s = DataTableState::new();
        assert_eq!((s.column_size("email"), s.pinned("email")), (None, None));
        s.set_column_size("email", 200.0);
        s.set_column_size("email", 240.0);
        assert_eq!(s.column_size("email"), Some(240.0));
        s.reset_column_size("email");
        assert_eq!(s.column_size("email"), None);
        s.pin_column("email", Some(ColumnPin::Right));
        assert_eq!(s.pinned("email"), Some(ColumnPin::Right));
        s.pin_column("email", None);
        assert_eq!((s.pinned("email"), s.pin_of("email")), (None, Some(None)));
    }

    #[test]
    fn without_pages_every_row_is_on_the_page() {
        let mut s = DataTableState::new().with_page_size(2).without_pages();
        assert_eq!((s.page_count(&DATA), s.page_rows(&DATA).len()), (1, 5));
        s.next_page(&DATA);
        assert_eq!(s.page_index(), 0);
    }

    #[test]
    fn selects_rows_and_counts_the_filtered_ones() {
        let mut s = DataTableState::new();
        s.toggle_selected("m5gr84i9", true);
        s.toggle_selected("derv1ws0", true);
        assert!(s.some_page_rows_selected(&DATA));
        assert_eq!(s.filtered_selected_count(&DATA), 2);
        s.set_filter_value("email", "ken");
        assert_eq!(s.filtered_selected_count(&DATA), 1);
        assert!(s.all_page_rows_selected(&DATA));
        s.set_filter_value("email", "");
        s.toggle_all_page_rows_selected(&DATA, true);
        assert_eq!(s.filtered_selected_count(&DATA), 5);
        s.toggle_all_page_rows_selected(&DATA, false);
        assert_eq!(s.filtered_selected_count(&DATA), 0);
        assert!(!s.some_page_rows_selected(&DATA));
    }

    #[test]
    fn hides_and_shows_columns() {
        let mut s = DataTableState::new();
        assert!(s.is_visible("status"));
        s.toggle_visibility("status", false);
        assert!(!s.is_visible("status"));
        s.toggle_visibility("status", true);
        assert!(s.is_visible("status"));
    }

    #[test]
    fn pages() {
        let s = DataTableState::new();
        assert_eq!(s.page_count(&DATA), 1);
        assert!(!s.can_previous_page() && !s.can_next_page(&DATA));

        let mut s = DataTableState::new().with_page_size(2);
        assert_eq!(s.page_count(&DATA), 3);
        assert_eq!(ids(s.page_rows(&DATA)), ["m5gr84i9", "3u1reuv4"]);
        s.next_page(&DATA);
        s.next_page(&DATA);
        s.next_page(&DATA);
        assert_eq!(s.page_index(), 2);
        assert_eq!(ids(s.page_rows(&DATA)), ["bhqecj4p"]);
        assert!(s.can_previous_page() && !s.can_next_page(&DATA));
        s.toggle_all_page_rows_selected(&DATA, true);
        assert_eq!(s.filtered_selected_count(&DATA), 1);
        s.set_filter_value("status", "success");
        assert_eq!(s.page_index(), 0);
        s.previous_page();
        assert_eq!(s.page_index(), 0);
    }
}
