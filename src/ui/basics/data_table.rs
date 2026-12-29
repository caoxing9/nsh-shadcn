//! [`DataTable`] and [`DataTableState`]: shadcn/ui's Data Table guide (the
//! `data-table` docs page), which has an app build a table from its
//! [`Table`](super::Table) parts and TanStack Table.
//!
//! [`DataTableState`] is TanStack Table's part of it, on rows the app
//! describes with [`DataTableRow`]: a sort by one column or several, text
//! filters by column, hidden, resized and pinned columns, selected rows (by
//! id) and pages. The row model is TanStack's: the rows filtered, then
//! sorted, then a page of them. An app draws it as shadcn's demo does, with
//! Table, Checkbox, Dropdown Menu, Input and Button (the gallery's first
//! example), or with [`DataTable`].
//!
//! [`DataTable`] is the `DataTable` component the guide has the app write,
//! with [`Table`](super::Table)'s classes on `nsh_base`'s `DataTable`: only
//! the rows and columns in view are made, columns resize by a drag of their
//! edge and stay pinned at a side. [`crate::data_table`] makes one from a
//! state and the rows; TSX, which has no `DataTableState`, gives it the rows
//! in order and hears what the user asks for.
//!
//! Where they differ from TanStack Table and the guide:
//!
//! - Text sorts as TanStack's `alphanumeric` (case-insensitive, runs of
//!   digits by value), numbers by value, missing values after the others.
//! - A filter is TanStack's `includesString` (case-insensitive substring);
//!   an empty filter is no filter.
//! - Changing a filter or the sort goes back to the first page, as
//!   TanStack's `autoResetPageIndex`.
//! - A press on a title sorts by it alone, ascending then descending, as the
//!   guide's; with Shift held it sorts by it too, ascending, descending,
//!   then not (TanStack's multi-sort), and each title shows its place.
//! - Every row of a `DataTable` has one height (37 points, a line of text;
//!   `row_height` for taller cells), which finds the rows in view without
//!   making the others. It is as tall as its rows: give it a height or a
//!   `max-h-[400px]` and it scrolls.
//! - A row's `transition-colors` is left out: a view shows another row as
//!   the table scrolls, and would fade to its colors.
//! - `[&_tr:last-child]:border-0` is the last row's own `border-b-0`.
//! - A resize handle is TanStack's (the guide has none): a line at a
//!   column's edge while the pointer is on it.

use std::cell::RefCell;
use std::rc::Rc;

use nsh_core::prelude::*;

use super::cls;
use crate::cn::cn;
use crate::icon::{IconName, icon};
use crate::ui::button::{ButtonSize, ButtonVariant, button_classes};
use crate::ui::forms::select_checkbox;

mod column;
mod state;
mod widths;

pub use column::{DataTableAlign, DataTableCell, DataTableColumn};
/// The rows a [`DataTable`] shows: in TSX an array of objects by the
/// columns' keys, in Rust a column at a time (`DataTableRows::new(2).texts("name", ["Ada", "Grace"])`).
pub use nsh_base::DataTableRows;
pub use state::{
    ColumnPin, DataTableRow, DataTableSorting, DataTableState, DataTableValue, SortDirection,
};

use widths::Widths;

const FRAME: &str = "overflow-hidden rounded-md border border-border";
const HEADER: &str = "border-b border-border";
const HEAD: &str = "px-2 text-left font-medium whitespace-nowrap text-foreground";
const ROW: &str = "border-b border-border";
const ROW_HOVER: &str = "bg-muted/50";
const ROW_SELECTED: &str = "bg-muted";
const ROW_LAST: &str = "border-b-0";
const CELL: &str = "px-2 whitespace-nowrap";
const EDGE: &str = "bg-border";
const RESIZE: &str = "bg-transparent group-hover:bg-border group-active:bg-ring";
const EMPTY: &str = "h-24 flex-row items-center justify-center text-center";
const SORT_START: &str = "-ml-2 px-2";
const SORT_END: &str = "-mr-2 px-2";
const SORT_CENTER: &str = "px-2";
const SORT_PLACE: &str = "text-xs text-muted-foreground tabular-nums";

const ROW_HEIGHT: f32 = 37.0;
const HEADER_HEIGHT: f32 = 41.0;
const EMPTY_HEIGHT: f32 = 96.0;
const BORDERS: f32 = 2.0;
const SELECT: &str = "$select";
const SELECT_SIZE: f32 = 32.0;

fn frame_classes(rows: usize, row_height: f32) -> SharedString {
    let body = if rows == 0 { EMPTY_HEIGHT } else { rows as f32 * row_height };
    let height = HEADER_HEIGHT + body + BORDERS;
    cn([FRAME, &format!("h-[{height}px]")])
}

