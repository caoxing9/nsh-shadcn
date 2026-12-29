use nsh_core::prelude::*;
use nsh_shadcn as ui;

const COLUMNS: [&str; 4] = ["Invoice", "Status", "Method", "Amount"];

#[derive(Clone, Copy, PartialEq)]
pub enum Rows {
    TableBody,
    List,
}

impl Rows {
    pub fn name(self) -> &'static str {
        match self {
            Rows::TableBody => "`table_body`",
            Rows::List => "`list`",
        }
    }

    pub fn page(self, count: usize) -> String {
        match self {
            Rows::TableBody => format!("body:{count}"),
            Rows::List => format!("list:{count}"),
        }
    }

    fn parse(page: &str) -> Option<(Rows, usize)> {
        let (rows, count) = page.split_once(':')?;
        let rows = if rows == "body" { Rows::TableBody } else { Rows::List };
        Some((rows, count.parse().ok()?))
    }
}

fn row(index: usize) -> impl IntoElement {
    ui::table_row().children(
        COLUMNS
            .iter()
            .map(move |column| ui::table_cell(format!("{column} {index}")).app_class("flex-1")),
    )
}

fn table(rows: Rows, count: usize) -> AnyElement {
    let header = ui::table_header().child(
        ui::table_row().children(COLUMNS.iter().map(|column| ui::table_head(*column).app_class("flex-1"))),
    );
    let table = ui::table().app_class("h-[600px]").child(header);
    match rows {
        Rows::TableBody => scroll()
            .flex_1()
            .child(table.child(ui::table_body().children((0..count).map(row))))
            .into_element(),
        Rows::List => table
            .child(list(move || count, |at| row(at.index())).app_class("flex-1"))
            .into_element(),
    }
}

#[component]
pub fn LongTable() -> impl IntoElement {
    let shown = signal(None::<(Rows, usize)>);
    on_host_event("show", move |to| shown.set(to["page"].as_str().and_then(Rows::parse)));
    view()
        .flex_1()
        .child(dynamic(move || shown.get().map(|(rows, count)| table(rows, count))))
}