/// The props of [`DataTable`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DataTableProps {
    /// The columns, left to right; pinned ones at their side.
    #[prop(default)]
    pub columns: Prop<Vec<DataTableColumn>>,
    /// The rows to show, sorted and filtered already: objects whose fields
    /// the columns' `key`s name.
    #[prop(default)]
    pub data: Prop<DataTableRows>,
    /// Who the rows are, one id per row, for the `id` of the cells the app
    /// draws.
    #[prop(default)]
    pub row_ids: Prop<Vec<SharedString>>,
    /// What the rows are sorted by, shown on the titles; the app sorts.
    #[prop(default)]
    pub sorting: Prop<Vec<DataTableSorting>>,
    /// A column of checkboxes before the others, pinned there, with one for
    /// every row in its title.
    #[prop(default)]
    pub selectable: Prop<bool>,
    /// The rows selected, by their place in `data`: a muted fill and a
    /// checked box.
    #[prop(default)]
    pub selected_rows: Prop<Vec<u32>>,
    /// Whether a drag of a column's edge resizes it (a column's own
    /// `resizable` wins).
    #[prop(default = true)]
    pub resizable: Prop<bool>,
    /// The height of every row, in points.
    #[prop(default = ROW_HEIGHT)]
    pub row_height: Prop<f32>,
    /// What shows when there are no rows.
    #[prop(default = SharedString::from("No results."))]
    pub empty: Prop<SharedString>,
    /// What screen readers call the table.
    pub accessibility_label: Prop<Option<SharedString>>,
}

/// The events of [`DataTable`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataTableEvent {
    /// A sortable title was pressed: what to sort by now. Sort the rows and
    /// set `sorting`.
    #[args(sorting)]
    SortingChange(Vec<DataTableSorting>),
    /// The user resized a column (at every step of the drag): its key and
    /// width.
    #[args(column, size)]
    ColumnResize(SharedString, f32),
    /// A row's checkbox was pressed: the row's place in `data`, and whether
    /// to select it.
    #[args(row, selected)]
    SelectRow(u32, bool),
    /// The title's checkbox was pressed: whether to select every row.
    #[args(selected)]
    SelectAll(bool),
}

fn next_sorting(sorting: &[DataTableSorting], column: &SharedString, multi: bool) -> Vec<DataTableSorting> {
    let mut state = DataTableState::new();
    state.set_sorting(sorting.to_vec());
    match (multi, state.sorted(column)) {
        (false, sorted) => state.toggle_sorting(column, sorted == Some(SortDirection::Asc)),
        (true, Some(SortDirection::Desc)) => state.remove_sorting(column),
        (true, sorted) => state.toggle_multi_sorting(column, sorted.is_some()),
    }
    state.sorting().to_vec()
}

#[derive(Clone, Copy)]
struct SortingContext {
    sorting: Prop<Vec<DataTableSorting>>,
    change: Stored<Rc<dyn Fn(Vec<DataTableSorting>)>>,
}

fn sort_button(column: &DataTableColumn, context: SortingContext) -> AnyElement {
    let (key, sorting) = (column.key.clone(), context.sorting);
    let place = {
        let key = key.clone();
        computed(move || {
            sorting.with(|all| {
                let at = all.iter().position(|s| s.column == key)?;
                Some((all[at].direction(), (all.len() > 1).then_some(at + 1)))
            })
        })
    };
    let edge = match column.align {
        DataTableAlign::Start => SORT_START,
        DataTableAlign::Center => SORT_CENTER,
        DataTableAlign::End => SORT_END,
    };
    view()
        .role(AccessibilityRole::Button)
        .cursor_pointer()
        .label(column.title.clone())
        .accessibility_value(move || {
            let text = match place.get()?.0 {
                SortDirection::Asc => "sorted ascending",
                SortDirection::Desc => "sorted descending",
            };
            Some(nsh_core::AccessibilityValue { text: Some(text.into()), ..Default::default() })
        })
        .app_class(move || {
            cls(cn([&button_classes(ButtonVariant::Ghost, ButtonSize::Sm, true), edge]))
        })
        .on_press(move |e: &nsh_core::PressEvent| {
            let next = sorting.with_untracked(|now| next_sorting(now, &key, e.modifiers.shift));
            (context.change.get())(next);
        })
        .child(text(column.title.clone()))
        .child(dynamic(move || {
            let name = match place.get().map(|(direction, _)| direction) {
                None => IconName::ChevronsUpDown,
                Some(SortDirection::Asc) => IconName::ArrowUp,
                Some(SortDirection::Desc) => IconName::ArrowDown,
            };
            icon(name).app_class(move || Some(ButtonSize::Sm.icon_class()))
        }))
        .child(dynamic(move || {
            let (_, at) = place.get()?;
            Some(text(at?.to_string()).app_class(cls(SORT_PLACE)))
        }))
        .into_element()
}

fn title(column: &DataTableColumn, context: SortingContext) -> AnyElement {
    let justify = match column.align {
        DataTableAlign::Start => "flex-row justify-start",
        DataTableAlign::Center => "flex-row justify-center",
        DataTableAlign::End => "flex-row justify-end",
    };
    let content = if column.sortable {
        sort_button(column, context)
    } else {
        text(column.title.clone()).number_of_lines(1).into_element()
    };
    view().app_class(cls(justify)).child(content).into_element()
}

/// shadcn's Data Table guide as a component: sortable titles, resizable and
/// pinned columns, a column of checkboxes, over any number of rows.
#[component]
pub fn DataTable(props: DataTableProps, cx: Scope<DataTableEvent>) -> impl IntoElement {
    let rows = computed(move || props.data.with(DataTableRows::len));
    let picked = computed(move || {
        let mut picked = vec![false; rows.get()];
        props.selected_rows.with(|selected| {
            for &row in selected {
                if let Some(row) = picked.get_mut(row as usize) {
                    *row = true;
                }
            }
        });
        picked
    });
    let picked_count = computed(move || picked.with(|p| p.iter().filter(|on| **on).count()));
    let every = computed(move || picked_count.get() > 0 && picked_count.get() == rows.get());

    let context = SortingContext {
        sorting: props.sorting,
        change: stored(Rc::new(move |next| cx.emit(DataTableEvent::SortingChange(next)))),
    };
    let title_of = move |cell: &nsh_base::DataTableHeaderCell| {
        let key = cell.key.clone();
        dynamic(move || {
            if key.as_ref() == SELECT {
                return Some(select_checkbox(
                    "Select all",
                    move || every.get(),
                    move || picked_count.get() > 0 && !every.get(),
                    move |on| cx.emit(DataTableEvent::SelectAll(on)),
                ));
            }
            let find = |all: &Vec<DataTableColumn>| all.iter().find(|c| c.key == key).cloned();
            props.columns.with(find).map(|column| title(&column, context))
        })
    };

    let renderers = computed(move || {
        props.columns.with(|all| {
            all.iter()
                .filter_map(|c| Some((c.key.clone(), c.render_cell.clone()?)))
                .collect::<Vec<_>>()
        })
    });
    let drawn = Renderer::new(move |cell: &nsh_base::DataTableCell| {
        let cell = cell.clone();
        dynamic(move || {
            let draw = renderers.with(|all| {
                all.iter().find(|(key, _)| *key == cell.key).map(|(_, draw)| draw.clone())
            })?;
            let value = DataTableCell {
                row: cell.row,
                id: props
                    .row_ids
                    .with(|ids| ids.get(cell.row as usize).cloned().unwrap_or_default()),
                column: cell.key.clone(),
                text: cell.text.clone(),
            };
            Some(draw.render(format!("{}:{}", cell.row, cell.key), value))
        })
    });
    let boxes = Renderer::new(move |cell: &nsh_base::DataTableCell| {
        let row = cell.row;
        select_checkbox(
            "Select row",
            move || picked.with(|p| p.get(row as usize).copied().unwrap_or_default()),
            || false,
            move |on| cx.emit(DataTableEvent::SelectRow(row, on)),
        )
    });
    let table = component_ref::<nsh_base::DataTable>();
    let widths = stored(Rc::new(RefCell::new(Widths::default())));
    let columns = computed(move || {
        let widths = widths.get();
        let mut widths = widths.borrow_mut();
        let mut columns = Vec::new();
        if props.selectable.get() {
            let select = DataTableColumn::new(SELECT, "")
                .size(SELECT_SIZE)
                .pinned(ColumnPin::Left)
                .resizable(false);
            let mut select = select.base(widths.mounted(&select), &boxes);
            select.render_cell = Some(boxes.clone());
            columns.push(select);
        }
        props.columns.with(|all| columns.extend(all.iter().map(|c| c.base(widths.mounted(c), &drawn))));
        columns
    });
    effect(move || {
        let sizes = props.columns.with(|all| widths.get().borrow_mut().changed(all));
        if let Some(api) = untracked(|| table.api::<nsh_base::DataTableApi>()) {
            for (key, size) in sizes {
                api.set_column_width(key.to_string(), px(size));
            }
        }
    });
    let row_classes = computed(move || {
        picked.with(|picked| {
            let last = picked.len().saturating_sub(1);
            let class = |(at, on): (usize, &bool)| match (*on, at == last) {
                (false, false) => SharedString::default(),
                (on, last) => cn([if on { ROW_SELECTED } else { "" }, if last { ROW_LAST } else { "" }]),
            };
            picked.iter().enumerate().map(class).collect::<Vec<_>>()
        })
    });

    let mut classes = nsh_base::DataTableClasses::default();
    classes.header = cls(HEADER);
    classes.header_cell = cls(HEAD);
    classes.row = cls(ROW);
    classes.row_hover = cls(ROW_HOVER);
    classes.cell = cls(CELL);
    classes.fixed_edge = cls(EDGE);
    classes.resize_handle = cls(RESIZE);

    nsh_base::data_table()
        .component_ref(&table)
        .columns(move || columns.get())
        .data(props.data)
        .row_height(move || px(props.row_height.get()))
        .header_height(Some(px(HEADER_HEIGHT)))
        .row_classes(move || row_classes.get())
        .classes(classes)
        .row_selectable(false)
        .column_selectable(false)
        .movable_columns(false)
        .resizable_columns(props.resizable)
        .accessibility_label(props.accessibility_label)
        .render_header_cell(title_of)
        .empty(view().app_class(cls(EMPTY)).child(text(move || props.empty.get())))
        .on_column_resize(move |e: &nsh_base::DataTableEvent| {
            if let nsh_base::DataTableEvent::ColumnResize(column, width) = e {
                widths.get().borrow_mut().dragged(column, width.0);
                cx.emit(DataTableEvent::ColumnResize(column.clone(), width.0));
            }
        })
        .app_class(move || cls(frame_classes(rows.get(), props.row_height.get())))
}

#[derive(Clone)]
struct Shown {
    ids: Rc<Vec<SharedString>>,
    data: DataTableRows,
}

impl PartialEq for Shown {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.ids, &other.ids)
    }
}

pub(crate) fn of_state<T: DataTableRow + 'static>(
    state: Signal<DataTableState>,
    rows: Signal<Vec<T>>,
    columns: Vec<DataTableColumn>,
) -> DataTableElement {
    let keys: Vec<SharedString> = columns.iter().map(|c| c.key.clone()).collect();
    let model = computed(move || state.with(DataTableState::row_model));
    let shown = computed(move || {
        rows.with(|rows| {
            let page = model.with(|model| model.page_rows(rows));
            let data = keys.iter().fold(DataTableRows::new(page.len()), |data, key| {
                data.texts(key, page.iter().map(|row| row.text(key)))
            });
            let ids = page.iter().map(|row| SharedString::from(row.id().to_owned()));
            Shown { ids: Rc::new(ids.collect()), data }
        })
    });
    let selected = computed(move || {
        shown.with(|shown| {
            let chosen = |(at, id): (usize, &SharedString)| {
                state.with(|s| s.is_selected(id)).then_some(at as u32)
            };
            shown.ids.iter().enumerate().filter_map(chosen).collect::<Vec<_>>()
        })
    });
    data_table()
        .columns(move || {
            state.with(|state| columns.iter().map(|c| c.with_state(state)).collect::<Vec<_>>())
        })
        .data(move || shown.with(|shown| shown.data.clone()))
        .row_ids(move || shown.with(|shown| shown.ids.to_vec()))
        .sorting(move || state.with(|s| s.sorting().to_vec()))
        .selected_rows(move || selected.get())
        .on_sorting_change(move |sorting: &Vec<DataTableSorting>| {
            let sorting = sorting.clone();
            state.update(|s| s.set_sorting(sorting));
        })
        .on_column_resize(move |e: &DataTableEvent| {
            if let DataTableEvent::ColumnResize(column, size) = e {
                state.update(|s| s.set_column_size(column, *size));
            }
        })
        .on_select_row(move |e: &DataTableEvent| {
            let DataTableEvent::SelectRow(row, on) = e else {
                return;
            };
            if let Some(id) = shown.with_untracked(|shown| shown.ids.get(*row as usize).cloned()) {
                state.update(|s| s.toggle_selected(&id, *on));
            }
        })
        .on_select_all(move |on: &bool| {
            let ids = shown.with_untracked(|shown| shown.ids.clone());
            state.update(|s| ids.iter().for_each(|id| s.toggle_selected(id, *on)));
        })
}

pub(crate) fn register(registry: &mut Registry) {
    registry.register::<DataTable>();
}

#[cfg(test)]
mod tests {
    use nsh_testing::{Headless, windowed_root};

    use super::*;

    #[derive(PartialEq)]
    struct Line(String, usize);

    impl DataTableRow for Line {
        fn id(&self) -> &str {
            &self.0
        }
        fn value(&self, column: &str) -> DataTableValue<'_> {
            match column {
                "name" => DataTableValue::Text(&self.0),
                _ => DataTableValue::Number(self.1 as f64),
            }
        }
    }

    #[component]
    fn Long() -> impl IntoElement {
        let state = signal(DataTableState::new().without_pages());
        let rows = signal((0..50_000).map(|n| Line(format!("Row {n}"), n)).collect::<Vec<_>>());
        view()
            .app_class("w-[600px]")
            .child(
                of_state(
                    state,
                    rows,
                    vec![
                        DataTableColumn::new("name", "Name").sortable(),
                        DataTableColumn::new("size", "Size").align_end(),
                    ],
                )
                .selectable(true)
                .app_class("h-[400px]"),
            )
            .child(text(move || state.with(|s| format!("selected {}", s.is_selected("Row 0")))))
    }

    #[test]
    fn makes_only_the_rows_in_view_and_selects_them() {
        let mut app = Headless::start(nsh_engine::EngineConfig::new(windowed_root::<Long>())).unwrap();
        app.wait_for("Row 0").unwrap();
        assert!(!app.shows("Row 500"));
        assert!(app.shows("selected false"));
        app.press("label:Select row >> nth=0").unwrap();
        app.wait_for("selected true").unwrap();
    }

    #[component]
    fn Resized() -> impl IntoElement {
        let state = signal(DataTableState::new());
        let rows = signal(vec![Line("Row 0".into(), 0)]);
        let columns = vec![
            DataTableColumn::new("name", "Name").size(150.0),
            DataTableColumn::new("size", "Size").size(150.0),
        ];
        view()
            .app_class("w-[600px]")
            .child(of_state(state, rows, columns))
            .child(text(move || state.with(|s| format!("name {:?}", s.column_size("name")))))
            .child(
                text("Reset").on_press(move || state.update(|s| s.reset_column_size("name"))),
            )
    }

    #[test]
    fn a_drag_resizes_all_the_way_and_the_state_resets_it() {
        let engine = nsh_engine::EngineConfig::new(windowed_root::<Resized>());
        let mut app = Headless::start(engine).unwrap();
        app.wait_for("Row 0").unwrap();
        let size_at = |app: &mut Headless| app.screen().layout("text:Size").unwrap().unwrap().bounds.origin.x.0;
        let before = size_at(&mut app);
        app.drag("id:resize:name", point(px(60.0), px(0.0)), Default::default()).unwrap();
        app.wait_for("name Some(210.0)").unwrap();
        assert_eq!(size_at(&mut app) - before, 60.0);
        app.press("Reset").unwrap();
        app.wait_for("name None").unwrap();
        assert_eq!(size_at(&mut app), before);
    }

    #[test]
    fn a_press_sorts_by_one_column_and_shift_adds_another() {
        let (name, size) = (SharedString::from("name"), SharedString::from("size"));
        let by = |column: &SharedString, desc| DataTableSorting::new(column.clone(), desc);
        let one = next_sorting(&[], &name, false);
        assert_eq!(one, [by(&name, false)]);
        assert_eq!(next_sorting(&one, &name, false), [by(&name, true)]);
        assert_eq!(next_sorting(&one, &size, false), [by(&size, false)]);
        let two = next_sorting(&one, &size, true);
        assert_eq!(two, [by(&name, false), by(&size, false)]);
        let flipped = next_sorting(&two, &size, true);
        assert_eq!(flipped, [by(&name, false), by(&size, true)]);
        assert_eq!(next_sorting(&flipped, &size, true), one);
    }

    #[test]
    fn is_as_tall_as_its_rows() {
        assert!(frame_classes(5, 37.0).ends_with(" h-[228px]"));
        assert!(frame_classes(0, 37.0).ends_with(" h-[139px]"));
    }

    #[test]
    fn every_class_is_known_to_nsh() {
        let frame = frame_classes(3, 48.5);
        super::super::assert_known([
            frame.as_ref(),
            HEADER,
            HEAD,
            ROW,
            ROW_HOVER,
            ROW_SELECTED,
            ROW_LAST,
            CELL,
            EDGE,
            RESIZE,
            EMPTY,
            SORT_START,
            SORT_END,
            SORT_CENTER,
            SORT_PLACE,
            "flex-row justify-start justify-center justify-end size-4",
        ]);
    }
}
